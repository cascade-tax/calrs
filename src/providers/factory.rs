//! Construct a [`CalendarProvider`] from a `caldav_sources` row.
//!
//! Centralising the dispatch here keeps the rest of the codebase ignorant of
//! which protocol a source uses. Add a new back-end by extending the match in
//! `build_provider`.

use anyhow::{bail, Result};
use sqlx::SqlitePool;

use super::CalendarProvider;

/// Provider type stored in `caldav_sources.provider_type`.
pub mod kinds {
    pub const CALDAV: &str = "caldav";
    pub const EWS: &str = "ews";
    pub const MICROSOFT: &str = "microsoft";
    /// A private iCalendar feed (`super::super::published_ics`), read-only.
    pub const PUBLISHED_ICS: &str = "published_ics";
}

/// Build a provider client for the given source row.
///
/// `provider_type` is the value stored in `caldav_sources.provider_type`. The
/// other parameters are the URL / username / decrypted password — any of them
/// may carry provider-specific meaning (e.g. for EWS the URL is the
/// `Exchange.asmx` endpoint, for CalDAV it is the discovery URL).
pub fn build_provider(
    provider_type: &str,
    url: &str,
    username: &str,
    password: &str,
) -> Result<Box<dyn CalendarProvider>> {
    match provider_type {
        kinds::CALDAV => Ok(Box::new(super::caldav::CaldavProvider::new(
            url, username, password,
        ))),
        kinds::EWS => Ok(Box::new(crate::ews::EwsProvider::new(
            url, username, password,
        ))),
        kinds::PUBLISHED_ICS => Ok(Box::new(super::published_ics::PublishedIcsProvider::new(
            password,
        ))),
        other => bail!("Unknown calendar provider type: '{}'", other),
    }
}

/// Build the provider of a stored source that syncs through snapshots
/// ([`crate::commands::sync::sync_provider_source`]): Microsoft 365, with its
/// token refreshed as needed, or a published feed, whose URL is its secret.
/// `None` for the kinds with a sync of their own (CalDAV, EWS).
pub async fn snapshot_provider(
    pool: &SqlitePool,
    key: &[u8; 32],
    source_id: &str,
    provider_type: &str,
    password_enc: Option<&str>,
) -> Option<Result<Box<dyn CalendarProvider>>> {
    match provider_type {
        kinds::MICROSOFT => {
            Some(crate::microsoft_oauth::build_provider_for_source(pool, key, source_id).await)
        }
        kinds::PUBLISHED_ICS => Some(
            password_enc
                .ok_or_else(|| anyhow::anyhow!("Published calendar source is missing its URL"))
                .and_then(|encrypted| crate::crypto::decrypt_password(key, encrypted))
                .and_then(|feed_url| build_provider(provider_type, "", "", &feed_url)),
        ),
        _ => None,
    }
}

/// Validate a URL based on the provider type. CalDAV and EWS both reject
/// non-http(s) and SSRF-prone hostnames.
pub fn validate_url(provider_type: &str, url: &str) -> Result<()> {
    match provider_type {
        kinds::CALDAV | kinds::EWS => crate::caldav::validate_caldav_url(url),
        kinds::PUBLISHED_ICS => super::published_ics::validate_subscription_url(url).map(|_| ()),
        other => bail!("Unknown calendar provider type: '{}'", other),
    }
}

/// Human-readable label for UI listings.
pub fn label(provider_type: &str) -> &'static str {
    match provider_type {
        kinds::CALDAV => "CalDAV",
        kinds::EWS => "Microsoft Exchange (EWS)",
        kinds::MICROSOFT => "Microsoft 365 / Outlook",
        kinds::PUBLISHED_ICS => "Published calendar (ICS)",
        _ => "Unknown",
    }
}

/// Whether bookings may be written to a source of this kind.
///
/// Microsoft 365 is connected with `Calendars.Read` and a published feed is a
/// download, so neither can hold a booking: they are never offered or used as
/// a write target, and a sync of one never looks up, verifies or cancels a
/// booking. A kind this build does not know is read-only.
pub fn supports_write_back(provider_type: &str) -> bool {
    matches!(provider_type, kinds::CALDAV | kinds::EWS)
}

/// [`supports_write_back`] as a condition on a `caldav_sources cs` row.
pub const WRITABLE_SOURCE_SQL: &str = "cs.provider_type IN ('caldav', 'ews')";

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_caldav_and_exchange_take_bookings() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        for (kind, writable) in [
            (kinds::CALDAV, true),
            (kinds::EWS, true),
            (kinds::MICROSOFT, false),
            (kinds::PUBLISHED_ICS, false),
            ("microsoft_graph", false),
            ("something-new", false),
        ] {
            assert_eq!(supports_write_back(kind), writable, "{kind}");
            let sql: bool = sqlx::query_scalar(&format!(
                "SELECT {WRITABLE_SOURCE_SQL} FROM (SELECT ? AS provider_type) cs"
            ))
            .bind(kind)
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(sql, writable, "{kind} in SQL");
        }
    }
}
