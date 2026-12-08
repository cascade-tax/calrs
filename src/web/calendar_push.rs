//! Calendar write-back of bookings (CalDAV/EWS) and shared-resource reservations.

use super::*;

// --- CalDAV write-back ---

/// Push a confirmed booking to the calendar(s) it belongs to: the assigned
/// member's, every member's for collective team event types, or the given
/// user's for personal bookings (see [`booking_write_targets`]).
///
/// Returns whether Google itself told the guest (see
/// [`google_mails_attendees`]): the guest's invitation, update or Meet
/// invitation went out from the organizer's Google calendar, so the caller
/// sends no guest-facing email of its own for this change.
pub(super) async fn caldav_push_booking(
    pool: &SqlitePool,
    key: &[u8; 32],
    user_id: &str,
    booking_uid: &str,
    details: &crate::email::BookingDetails,
) -> bool {
    // Records the outcome on the booking: a failure is retried from the
    // background loop and shown to the host (#162).
    writeback::push_and_record(
        pool,
        key,
        user_id,
        booking_uid,
        details,
        writeback::PushKind::Fresh,
    )
    .await
    .google_notified
}

/// Cascade: whether Google itself emails the event's attendees when this
/// write-back source changes it. Measured on 2026-12-07 against
/// arthur@cascade.tax: Google runs its own scheduling for a CalDAV write to
/// the calendar of the event's ORGANIZER and ignores `SCHEDULE-AGENT=CLIENT`.
/// A PUT that creates the event sends every ATTENDEE an invitation, a PUT
/// that changes it an update, a DELETE a cancellation. Calendar API writes
/// send nothing unless `sendUpdates` asks. A copy on another member's
/// calendar is that member's attendee copy and sends nothing, so only the
/// organizer's own Google calendar counts.
pub(crate) fn google_mails_attendees(
    auth_type: &str,
    oauth2_provider: Option<&str>,
    calendar_href: &str,
    organizer_email: &str,
) -> bool {
    auth_type == "oauth2"
        && oauth2_provider == Some("google")
        && crate::google_meet::calendar_id_from_caldav_href(calendar_href)
            .is_some_and(|id| id.trim().eq_ignore_ascii_case(organizer_email.trim()))
}

/// What one user's write-back did: the sources it could not write, and
/// whether one of the writes was Google telling the attendees itself.
#[derive(Default)]
pub(super) struct UserPush {
    pub(super) failures: Vec<String>,
    pub(super) google_notified: bool,
}

/// Email the host when the Google Meet time patch failed for good.
///
/// `details` carries the booking's host identity, and the skip branch only
/// runs when that person is also the Meet owner (`should_skip_caldav_put`
/// requires `elect_meet_owner == user_id`), so this reaches the calendar that
/// is actually out of date.
async fn notify_host_meet_time_desync(
    pool: &SqlitePool,
    key: &[u8; 32],
    booking_uid: &str,
    details: &crate::email::BookingDetails,
    reason: &str,
) {
    // Google error bodies can be long JSON; the host needs the gist, not the payload.
    let reason: String = reason.chars().take(300).collect();
    match crate::email::load_smtp_config(pool, key).await {
        Ok(Some(smtp)) => {
            // The details come from the CalDAV push path, which may not
            // carry the host's language: take it from the booking's host,
            // the user `host_email` belongs to (#209).
            let mut details = details.clone();
            if details.host_language.is_none() {
                details.host_language = booking_host_identity(pool, booking_uid)
                    .await
                    .and_then(|(_, _, language)| language);
            }
            if let Err(e) =
                crate::email::send_host_calendar_sync_failure(&smtp, &details, &reason).await
            {
                tracing::error!(
                    error = %e,
                    uid = %booking_uid,
                    "google meet: could not email the host about the calendar time desync"
                );
            }
        }
        _ => {
            tracing::warn!(
                uid = %booking_uid,
                "google meet: host calendar left at the old time and SMTP is unconfigured, so nobody can be told"
            );
        }
    }
}

/// Push a confirmed booking to ONE user's CalDAV calendar (every source
/// with a write_calendar_href set for them). Most callers want
/// [`caldav_push_booking`], which resolves the right user(s) first; this
/// is for pushes that deliberately target a specific extra calendar
/// (booking claims).
///
/// Returns one message per source the booking could not be written to (or
/// written but not read back), empty when every write landed or the user
/// has nothing to write to, and whether Google emailed the attendees about
/// one of the writes (`google_mails_attendees`). A write that was accepted
/// but could not be read back does not count: when in doubt the guest gets
/// Cascade's own email too.
pub(super) async fn caldav_push_booking_for_user(
    pool: &SqlitePool,
    key: &[u8; 32],
    user_id: &str,
    booking_uid: &str,
    details: &crate::email::BookingDetails,
) -> UserPush {
    let mut failures = Vec::new();
    let mut google_notified = false;
    // Find all sources with write_calendar_href configured for this user
    let sources: Vec<(
        String,
        String,
        String,
        Option<String>,
        String,
        String,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
        String,
    )> = sqlx::query_as(
        "SELECT cs.id, cs.url, cs.username, cs.password_enc, cs.write_calendar_href, cs.auth_type, cs.access_token_enc, cs.token_expires_at, cs.provider_type, cs.oauth2_provider, cs.name
         FROM caldav_sources cs
         JOIN accounts a ON a.id = cs.account_id
         WHERE a.user_id = ? AND cs.enabled = 1 AND cs.write_calendar_href IS NOT NULL",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    if sources.is_empty() {
        // Distinguish "user has no sources" (debug) from "user has sources but none
        // are write-configured" (warn). The second case is almost always a misconfig.
        let unconfigured: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM caldav_sources cs
             JOIN accounts a ON a.id = cs.account_id
             WHERE a.user_id = ? AND cs.enabled = 1 AND cs.write_calendar_href IS NULL",
        )
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap_or(0);

        if unconfigured > 0 {
            tracing::warn!(
                user_id = %user_id,
                uid = %booking_uid,
                unconfigured_sources = unconfigured,
                "calendar write-back skipped: booking confirmed but no source has a write calendar selected. Pick one at /dashboard/sources",
            );
        } else {
            // Not debug: for team bookings this is the assigned member,
            // and members usually expect their calendar to be written.
            // Silence here is what made #147 hard to diagnose.
            tracing::warn!(user_id = %user_id, uid = %booking_uid, "calendar write-back skipped: no enabled CalDAV source for this user");
        }
        return UserPush::default();
    }

    let ics = crate::email::generate_ics_caldav(details);
    let mut preserved_meet_href = false;

    for (
        source_id,
        url,
        username,
        password_enc,
        calendar_href,
        auth_type,
        access_token_enc,
        token_expires_at,
        provider_type,
        oauth2_provider,
        source_name,
    ) in &sources
    {
        if crate::google_meet::should_skip_caldav_put(
            pool,
            booking_uid,
            user_id,
            source_id,
            auth_type,
            oauth2_provider.as_deref(),
        )
        .await
        {
            let stored_href: Option<Option<String>> =
                sqlx::query_scalar("SELECT caldav_calendar_href FROM bookings WHERE uid = ?")
                    .bind(booking_uid)
                    .fetch_optional(pool)
                    .await
                    .ok()
                    .flatten();
            // First confirm: `create_meet_for_booking` just PUT the event at
            // these times with no attendee and attached the Meet. Cascade:
            // the attendees are added now, through the Calendar API with
            // `sendUpdates=all`, so Google's one invitation carries the Meet
            // and the description's links. Reschedule / re-push already have
            // an href and patch the times and the links (rotated by a guest
            // reschedule), and Google sends the attendees the update.
            let first_confirm = stored_href
                .flatten()
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .is_none();
            let mails = google_mails_attendees(
                auth_type,
                oauth2_provider.as_deref(),
                calendar_href,
                &details.host_email,
            );
            let change = if first_confirm {
                crate::google_meet::OwnerEventChange::InviteAttendees
            } else {
                crate::google_meet::OwnerEventChange::MoveTimes
            };
            // Set when Google has no event for this booking at all, so the
            // conference it held is gone too.
            let mut event_missing = false;
            match crate::google_meet::patch_owner_event(
                pool,
                key,
                user_id,
                booking_uid,
                details,
                change,
                &crate::google_meet::LiveGoogleMeetApi,
            )
            .await
            {
                Ok(()) => {
                    google_notified |= mails;
                    tracing::info!(
                        uid = %booking_uid,
                        calendar_href = %calendar_href,
                        first_confirm,
                        "google meet: patched the event through the Calendar API, skipped CalDAV PUT to preserve conferenceData"
                    );
                }
                Err(e) if first_confirm => {
                    // The host's event holds the Meet but no guest. Google
                    // sent nothing, so Cascade's own confirmation goes out.
                    tracing::warn!(
                        error = %e,
                        uid = %booking_uid,
                        "google meet: could not add the attendees to the Meet event"
                    );
                    if e.is::<crate::google_meet::MeetEventMissing>() {
                        // Nothing on the host's calendar: a failure the
                        // dashboard shows and the retry loop tries again
                        // (Google's iCalUID index can lag a fresh PUT).
                        event_missing = true;
                        failures.push(format!("{source_name}: {e:#}"));
                    }
                }
                Err(e) => {
                    event_missing = e.is::<crate::google_meet::MeetEventMissing>();
                    tracing::warn!(
                        error = %e,
                        uid = %booking_uid,
                        "google meet: skipped CalDAV PUT but could not patch event times"
                    );
                    // Retries are exhausted by now. The booking, the guest's
                    // invite and the reminders all hold the new time while the
                    // host's calendar holds the old one, and this Google event
                    // is the only copy the host has -- a log line would leave
                    // them to discover it at the old time.
                    notify_host_meet_time_desync(pool, key, booking_uid, details, &e.to_string())
                        .await;
                }
            }

            // The event *is* on this calendar -- `create_meet_for_booking`
            // PUT it there before attaching the conference. Record the href
            // exactly as the PUT path below does, or the booking looks like
            // it was never pushed: cancellation skips the delete and leaves
            // a ghost event (with its Meet) blocking the host's own
            // availability, the pending-reschedule path never clears the old
            // time, and `cancel_orphaned_bookings` cannot see the booking at
            // all. Recorded even when the time patch failed for another
            // reason, which says nothing about whether the event exists.
            //
            // Cascade: never when Google has no event for this booking. An
            // href then claims an event the next sync cannot find, and the
            // orphan sweep cancels the booking as "deleted by the host"
            // (2026-12-08: an approved Meet reschedule, cancelled 73 seconds
            // later).
            if event_missing {
                tracing::error!(
                    uid = %booking_uid,
                    calendar_href = %calendar_href,
                    "google meet: no event on the host's Google calendar for this booking; not recording it as written"
                );
            } else {
                let _ = sqlx::query("UPDATE bookings SET caldav_calendar_href = ? WHERE uid = ?")
                    .bind(calendar_href)
                    .bind(booking_uid)
                    .execute(pool)
                    .await;
            }
            // Later PUTs to other calendars must not overwrite this: cancel
            // keys off one href, and that has to be the Meet-holding calendar.
            preserved_meet_href = true;
            continue;
        }

        tracing::debug!(uid = %booking_uid, calendar_href = %calendar_href, provider = %provider_type, "pushing booking to calendar");

        let provider = match write_provider_for_source(
            pool,
            key,
            source_id,
            url,
            username,
            password_enc.as_deref(),
            auth_type,
            access_token_enc.as_deref(),
            token_expires_at.as_deref(),
            provider_type,
        )
        .await
        {
            Ok(p) => p,
            Err(e) => {
                tracing::error!(url = %url, error = format!("{e:#}"), "calendar write-back failed: could not build client");
                failures.push(format!("{source_name}: {e:#}"));
                continue;
            }
        };

        // A 2xx on the write is not proof the host sees the event (#162):
        // read it back by UID before calling it written.
        let written =
            crate::providers::put_and_verify(provider.as_ref(), calendar_href, booking_uid, &ics)
                .await;
        let event_may_exist = match &written {
            Ok(()) => true,
            Err(e) => e.event_may_exist(),
        };

        // Record which calendar href the booking was pushed to (last successful
        // one), unless a Meet skip already pinned the Meet-holding calendar.
        // Also recorded when the write was accepted but could not be read
        // back: the event may still be there, and cancellation keys its
        // delete off this href.
        if event_may_exist && !preserved_meet_href {
            let _ = sqlx::query("UPDATE bookings SET caldav_calendar_href = ? WHERE uid = ?")
                .bind(calendar_href)
                .bind(booking_uid)
                .execute(pool)
                .await;
        }

        match written {
            Ok(()) => {
                google_notified |= google_mails_attendees(
                    auth_type,
                    oauth2_provider.as_deref(),
                    calendar_href,
                    &details.host_email,
                );
                tracing::info!(uid = %booking_uid, calendar_href = %calendar_href, "calendar write-back succeeded (verified)");
            }
            Err(e) => {
                tracing::error!(uid = %booking_uid, calendar_href = %calendar_href, error = %e, "calendar write-back failed");
                failures.push(format!("{source_name}: {e}"));
            }
        }
    }
    UserPush {
        failures,
        google_notified,
    }
}

/// A calendar client for one of a user's write-back sources, whatever its
/// protocol, built through the shared provider factory (which decrypts the
/// credential and refreshes an OAuth2 token when required). Cascade:
/// read-only providers (Microsoft 365, published calendar feeds) are refused
/// here, so even a stale `write_calendar_href` can never turn them into a
/// write-back target.
#[allow(clippy::too_many_arguments)]
async fn write_provider_for_source(
    pool: &SqlitePool,
    key: &[u8; 32],
    source_id: &str,
    url: &str,
    username: &str,
    password_enc: Option<&str>,
    auth_type: &str,
    access_token_enc: Option<&str>,
    token_expires_at: Option<&str>,
    provider_type: &str,
) -> anyhow::Result<Box<dyn crate::providers::CalendarProvider>> {
    if !crate::providers::factory::supports_write_back(provider_type) {
        anyhow::bail!(
            "{} sources are read-only and cannot receive bookings",
            crate::providers::factory::label(provider_type)
        );
    }
    crate::providers::build_provider_for_source(
        pool,
        key,
        source_id,
        provider_type,
        url,
        username,
        password_enc,
        auth_type,
        access_token_enc,
        token_expires_at,
    )
    .await
}

/// Cascade: how a booking leaves a Google calendar that organizes it. Its
/// other copies (non-Google servers, another member's attendee copy) are
/// deleted over CalDAV either way, which emails nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GoogleRemoval {
    /// A CalDAV DELETE: Google emails every attendee its own cancellation.
    Notify,
    /// A Calendar API delete with `sendUpdates=none`: nobody is emailed,
    /// because Cascade sends the guest something Google cannot say (a
    /// reschedule awaiting approval, the host's reason for cancelling). Falls
    /// back to a CalDAV DELETE when the API call fails: a stray Google email
    /// beats an event left blocking the host's calendar.
    Silent,
}

/// One write source a booking's event may be deleted from.
struct DeleteSource {
    id: String,
    url: String,
    username: String,
    password_enc: Option<String>,
    calendar_href: String,
    auth_type: String,
    access_token_enc: Option<String>,
    token_expires_at: Option<String>,
    provider_type: String,
    oauth2_provider: Option<String>,
}

type DeleteSourceRow = (
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
);

impl From<DeleteSourceRow> for DeleteSource {
    fn from(row: DeleteSourceRow) -> Self {
        let (
            id,
            url,
            username,
            password_enc,
            calendar_href,
            auth_type,
            access_token_enc,
            token_expires_at,
            provider_type,
            oauth2_provider,
        ) = row;
        Self {
            id,
            url,
            username,
            password_enc,
            calendar_href,
            auth_type,
            access_token_enc,
            token_expires_at,
            provider_type,
            oauth2_provider,
        }
    }
}

const DELETE_SOURCE_COLUMNS: &str = "cs.id, cs.url, cs.username, cs.password_enc, cs.write_calendar_href, cs.auth_type, cs.access_token_enc, cs.token_expires_at, cs.provider_type, cs.oauth2_provider";

/// Delete the booking's event from one source at `calendar_href`. Returns
/// whether Google emailed the attendees about it (`google_mails_attendees`).
async fn delete_from_source(
    pool: &SqlitePool,
    key: &[u8; 32],
    source: &DeleteSource,
    calendar_href: &str,
    booking_uid: &str,
    organizer_email: Option<&str>,
    removal: GoogleRemoval,
) -> bool {
    let organizes = organizer_email.is_some_and(|email| {
        google_mails_attendees(
            &source.auth_type,
            source.oauth2_provider.as_deref(),
            calendar_href,
            email,
        )
    });
    if organizes && removal == GoogleRemoval::Silent {
        match crate::google_meet::delete_event_silently(
            pool,
            key,
            &source.id,
            source.access_token_enc.as_deref(),
            source.token_expires_at.as_deref(),
            calendar_href,
            booking_uid,
            &crate::google_meet::LiveGoogleMeetApi,
        )
        .await
        {
            Ok(()) => {
                tracing::info!(uid = %booking_uid, calendar = %calendar_href, "calendar event deleted without Google emailing the attendees");
                return false;
            }
            Err(e) => {
                tracing::warn!(uid = %booking_uid, calendar = %calendar_href, error = %e, "silent Google delete failed, deleting over CalDAV");
            }
        }
    }
    let client = match crate::providers::build_provider_for_source(
        pool,
        key,
        &source.id,
        &source.provider_type,
        &source.url,
        &source.username,
        source.password_enc.as_deref(),
        &source.auth_type,
        source.access_token_enc.as_deref(),
        source.token_expires_at.as_deref(),
    )
    .await
    {
        Ok(c) => c,
        Err(_) => return false,
    };
    match client.delete_event(calendar_href, booking_uid).await {
        Ok(()) => organizes,
        Err(e) => {
            tracing::error!(uid = %booking_uid, calendar = %calendar_href, error = %e, "calendar event delete failed");
            false
        }
    }
}

/// Delete a booking from a user's CalDAV calendar by looking up their write-enabled source directly.
/// Used for team bookings where we don't track per-booking caldav_calendar_href.
async fn caldav_delete_for_user(
    pool: &SqlitePool,
    key: &[u8; 32],
    user_id: &str,
    booking_uid: &str,
    organizer_email: Option<&str>,
    removal: GoogleRemoval,
) -> bool {
    let sources: Vec<DeleteSourceRow> = sqlx::query_as(&format!(
        "SELECT {DELETE_SOURCE_COLUMNS}
         FROM caldav_sources cs
         JOIN accounts a ON a.id = cs.account_id
         WHERE a.user_id = ? AND cs.enabled = 1 AND cs.write_calendar_href IS NOT NULL"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let mut google_notified = false;
    for source in sources.into_iter().map(DeleteSource::from) {
        let href = source.calendar_href.clone();
        google_notified |= delete_from_source(
            pool,
            key,
            &source,
            &href,
            booking_uid,
            organizer_email,
            removal,
        )
        .await;
    }

    // Remove cached event
    let _ = sqlx::query(
        "DELETE FROM events WHERE uid = ? AND calendar_id IN (
            SELECT c.id FROM calendars c
            JOIN caldav_sources cs ON cs.id = c.source_id
            JOIN accounts a ON a.id = cs.account_id
            WHERE a.user_id = ?
        )",
    )
    .bind(booking_uid)
    .bind(user_id)
    .execute(pool)
    .await;
    google_notified
}

/// Delete a booking from the host's CalDAV calendar. A Google calendar that
/// organizes the event emails the attendees its own cancellation
/// (`GoogleRemoval::Notify`); see [`caldav_delete_booking_with`].
pub(crate) async fn caldav_delete_booking(
    pool: &SqlitePool,
    key: &[u8; 32],
    user_id: &str,
    booking_uid: &str,
) -> bool {
    caldav_delete_booking_with(pool, key, user_id, booking_uid, GoogleRemoval::Notify).await
}

/// Delete a booking from the host's CalDAV calendar(s). Returns whether
/// Google emailed the guest a cancellation itself (`google_mails_attendees`),
/// in which case the caller sends the guest and the guest-added attendees no
/// cancellation of its own.
pub(crate) async fn caldav_delete_booking_with(
    pool: &SqlitePool,
    key: &[u8; 32],
    user_id: &str,
    booking_uid: &str,
    removal: GoogleRemoval,
) -> bool {
    // Check if this booking was pushed to CalDAV
    let info: Option<(String,)> = sqlx::query_as(
        "SELECT caldav_calendar_href FROM bookings WHERE uid = ? AND caldav_calendar_href IS NOT NULL",
    )
    .bind(booking_uid)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);

    let calendar_href = match info {
        Some((href,)) => href,
        None => {
            tracing::debug!(uid = %booking_uid, "calendar delete skipped: booking was never pushed");
            return false;
        }
    };

    // The ORGANIZER the write-back wrote: Google only emails from that
    // person's own calendar.
    let organizer_email = booking_host_identity(pool, booking_uid)
        .await
        .map(|(_, email, _)| email);
    let organizer_email = organizer_email.as_deref();

    // Resolve whose calendar the event actually lives on (#147): the
    // assigned member's, every member's for collective, else the caller's.
    let targets = booking_write_targets(pool, booking_uid, user_id).await;
    if targets.len() > 1 {
        // Collective: one stored href cannot describe N member calendars;
        // delete by uid from every member's write sources instead.
        let mut google_notified = false;
        for target in &targets {
            google_notified |=
                caldav_delete_for_user(pool, key, target, booking_uid, organizer_email, removal)
                    .await;
        }
        return google_notified;
    }
    let target = targets.first().map(String::as_str).unwrap_or(user_id);

    async fn find_source(pool: &SqlitePool, user: &str, href: &str) -> Option<DeleteSource> {
        sqlx::query_as::<_, DeleteSourceRow>(&format!(
            "SELECT {DELETE_SOURCE_COLUMNS}
             FROM caldav_sources cs
             JOIN accounts a ON a.id = cs.account_id
             WHERE a.user_id = ? AND cs.enabled = 1 AND cs.write_calendar_href = ?
             LIMIT 1"
        ))
        .bind(user)
        .bind(href)
        .fetch_optional(pool)
        .await
        .unwrap_or(None)
        .map(DeleteSource::from)
    }

    let mut cache_user = target;
    let mut source = find_source(pool, target, &calendar_href).await;
    if source.is_none() && target != user_id {
        // Pre-#147 bookings were pushed to the event type owner's
        // calendar; the stored href then belongs to them, not the
        // assigned member. Clean up where the event actually is.
        source = find_source(pool, user_id, &calendar_href).await;
        if source.is_some() {
            cache_user = user_id;
        }
    }

    let Some(source) = source else {
        // The href no longer matches any write source (write calendar
        // changed since the push). Best effort: delete by uid from the
        // target's current write sources.
        tracing::warn!(uid = %booking_uid, user_id = %target, href = %calendar_href, "calendar delete: stored href matches no write source, falling back to delete-by-uid");
        return caldav_delete_for_user(pool, key, target, booking_uid, organizer_email, removal)
            .await;
    };

    let google_notified = delete_from_source(
        pool,
        key,
        &source,
        &calendar_href,
        booking_uid,
        organizer_email,
        removal,
    )
    .await;

    // Also remove the cached event from local DB so it doesn't block availability
    let _ = sqlx::query(
        "DELETE FROM events WHERE uid = ? AND calendar_id IN (
            SELECT c.id FROM calendars c
            JOIN caldav_sources cs ON cs.id = c.source_id
            JOIN accounts a ON a.id = cs.account_id
            WHERE a.user_id = ?
        )",
    )
    .bind(booking_uid)
    .bind(cache_user)
    .execute(pool)
    .await;
    google_notified
}

// --- Shared resource reservation (write-back) ---

/// Resources a booking must reserve: its assigned resource in round-robin
/// mode, every attached resource in 'all' mode. Tuple: (resource_id,
/// caldav_url or derived, caldav_username, caldav_password_enc).
async fn booking_resources_to_reserve(
    pool: &SqlitePool,
    booking_uid: &str,
    for_release: bool,
) -> Vec<(String, Option<String>, Option<String>, Option<String>)> {
    let booking: Option<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT b.event_type_id, b.assigned_resource_id, et.resource_scheduling_mode
         FROM bookings b JOIN event_types et ON et.id = b.event_type_id
         WHERE b.uid = ?",
    )
    .bind(booking_uid)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    let Some((et_id, assigned, mode)) = booking else {
        return Vec::new();
    };

    // The booking's stored assignment is fetched directly, NOT through the
    // junction, so a resource that was detached from the event type after
    // the reservation was written still gets released. The junction list
    // covers 'all' mode.
    let mut rows: Vec<(
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
    )> = Vec::new();
    if let Some(rid) = &assigned {
        if let Some(row) = sqlx::query_as(
            "SELECT id, feed_url, caldav_url, caldav_username, caldav_password
             FROM resources WHERE id = ?",
        )
        .bind(rid)
        .fetch_optional(pool)
        .await
        .unwrap_or(None)
        {
            rows.push(row);
        }
    }
    // Push targets are mode-aware (round_robin reserves only the assigned
    // resource). Release targets ignore the CURRENT mode: it may have been
    // flipped since the reservation was written, and deleting a uid that
    // was never pushed to a resource is a tolerated no-op.
    if for_release || mode != "round_robin" {
        let attached: Vec<(
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        )> = sqlx::query_as(
            "SELECT r.id, r.feed_url, r.caldav_url, r.caldav_username, r.caldav_password
             FROM resources r
             JOIN event_type_resources etr ON etr.resource_id = r.id
             WHERE etr.event_type_id = ?",
        )
        .bind(&et_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
        for row in attached {
            if !rows.iter().any(|(id, _, _, _, _)| *id == row.0) {
                rows.push(row);
            }
        }
    }

    rows.into_iter()
        .map(|(id, feed_url, caldav_url, user, pw)| {
            let url = caldav_url
                .filter(|u| !u.is_empty())
                .or_else(|| crate::resources::derive_caldav_url(&feed_url));
            (id, url, user, pw)
        })
        .collect()
}

/// Credential candidates for writing to a resource calendar, in trust order:
/// the resource's own service account first, then members who opted in
/// (`users.lend_resource_write`) and have a CalDAV source on the same server
/// origin, preferring the booking's assigned host.
pub(super) async fn resource_write_candidates(
    pool: &SqlitePool,
    key: &[u8; 32],
    caldav_url: &str,
    service_username: Option<&str>,
    service_password_enc: Option<&str>,
    preferred_user_id: Option<&str>,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();

    if let (Some(u), Some(enc)) = (service_username, service_password_enc) {
        if !u.is_empty() {
            if let Ok(p) = crate::crypto::decrypt_password(key, enc) {
                out.push((u.to_string(), p));
            }
        }
    }

    let Some(origin) = crate::resources::url_origin(caldav_url) else {
        return out;
    };

    let mut members: Vec<(String, String, Option<String>, String)> = sqlx::query_as(
        "SELECT u.id, cs.username, cs.password_enc, cs.url
         FROM users u
         JOIN accounts a ON a.user_id = u.id
         JOIN caldav_sources cs ON cs.account_id = a.id
         WHERE u.lend_resource_write = 1 AND u.enabled = 1 AND cs.enabled = 1
           AND cs.password_enc IS NOT NULL",
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    // Assigned host first, then stable order.
    members.sort_by_key(|(uid, _, _, _)| Some(uid.as_str()) != preferred_user_id);
    for (_, username, password_enc, source_url) in members {
        if crate::resources::url_origin(&source_url).as_ref() != Some(&origin) {
            continue;
        }
        if let Some(enc) = password_enc.as_deref() {
            if let Ok(p) = crate::crypto::decrypt_password(key, enc) {
                out.push((username, p));
            }
        }
    }
    out
}

/// Push the booking into each required resource calendar (reservation).
/// Uses the booking's own uid, so a re-push (reschedule) overwrites in
/// place. Failure is non-fatal: the booking stays confirmed and calrs' own
/// DB check keeps blocking the resource; the failure is logged for admins.
pub(super) async fn resource_push_booking(
    pool: &SqlitePool,
    key: &[u8; 32],
    booking_uid: &str,
    details: &crate::email::BookingDetails,
) {
    let targets = booking_resources_to_reserve(pool, booking_uid, false).await;
    if targets.is_empty() {
        return;
    }
    let preferred: Option<String> =
        sqlx::query_scalar("SELECT assigned_user_id FROM bookings WHERE uid = ?")
            .bind(booking_uid)
            .fetch_optional(pool)
            .await
            .unwrap_or(None)
            .flatten();
    // A resource calendar is shared, often published as a public feed: the
    // reservation carries the slot, never what the guest typed.
    let ics = crate::email::generate_ics_caldav(&crate::email::BookingDetails {
        notes: None,
        guest_phone: None,
        calendar_links: None,
        ..details.clone()
    });

    for (resource_id, caldav_url, service_user, service_pw) in &targets {
        let Some(url) = caldav_url else {
            tracing::debug!(resource_id = %resource_id, "resource reservation skipped: read-only (no CalDAV URL)");
            continue;
        };
        let candidates = resource_write_candidates(
            pool,
            key,
            url,
            service_user.as_deref(),
            service_pw.as_deref(),
            preferred.as_deref(),
        )
        .await;
        if candidates.is_empty() {
            tracing::warn!(resource_id = %resource_id, uid = %booking_uid, "resource reservation skipped: no write credentials available");
            continue;
        }
        let mut written = false;
        for (username, password) in &candidates {
            let client = crate::caldav::CaldavClient::new(url, username, password);
            match client.put_event(url, booking_uid, &ics).await {
                Ok(()) => {
                    tracing::info!(resource_id = %resource_id, uid = %booking_uid, writer = %username, "resource reservation written");
                    written = true;
                    break;
                }
                Err(e) => {
                    tracing::warn!(resource_id = %resource_id, writer = %username, error = %e, "resource reservation write failed, trying next credentials");
                }
            }
        }
        if !written {
            tracing::error!(resource_id = %resource_id, uid = %booking_uid, "resource reservation failed with all credentials; booking stays confirmed, resource calendar not updated");
        }
    }
}

/// Delete the booking's reservation from each required resource calendar.
/// Deletes by uid, so it works regardless of which credentials originally
/// wrote the event.
/// Human label of the resources reserved for a booking, for host-facing
/// emails: the assigned resource's name in round-robin mode, the attached
/// resource names in 'all' mode. None when the event type uses no
/// resources.
pub(super) async fn booking_resource_label(pool: &SqlitePool, booking_uid: &str) -> Option<String> {
    let booking: Option<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT b.event_type_id, b.assigned_resource_id, et.resource_scheduling_mode
         FROM bookings b JOIN event_types et ON et.id = b.event_type_id
         WHERE b.uid = ?",
    )
    .bind(booking_uid)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    let (et_id, assigned, mode) = booking?;
    let names: Vec<String> = if mode == "round_robin" {
        match assigned {
            Some(rid) => sqlx::query_scalar("SELECT name FROM resources WHERE id = ?")
                .bind(&rid)
                .fetch_optional(pool)
                .await
                .unwrap_or(None)
                .into_iter()
                .collect(),
            None => Vec::new(),
        }
    } else {
        sqlx::query_scalar(
            "SELECT r.name FROM resources r
             JOIN event_type_resources etr ON etr.resource_id = r.id
             WHERE etr.event_type_id = ? ORDER BY r.name",
        )
        .bind(&et_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
    };
    if names.is_empty() {
        None
    } else {
        Some(names.join(", "))
    }
}

/// What the guest typed into the booking form that the host should keep:
/// the notes, and the phone number when the event type collects one (a phone
/// stored before the mode was switched off is not shown). Paths that rebuild
/// `BookingDetails` from the row (approval, reschedule, claim, reminders) use
/// this so the host emails and the calendar event carry what the booking
/// form's own emails did (#261). The write-back retry, the Meet path and the
/// pending sweep read them here too rather than from their own row queries,
/// whose copies had already drifted (#266).
pub(crate) async fn booking_guest_input(
    pool: &SqlitePool,
    booking_uid: &str,
) -> (Option<String>, Option<String>) {
    let row: Option<(Option<String>, Option<String>, String)> = sqlx::query_as(
        "SELECT b.notes, b.guest_phone, et.sms_phone_mode
         FROM bookings b JOIN event_types et ON et.id = b.event_type_id
         WHERE b.uid = ?",
    )
    .bind(booking_uid)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    let Some((notes, phone, phone_mode)) = row else {
        return (None, None);
    };
    let notes = notes.filter(|n| !n.trim().is_empty());
    let phone = phone
        .filter(|p| !p.trim().is_empty())
        .filter(|_| crate::sms::collects_phone(&phone_mode));
    (notes, phone)
}

/// Cascade: the collective co-hosts listed on a booking's invitation as
/// attendees, besides its organizer (`BookingDetails::host_attendees`).
///
/// Members come from the event type's current eligible roster (enabled, with
/// a positive weight) for a collective booking that has no single assignee.
/// The organizer, the guest and any guest-added attendee are left out, since
/// an iCalendar organizer must not also be an attendee and every address
/// appears once; comparison is case-insensitive. Hosts already get their own
/// host notifications, so these addresses never receive the guest-style
/// attendee email.
pub(crate) async fn booking_collective_host_attendees(
    pool: &SqlitePool,
    booking_uid: &str,
    organizer_email: &str,
    guest_email: &str,
    additional_attendees: &[String],
) -> Vec<String> {
    let collective: Vec<String> = sqlx::query_scalar(
        "SELECT COALESCE(u.booking_email, u.email)
         FROM bookings b
         JOIN event_types et ON et.id = b.event_type_id
         JOIN team_members tm ON tm.team_id = et.team_id
         JOIN users u ON u.id = tm.user_id
         LEFT JOIN event_type_member_weights etw
           ON etw.user_id = u.id AND etw.event_type_id = et.id
         WHERE b.uid = ? AND b.assigned_user_id IS NULL
           AND et.scheduling_mode = 'collective'
           AND u.enabled = 1 AND COALESCE(etw.weight, 1) > 0
         ORDER BY u.name",
    )
    .bind(booking_uid)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let mut seen: std::collections::HashSet<String> = [organizer_email, guest_email]
        .into_iter()
        .chain(additional_attendees.iter().map(String::as_str))
        .map(|email| email.trim().to_lowercase())
        .collect();
    collective
        .into_iter()
        .filter(|email| {
            let normalized = email.trim().to_lowercase();
            !normalized.is_empty() && seen.insert(normalized)
        })
        .collect()
}

/// The additional attendees the guest invited, for paths that rebuild
/// `BookingDetails` from the row: without them an approved or rescheduled
/// booking's calendar event lists only the guest. One order for every push,
/// so a rewrite never reorders the ATTENDEE lines.
pub(crate) async fn booking_additional_attendees(
    pool: &SqlitePool,
    booking_uid: &str,
) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT ba.email FROM booking_attendees ba
         JOIN bookings b ON b.id = ba.booking_id
         WHERE b.uid = ? ORDER BY ba.created_at, ba.email",
    )
    .bind(booking_uid)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

/// The SEQUENCE of the booking's invite, bumped by each reschedule (#267).
/// Every path that rebuilds an invite, a cancellation or a calendar push
/// from the row reads it here, so a moved booking's copies update in place
/// and its cancellation is not ignored as older than the copy it cancels.
pub(crate) async fn booking_ics_sequence(pool: &SqlitePool, booking_uid: &str) -> u32 {
    sqlx::query_scalar::<_, i64>("SELECT ics_sequence FROM bookings WHERE uid = ?")
        .bind(booking_uid)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0)
}

/// Cascade: the guest's Reschedule and Cancel links for the calendar event's
/// description (`BookingDetails::calendar_links`), from the tokens stored on
/// the booking at the moment of the write, so a guest reschedule (which
/// rotates them) writes its new links. `None` without a public base URL or
/// a booking.
pub(crate) async fn booking_guest_links(
    pool: &SqlitePool,
    booking_uid: &str,
) -> Option<crate::email::CalendarLinks> {
    let base = crate::settings::base_url()?;
    let base = base.trim_end_matches('/');
    let (cancel_token, reschedule_token, cancel_notice_min, reschedule_notice_min, language): (
        Option<String>,
        Option<String>,
        Option<i32>,
        Option<i32>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT b.cancel_token, b.reschedule_token, et.cancel_notice_min, et.reschedule_notice_min, b.language
         FROM bookings b JOIN event_types et ON et.id = b.event_type_id
         WHERE b.uid = ?",
    )
    .bind(booking_uid)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()?;
    let url = |kind: &str, token: Option<String>| {
        token
            .filter(|t| !t.trim().is_empty())
            .map(|t| format!("{base}/booking/{kind}/{t}"))
    };
    Some(crate::email::CalendarLinks {
        reschedule_url: url("reschedule", reschedule_token),
        cancel_url: url("cancel", cancel_token),
        reschedule_notice_min,
        cancel_notice_min,
        language: crate::email::supported_language(language),
    })
}

/// Saved language of the watcher who claimed the booking, under the address
/// the claim listed them as an attendee with (#267). The attendee emails a
/// later reschedule or cancellation sends them read it instead of the
/// guest's. Empty when nobody claimed it or the claimant has no saved one.
pub(crate) async fn booking_attendee_languages(
    pool: &SqlitePool,
    booking_uid: &str,
) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT COALESCE(u.booking_email, u.email), u.language FROM bookings b
         JOIN users u ON u.id = b.claimed_by_user_id WHERE b.uid = ?",
    )
    .bind(booking_uid)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
    .into_iter()
    .filter_map(|(email, lang)| crate::email::supported_language(lang).map(|l| (email, l)))
    .collect()
}

/// Fill in who holds the invite of a booking being cancelled, declined or
/// expired (#267): whether it was ever confirmed (`first_confirmed_at`), and
/// then its additional attendees with their languages. A booking never
/// confirmed sent no invite, so its attendees are left empty and get
/// nothing. `was_pending` says the booking ended while awaiting approval:
/// if it was confirmed before, that was a reschedule, and the times on the
/// row are the requested ones rather than those of the copies.
pub(crate) async fn with_invite_holders(
    pool: &SqlitePool,
    details: crate::email::CancellationDetails,
    was_pending: bool,
) -> crate::email::CancellationDetails {
    let invite_sent = sqlx::query_scalar::<_, bool>(
        "SELECT first_confirmed_at IS NOT NULL FROM bookings WHERE uid = ?",
    )
    .bind(&details.uid)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
    .unwrap_or(false);
    if !invite_sent {
        return crate::email::CancellationDetails {
            invite_sent: false,
            reschedule_pending: false,
            additional_attendees: Vec::new(),
            attendee_languages: Vec::new(),
            ..details
        };
    }
    crate::email::CancellationDetails {
        invite_sent: true,
        reschedule_pending: was_pending,
        additional_attendees: booking_additional_attendees(pool, &details.uid).await,
        attendee_languages: booking_attendee_languages(pool, &details.uid).await,
        ..details
    }
}

/// Release one specific resource's reservation for a booking, fetched by
/// id (used when a reschedule re-pick moves the booking off a resource the
/// row no longer references).
pub(super) async fn resource_release_one(
    pool: &SqlitePool,
    key: &[u8; 32],
    booking_uid: &str,
    resource_id: &str,
) {
    let row: Option<(String, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT feed_url, caldav_url, caldav_username, caldav_password FROM resources WHERE id = ?",
    )
    .bind(resource_id)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    let Some((feed_url, caldav_url, service_user, service_pw)) = row else {
        return;
    };
    let url = caldav_url
        .filter(|u| !u.is_empty())
        .or_else(|| crate::resources::derive_caldav_url(&feed_url));
    release_reservation_target(
        pool,
        key,
        booking_uid,
        resource_id,
        url.as_deref(),
        service_user.as_deref(),
        service_pw.as_deref(),
    )
    .await;
}

/// Shared per-resource release: remote DELETE with credential candidates,
/// then local cache cleanup so availability recovers immediately.
async fn release_reservation_target(
    pool: &SqlitePool,
    key: &[u8; 32],
    booking_uid: &str,
    resource_id: &str,
    caldav_url: Option<&str>,
    service_user: Option<&str>,
    service_pw: Option<&str>,
) {
    if let Some(url) = caldav_url {
        let candidates =
            resource_write_candidates(pool, key, url, service_user, service_pw, None).await;
        let mut deleted = false;
        for (username, password) in &candidates {
            let client = crate::caldav::CaldavClient::new(url, username, password);
            match client.delete_event(url, booking_uid).await {
                Ok(()) => {
                    deleted = true;
                    break;
                }
                Err(e) => {
                    tracing::warn!(resource_id = %resource_id, writer = %username, error = %e, "resource reservation delete failed, trying next credentials");
                }
            }
        }
        if candidates.is_empty() {
            tracing::error!(resource_id = %resource_id, uid = %booking_uid, "resource reservation release skipped: no write credentials available; remove the event manually from the resource calendar");
        } else if !deleted {
            tracing::error!(resource_id = %resource_id, uid = %booking_uid, "resource reservation could not be released; remove the event manually from the resource calendar");
        }
    }
    let _ = sqlx::query("DELETE FROM resource_events WHERE resource_id = ? AND uid = ?")
        .bind(resource_id)
        .bind(booking_uid)
        .execute(pool)
        .await;
}

pub(crate) async fn resource_delete_booking(pool: &SqlitePool, key: &[u8; 32], booking_uid: &str) {
    let targets = booking_resources_to_reserve(pool, booking_uid, true).await;
    for (resource_id, caldav_url, service_user, service_pw) in &targets {
        release_reservation_target(
            pool,
            key,
            booking_uid,
            resource_id,
            caldav_url.as_deref(),
            service_user.as_deref(),
            service_pw.as_deref(),
        )
        .await;
    }
}
