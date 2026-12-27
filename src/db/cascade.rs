//! Cascade: brings a database of the 1.20.6-based fork onto upstream's
//! migration history, once, before any pending migration runs.
//!
//! The fork numbered its own `064_microsoft_graph` and `074_booking_firm`
//! among upstream's files, which shifted upstream's 064-072 to 065-073.
//! `_migrations` records names, so without this step upstream's files would
//! run a second time under their own names.

use anyhow::{bail, Context, Result};
use sqlx::SqlitePool;
use std::collections::HashSet;

/// Names the fork recorded, and the file that holds the same SQL today.
const RENAMED: [(&str, &str); 10] = [
    ("065_booking_time_version", "064_booking_time_version"),
    ("066_pending_slot_hold", "065_pending_slot_hold"),
    ("067_public_page_language", "066_public_page_language"),
    ("068_captcha_wasm_url", "067_captcha_wasm_url"),
    ("069_writeback_failures", "068_writeback_failures"),
    ("070_source_sync_errors", "069_source_sync_errors"),
    ("071_booking_organizer", "070_booking_organizer"),
    ("072_booking_first_confirmed", "071_booking_first_confirmed"),
    ("073_booking_ics_sequence", "072_booking_ics_sequence"),
    ("074_booking_firm", "20261106163551_booking_firm"),
];

/// The fork's Microsoft 365 schema, under its current and its first name.
const MICROSOFT_GRAPH: [&str; 2] = ["064_microsoft_graph", "062_microsoft_graph"];
const MICROSOFT_OAUTH: &str = "20261108100216_microsoft_oauth";

/// Upstream's unique index on a team's event type slugs, see
/// [`free_team_slugs`].
pub(super) const TEAM_SLUG_INDEX: &str = "074_team_event_type_slug_unique";

/// Renames the fork's migration records and reconciles its Microsoft schema
/// with upstream's, in one transaction. Does nothing on any other database.
pub(super) async fn adopt_fork_history(pool: &SqlitePool) -> Result<()> {
    let tracked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_migrations')",
    )
    .fetch_one(pool)
    .await?;
    if !tracked {
        return Ok(());
    }
    let recorded: HashSet<String> = sqlx::query_scalar("SELECT name FROM _migrations")
        .fetch_all(pool)
        .await?
        .into_iter()
        .collect();
    let mut renames: Vec<(&str, &str)> = RENAMED
        .into_iter()
        .filter(|(old, _)| recorded.contains(*old))
        .collect();
    let microsoft = MICROSOFT_GRAPH
        .into_iter()
        .find(|name| recorded.contains(*name));
    renames.extend(microsoft.map(|old| (old, MICROSOFT_OAUTH)));
    if renames.is_empty() {
        return Ok(());
    }

    let mut tx = pool.begin().await?;
    if microsoft.is_some() {
        adopt_microsoft(&mut tx).await?;
    }
    for (old, new) in &renames {
        if recorded.contains(*new) {
            bail!("the database records migration {old} and its replacement {new}; restore it from a backup");
        }
        sqlx::query("UPDATE _migrations SET name = ? WHERE name = ?")
            .bind(new)
            .bind(old)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    tracing::info!(
        renamed = renames.len(),
        "adopted the migration history of Cascade's 1.20.6 fork"
    );
    Ok(())
}

/// The fork's schema is the first three columns of upstream's, with another
/// default tenant. Upstream's own file runs, so the schema is the one of a
/// new database, and the configured values move across.
async fn adopt_microsoft(tx: &mut sqlx::SqliteConnection) -> Result<()> {
    let upstream = super::MIGRATIONS
        .iter()
        .find(|(name, _)| *name == MICROSOFT_OAUTH)
        .map(|(_, sql)| *sql)
        .context("upstream's Microsoft migration is missing")?;
    sqlx::raw_sql(
        "ALTER TABLE auth_config RENAME COLUMN microsoft_oauth2_client_id TO fork_client_id;
         ALTER TABLE auth_config RENAME COLUMN microsoft_oauth2_client_secret TO fork_client_secret;
         ALTER TABLE auth_config RENAME COLUMN microsoft_oauth2_tenant TO fork_tenant;",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::raw_sql(upstream).execute(&mut *tx).await?;
    sqlx::raw_sql(
        "UPDATE auth_config SET microsoft_oauth2_client_id = fork_client_id,
             microsoft_oauth2_client_secret = fork_client_secret,
             microsoft_oauth2_tenant = fork_tenant;
         ALTER TABLE auth_config DROP COLUMN fork_client_id;
         ALTER TABLE auth_config DROP COLUMN fork_client_secret;
         ALTER TABLE auth_config DROP COLUMN fork_tenant;",
    )
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// The fork's Microsoft sign-ins are not carried into upstream's Microsoft
/// code. Such a source becomes upstream's kind, switched off and without its
/// tokens, and asks its host to connect again; that reconnect takes the row
/// over. Runs once the sync error columns exist.
pub(super) async fn disconnect_fork_microsoft(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        "UPDATE caldav_sources SET provider_type = 'microsoft', enabled = 0,
             access_token_enc = NULL, refresh_token_enc = NULL, token_expires_at = NULL,
             last_full_sync = NULL,
             last_sync_error = 'Reconnect this Microsoft calendar: its sign-in is from an earlier version of Cascade.',
             last_sync_error_at = datetime('now'),
             sync_failing_since = COALESCE(sync_failing_since, datetime('now'))
          WHERE provider_type = 'microsoft_graph'",
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Gives every team event type its own slug before upstream's 074 builds its
/// unique index. 074 renames a duplicate to `slug-<start of its id>` without
/// checking that this is free, so the index (and startup) could fail. This
/// follows the same rule (the oldest keeps the URL) and picks a longer suffix
/// where the first is taken in the team or in the creator's account.
pub(super) async fn free_team_slugs(pool: &SqlitePool) -> Result<()> {
    let done: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM _migrations WHERE name = ?)")
        .bind(TEAM_SLUG_INDEX)
        .fetch_one(pool)
        .await?;
    if done {
        return Ok(());
    }
    let mut tx = pool.begin().await?;
    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT id, account_id, team_id, slug FROM event_types WHERE team_id IS NOT NULL
         ORDER BY COALESCE(created_at, ''), id",
    )
    .fetch_all(&mut *tx)
    .await?;
    let mut kept = HashSet::new();
    for (id, account_id, team_id, slug) in rows {
        if kept.insert((team_id.clone(), slug.clone())) {
            continue;
        }
        let short: String = id.chars().take(8).collect();
        let mut candidate = format!("{slug}-{short}");
        let mut attempt = 0;
        while sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM event_types WHERE slug = ? AND (team_id = ? OR account_id = ?))",
        )
        .bind(&candidate)
        .bind(&team_id)
        .bind(&account_id)
        .fetch_one(&mut *tx)
        .await?
        {
            attempt += 1;
            candidate = format!("{slug}-{id}-{attempt}");
        }
        sqlx::query("UPDATE event_types SET slug = ? WHERE id = ?")
            .bind(&candidate)
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        tracing::warn!(event_type = %id, slug = %candidate, "renamed a duplicate team event type slug");
        kept.insert((team_id, candidate));
    }
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests;
