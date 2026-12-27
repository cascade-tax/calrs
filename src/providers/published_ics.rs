//! Read-only provider for a published iCalendar feed.
//!
//! Published calendar URLs are bearer credentials. Callers persist the URL in
//! the encrypted credential column and keep only [`PRIVATE_URL_SENTINEL`] in
//! the ordinary source URL column so dashboards, exports, and logs cannot
//! disclose it.

use anyhow::{bail, Result};
use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use chrono_tz::Tz;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use super::{CalendarProvider, DeltaResult, RawEvent, RemoteCalendar};

pub const PRIVATE_URL_SENTINEL: &str = "https://published-calendar.invalid/private.ics";
pub(crate) const CALENDAR_ID: &str = "published-ics";

pub struct PublishedIcsProvider {
    feed_url: String,
}

impl PublishedIcsProvider {
    pub fn new(feed_url: &str) -> Self {
        Self {
            feed_url: feed_url.to_string(),
        }
    }

    async fn fetch(&self) -> Result<String> {
        // A transport error names the URL, and the sync shows and logs it.
        crate::resources::fetch_feed(&self.feed_url)
            .await
            .map_err(|error| match error.downcast::<reqwest::Error>() {
                Ok(error) => error.without_url().into(),
                Err(error) => error,
            })
    }
}

/// The feed's events that can still affect availability, one [`RawEvent`] per
/// UID: published feeds can hold years of history, and one body holds every
/// event. A series keeps its moved and cancelled occurrences beside it, and
/// the `VTIMEZONE`s they name, as a CalDAV resource would.
fn future_events(ical: &str, now: DateTime<Utc>) -> Vec<RawEvent> {
    if !ical.contains("BEGIN:VEVENT") {
        return Vec::new();
    }
    let feed = crate::utils::unfold_ical(ical);
    let mut order: Vec<String> = Vec::new();
    let mut by_uid: HashMap<String, Vec<String>> = HashMap::new();
    for vevent in crate::utils::split_vevents(&feed) {
        let (uid, vevent) = match crate::utils::extract_vevent_field(&vevent, "UID") {
            Some(uid) => (uid, vevent),
            // A UID that follows the content, so the next sync finds the row.
            None => {
                let uid = format!("feed-{}", hex::encode(Sha256::digest(&vevent)));
                let named =
                    vevent.replacen("BEGIN:VEVENT", &format!("BEGIN:VEVENT\r\nUID:{uid}"), 1);
                (uid, named)
            }
        };
        by_uid
            .entry(uid.clone())
            .or_insert_with(|| {
                order.push(uid);
                Vec::new()
            })
            .push(vevent);
    }
    let timezones = timezone_blocks(&feed);
    let mut zones = crate::tzid::ResourceZones::new(&feed);
    order
        .into_iter()
        .filter_map(|uid| {
            let resource = by_uid.remove(&uid)?.join("\r\n");
            let kept: Vec<String> = crate::utils::split_vevents(&resource)
                .into_iter()
                .filter(|vevent| is_ahead(vevent, &resource, &mut zones, now))
                .collect();
            if kept.is_empty() {
                return None;
            }
            let events = kept.join("\r\n");
            let mut lines = vec!["BEGIN:VCALENDAR", "VERSION:2.0"];
            lines.extend(
                timezones
                    .iter()
                    .filter(|(tzid, _)| events.contains(tzid.as_str()))
                    .map(|(_, block)| block.as_str()),
            );
            lines.extend([events.as_str(), "END:VCALENDAR", ""]);
            Some(RawEvent {
                remote_id: uid,
                ical: lines.join("\r\n"),
            })
        })
        .collect()
}

/// The `VTIMEZONE` components of an unfolded calendar, with their TZID.
fn timezone_blocks(feed: &str) -> Vec<(String, String)> {
    const END: &str = "END:VTIMEZONE";
    feed.split("BEGIN:VTIMEZONE")
        .skip(1)
        .filter_map(|rest| {
            let body = &rest[..rest.find(END)?];
            let tzid = crate::utils::extract_vevent_field(body, "TZID")?;
            Some((tzid, format!("BEGIN:VTIMEZONE{body}{END}")))
        })
        .collect()
}

/// Whether a VEVENT of `resource` can affect availability from `now` on. A
/// rule calrs cannot expand is kept: better a stale row than a lost series.
fn is_ahead(
    vevent: &str,
    resource: &str,
    zones: &mut crate::tzid::ResourceZones<'_>,
    now: DateTime<Utc>,
) -> bool {
    let timezone = zones.event_timezone(vevent);
    let zone = timezone.as_deref().and_then(crate::tzid::resolve_or_offset);
    // An all-day date or a floating time is the host's own, and no zone is
    // more than 12 hours behind UTC.
    let from = match zone {
        Some(_) => now,
        None => now - Duration::hours(12),
    };
    let ahead = |value: &str, zone: Option<Tz>| {
        crate::utils::parse_ical_datetime(value)
            .and_then(|naive| match zone.filter(|_| !value.ends_with('Z')) {
                Some(tz) => tz.from_local_datetime(&naive).earliest(),
                None => Some(Utc.from_utc_datetime(&naive).with_timezone(&Tz::UTC)),
            })
            .is_some_and(|at| at > from)
    };
    let Some(start) = crate::utils::extract_vevent_field(vevent, "DTSTART") else {
        return false;
    };
    let end_zone = zones
        .field_timezone(vevent, "DTEND")
        .as_deref()
        .and_then(crate::tzid::resolve_or_offset);
    let end = crate::utils::extract_vevent_end_in(vevent, zone, end_zone)
        .unwrap_or_else(|| start.clone());
    // An occurrence moved into the past still frees the time it left.
    if let Some(original) = crate::utils::extract_vevent_field(vevent, "RECURRENCE-ID") {
        let original_zone = zones
            .field_timezone(vevent, "RECURRENCE-ID")
            .as_deref()
            .and_then(crate::tzid::resolve_or_offset);
        return ahead(&end, zone) || ahead(&original, original_zone);
    }
    let rrule = crate::utils::extract_vevent_field(vevent, "RRULE").unwrap_or_default();
    if rrule.is_empty() && !crate::rrule::has_rdate(vevent) {
        return ahead(&end, zone);
    }
    let from = from.naive_utc();
    (!rrule.is_empty() && !crate::rrule::is_supported(&rrule))
        || !crate::rrule::occurrences_in(
            &start,
            &end,
            &rrule,
            Some(resource),
            timezone.as_deref(),
            from,
            from + Duration::days(super::graph::SYNC_WINDOW_DAYS),
            Tz::UTC,
        )
        .is_empty()
}

/// Accept a direct HTTPS feed, a `webcal://` subscription URL, or Outlook's
/// `addsubscription` wrapper and return the canonical HTTPS feed URL.
pub fn normalize_subscription_url(input: &str) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("Published calendar URL is required");
    }

    let candidate = if trimmed.starts_with("https://outlook.live.com/") {
        let outer = reqwest::Url::parse(trimmed)?;
        let is_add_subscription = outer
            .query_pairs()
            .any(|(key, value)| key == "rru" && value == "addsubscription");
        if !is_add_subscription {
            bail!("Outlook subscription link is missing rru=addsubscription");
        }
        outer
            .query_pairs()
            .find_map(|(key, value)| (key == "url").then(|| value.into_owned()))
            .ok_or_else(|| {
                anyhow::anyhow!("Outlook subscription link is missing its calendar URL")
            })?
    } else {
        trimmed.to_string()
    };

    let https_candidate = if let Some(rest) = candidate.strip_prefix("webcal://") {
        format!("https://{}", rest)
    } else {
        candidate
    };
    let mut parsed = reqwest::Url::parse(&https_candidate)?;
    if parsed.scheme() != "https" {
        bail!("Published calendar URLs must use HTTPS or webcal");
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        bail!("Published calendar URL must not contain embedded credentials");
    }
    parsed.set_fragment(None);
    Ok(parsed.to_string())
}

/// Normalize and apply the same DNS/SSRF checks used for other remote
/// calendar sources.
pub fn validate_subscription_url(input: &str) -> Result<String> {
    let normalized = normalize_subscription_url(input)?;
    crate::caldav::validate_caldav_url(&normalized)?;
    Ok(normalized)
}

#[async_trait]
impl CalendarProvider for PublishedIcsProvider {
    async fn check_connection(&self) -> Result<bool> {
        self.fetch().await?;
        Ok(true)
    }

    async fn list_calendars(&self) -> Result<Vec<RemoteCalendar>> {
        Ok(vec![RemoteCalendar {
            id: CALENDAR_ID.to_string(),
            display_name: Some("Published calendar".to_string()),
            color: None,
            change_marker: None,
            sync_state: None,
            read_only: true,
            shared: false,
        }])
    }

    async fn fetch_events(&self, calendar_id: &str) -> Result<Vec<RawEvent>> {
        if calendar_id != CALENDAR_ID {
            bail!("Unknown published calendar");
        }
        Ok(future_events(&self.fetch().await?, Utc::now()))
    }

    async fn fetch_events_since(
        &self,
        calendar_id: &str,
        _since_utc: &str,
    ) -> Result<Vec<RawEvent>> {
        self.fetch_events(calendar_id).await
    }

    async fn sync_delta(
        &self,
        _calendar_id: &str,
        _sync_state: Option<&str>,
    ) -> Result<DeltaResult> {
        Ok(DeltaResult::default())
    }

    async fn put_event(&self, _calendar_id: &str, _uid: &str, _ics: &str) -> Result<()> {
        bail!(super::READ_ONLY)
    }

    async fn delete_event(&self, _calendar_id: &str, _uid: &str) -> Result<()> {
        bail!(super::READ_ONLY)
    }

    /// Bookings are never written to a published feed, so there is nothing to
    /// read back: report that the answer is unknowable rather than "absent".
    async fn event_exists(&self, _calendar_id: &str, _uid: &str) -> Result<bool> {
        bail!(super::READ_ONLY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_direct_https_url() {
        assert_eq!(
            normalize_subscription_url("https://example.com/calendar.ics").unwrap(),
            "https://example.com/calendar.ics"
        );
    }

    #[test]
    fn normalizes_webcal_url() {
        assert_eq!(
            normalize_subscription_url("webcal://example.com/calendar.ics").unwrap(),
            "https://example.com/calendar.ics"
        );
    }

    #[test]
    fn extracts_outlook_subscription_wrapper() {
        let wrapped = "https://outlook.live.com/?rru=addsubscription&url=webcal%3A%2F%2Fexample.com%2Fbusy.ics&name=Busy";
        assert_eq!(
            normalize_subscription_url(wrapped).unwrap(),
            "https://example.com/busy.ics"
        );
    }

    #[test]
    fn rejects_insecure_urls() {
        assert!(normalize_subscription_url("http://example.com/calendar.ics").is_err());
    }

    #[test]
    fn keeps_only_future_entries_and_live_recurring_series() {
        let now = Utc.with_ymd_and_hms(2026, 8, 19, 12, 0, 0).unwrap();
        let body = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\nUID:past\r\nDTSTART:20260818T100000Z\r\nDTEND:20260818T110000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:future\r\nDTSTART;TZID=Eastern Standard Time:20260819T100000\r\nDTEND;TZID=Eastern Standard Time:20260819T110000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:expired-series\r\nDTSTART:20260801T100000Z\r\nDTEND:20260801T110000Z\r\nRRULE:FREQ=DAILY;UNTIL=20260818T100000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:live-series\r\nDTSTART:20260801T100000Z\r\nDTEND:20260801T110000Z\r\nRRULE:FREQ=WEEKLY;UNTIL=20260930T100000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:running-duration\r\nDTSTART;TZID=\"India Standard Time\":20260819T163000\r\nDURATION:PT2H\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:ended-duration\r\nDTSTART:20260819T090000Z\r\nDURATION:PT2H\r\nEND:VEVENT\r\n\
END:VCALENDAR\r\n";
        let events = future_events(body, now);
        let filtered: String = events.iter().map(|e| e.ical.as_str()).collect();
        let ids: Vec<&str> = events.iter().map(|e| e.remote_id.as_str()).collect();
        assert_eq!(ids, ["future", "live-series", "running-duration"]);
        assert!(!filtered.contains("UID:past"));
        assert!(filtered.contains("UID:future"));
        assert!(!filtered.contains("UID:expired-series"));
        assert!(filtered.contains("UID:live-series"));
        // DURATION ends: 16:30-18:30 Kolkata is 11:00-13:00 UTC, still
        // running at noon; 09:00-11:00 UTC has ended.
        assert!(filtered.contains("UID:running-duration"));
        assert!(!filtered.contains("UID:ended-duration"));
    }

    fn feed(events: &str) -> String {
        format!("BEGIN:VCALENDAR\r\n{events}END:VCALENDAR\r\n")
    }

    /// Outlook feeds name zones only their VTIMEZONE defines, and list a
    /// moved occurrence as a VEVENT of its own: both must reach the cache
    /// with the series, or its old time stays blocked.
    #[test]
    fn a_series_keeps_its_moved_occurrences_and_timezone() {
        let now = Utc.with_ymd_and_hms(2026, 8, 19, 12, 0, 0).unwrap();
        let body = feed(
            "BEGIN:VTIMEZONE\r\nTZID:My Zone\r\nBEGIN:STANDARD\r\nDTSTART:16010101T000000\r\nTZOFFSETFROM:+0900\r\nTZOFFSETTO:+0900\r\nEND:STANDARD\r\nEND:VTIMEZONE\r\n\
BEGIN:VTIMEZONE\r\nTZID:Unused\r\nEND:VTIMEZONE\r\n\
BEGIN:VEVENT\r\nUID:series\r\nDTSTART;TZID=My Zone:20260803T100000\r\nDTEND;TZID=My Zone:20260803T110000\r\nRRULE:FREQ=WEEKLY\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:single\r\nDTSTART:20260901T100000Z\r\nDTEND:20260901T110000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:series\r\nRECURRENCE-ID;TZID=My Zone:20260824T100000\r\nDTSTART;TZID=My Zone:20260818T100000\r\nDTEND;TZID=My Zone:20260818T110000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:series\r\nRECURRENCE-ID;TZID=My Zone:20260810T100000\r\nDTSTART;TZID=My Zone:20260811T100000\r\nDTEND;TZID=My Zone:20260811T110000\r\nEND:VEVENT\r\n",
        );
        let events = future_events(&body, now);
        assert_eq!(events.len(), 2);
        let series = &events[0].ical;
        assert!(series.contains("TZID:My Zone"));
        assert!(!series.contains("TZID:Unused"));
        assert!(!series.contains("UID:single"));
        // Moved from the 24th into the past: still takes the 24th off.
        assert!(series.contains("RECURRENCE-ID;TZID=My Zone:20260824T100000"));
        assert!(!series.contains("20260810T100000"), "wholly past");
        assert!(!events[1].ical.contains("VTIMEZONE"));
    }

    /// Dates and floating times are read in the host's zone, which can still
    /// be on the day UTC has left; extra dates outlive the first instance.
    #[test]
    fn all_day_floating_and_extra_dates_stay_until_they_are_over_everywhere() {
        let now = Utc.with_ymd_and_hms(2026, 8, 20, 5, 0, 0).unwrap();
        let body = feed(
            "BEGIN:VEVENT\r\nUID:today\r\nDTSTART;VALUE=DATE:20260819\r\nDTEND;VALUE=DATE:20260820\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:floating\r\nDTSTART:20260819T210000\r\nDTEND:20260819T220000\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:last-week\r\nDTSTART;VALUE=DATE:20260812\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:extra\r\nDTSTART:20260801T100000Z\r\nDTEND:20260801T110000Z\r\nRDATE:20260901T100000Z\r\nEND:VEVENT\r\n",
        );
        let ids: Vec<String> = future_events(&body, now)
            .into_iter()
            .map(|e| e.remote_id)
            .collect();
        assert_eq!(ids, ["today", "floating", "extra"]);
    }

    #[test]
    fn an_event_without_a_uid_keeps_the_same_one_across_syncs() {
        let now = Utc.with_ymd_and_hms(2026, 8, 19, 12, 0, 0).unwrap();
        let body = feed(
            "BEGIN:VEVENT\r\nDTSTART:20260901T100000Z\r\nDTEND:20260901T110000Z\r\nEND:VEVENT\r\n",
        );
        let (first, again) = (future_events(&body, now), future_events(&body, now));
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].remote_id, again[0].remote_id);
        assert!(first[0]
            .ical
            .contains(&format!("UID:{}", first[0].remote_id)));
        assert!(future_events(&feed(""), now).is_empty());
    }

    /// The link is the feed's only secret, and the sync shows and logs why a
    /// fetch failed.
    #[tokio::test]
    async fn a_failed_fetch_does_not_name_the_private_link() {
        let _env = crate::test_support::ENV_LOCK.lock().await;
        let _vars = crate::test_support::EnvGuard::new();
        std::env::set_var("CALRS_ALLOW_PRIVATE_HOSTS", "127.0.0.1");
        // A port nothing listens on: the connection itself fails.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let feed = PublishedIcsProvider::new(&format!("http://127.0.0.1:{port}/secret-link.ics"));
        let error = feed.fetch().await.unwrap_err();
        assert!(error.is::<reqwest::Error>(), "{error:#}");
        for shown in [
            error.to_string(),
            format!("{error:#}"),
            format!("{error:?}"),
        ] {
            assert!(!shown.contains("secret-link"), "{shown}");
        }
    }
}
