//! Upgrades of databases built from the fork's own 74 migration files, kept
//! verbatim in `src/db/fixtures/1.20.6-cascade`.

use super::super::{migrate, MIGRATIONS};
use super::*;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

const KEY: [u8; 32] = [5; 32];
const APPLIED: &str = "2026-12-08 00:00:00";

async fn memory_pool() -> SqlitePool {
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            SqliteConnectOptions::from_str("sqlite::memory:")
                .unwrap()
                .foreign_keys(true),
        )
        .await
        .unwrap()
}

/// The fork's migrations, by name.
fn fork_migrations() -> BTreeMap<String, String> {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/db/fixtures/1.20.6-cascade"
    );
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            (
                path.file_stem().unwrap().to_str().unwrap().to_string(),
                std::fs::read_to_string(&path).unwrap(),
            )
        })
        .collect()
}

/// A database as the fork left it after its migrations up to `last`.
async fn fork_database(last: &str, legacy_microsoft_name: bool) -> SqlitePool {
    let pool = memory_pool().await;
    sqlx::raw_sql(
        "CREATE TABLE _migrations (name TEXT PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')))",
    )
    .execute(&pool)
    .await
    .unwrap();
    for (name, sql) in fork_migrations().range(..=last.to_string()) {
        sqlx::raw_sql(sql).execute(&pool).await.unwrap();
        let recorded = match name.as_str() {
            "064_microsoft_graph" if legacy_microsoft_name => "062_microsoft_graph",
            name => name,
        };
        sqlx::query("INSERT INTO _migrations (name, applied_at) VALUES (?, ?)")
            .bind(recorded)
            .bind(APPLIED)
            .execute(&pool)
            .await
            .unwrap();
    }
    pool
}

/// Representative content of the production database, with made-up people.
async fn fill(pool: &SqlitePool) {
    let enc = |text: &str| crate::crypto::encrypt_password(&KEY, text).unwrap();
    let value = |text: &str| crate::crypto::encrypt_value(&KEY, text).unwrap();
    sqlx::raw_sql(
        "INSERT INTO users (id, email, name, password_hash, role, auth_provider, oidc_subject, username, language)
             VALUES ('u1', 'ann@example.com', 'Ann', 'hash', 'admin', 'local', NULL, 'ann', 'en'),
                    ('u2', 'bob@example.com', 'Bob', NULL, 'user', 'oidc', 'sub-2', 'bob', NULL);
         INSERT INTO accounts (id, name, email, timezone, user_id)
             VALUES ('a1', 'Ann', 'ann@example.com', 'America/Los_Angeles', 'u1'),
                    ('a2', 'Bob', 'bob@example.com', 'America/New_York', 'u2');
         INSERT INTO sessions (id, user_id, expires_at) VALUES ('s1', 'u1', '2099-01-01 00:00:00');
         INSERT INTO teams (id, name, slug, created_by) VALUES ('t1', 'Sales', 'sales', 'u1');
         INSERT INTO team_members (team_id, user_id, role) VALUES ('t1', 'u1', 'admin'), ('t1', 'u2', 'member');
         INSERT INTO event_types (id, account_id, slug, title, duration_min, team_id, scheduling_mode)
             VALUES ('e1', 'a1', 'intro', 'Intro', 30, NULL, 'round_robin'),
                    ('e2', 'a1', 'demo', 'Demo', 45, 't1', 'collective');
         INSERT INTO availability_rules (id, event_type_id, day_of_week, start_time, end_time)
             VALUES ('r1', 'e1', 1, '09:00', '17:00');
         INSERT INTO bookings (id, event_type_id, uid, guest_name, guest_email, guest_timezone, start_at, end_at,
                               status, cancel_token, reschedule_token, assigned_user_id, caldav_calendar_href, time_version, firm, ics_sequence)
             VALUES ('b1', 'e1', 'uid-1', 'Guest', 'g@example.net', 'UTC', '2026-08-03T09:00:00', '2026-08-03T09:30:00',
                     'confirmed', 'c1', 'r1', NULL, NULL, 0, NULL, 0),
                    ('b2', 'e2', 'uid-2', 'Guest', 'g@example.net', 'UTC', '2027-01-04T17:00:00Z', '2027-01-04T17:45:00Z',
                     'confirmed', 'c2', 'r2', 'u2', '/dav/ann/events/', 1, 'Smith & Co', 2),
                    ('b3', 'e2', 'uid-3', 'Guest', 'g@example.net', 'UTC', '2027-01-05T17:00:00Z', '2027-01-05T17:45:00Z',
                     'pending', 'c3', 'r3', 'u1', NULL, 1, 'Jones LLP', 0),
                    ('b4', 'e1', 'uid-4', 'Guest', 'g@example.net', 'UTC', '2027-01-06T17:00:00Z', '2027-01-06T17:30:00Z',
                     'cancelled', 'c4', 'r4', NULL, NULL, 1, NULL, 1);
         INSERT INTO booking_attendees (id, booking_id, email) VALUES ('ba1', 'b2', 'colleague@example.net');",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE auth_config SET google_oauth2_client_id = 'google-client', google_oauth2_client_secret = ?,
             microsoft_oauth2_client_id = '00000000-0000-0000-0000-000000000001', microsoft_oauth2_client_secret = ?,
             microsoft_oauth2_tenant = 'example.onmicrosoft.com', meeting_webhook_secret = ?",
    )
    .bind(value("google-secret"))
    .bind(value("microsoft-secret"))
    .bind(value("webhook-secret"))
    .execute(pool)
    .await
    .unwrap();
    // The sources production holds are the four Google ones and the feed. The
    // Microsoft ones are what a database of the fork could hold.
    let google = "https://apidata.googleusercontent.com/caldav/v2/";
    let graph = "https://graph.microsoft.com/v1.0";
    for (id, account, provider_type, oauth, url) in [
        ("google1", "a1", "caldav", "google", google),
        ("google2", "a1", "caldav", "google", google),
        ("google3", "a2", "caldav", "google", google),
        ("google4", "a2", "caldav", "google", google),
        ("ms1", "a1", "microsoft_graph", "microsoft", graph),
        ("ms2", "a2", "microsoft_graph", "microsoft", graph),
    ] {
        sqlx::query(
            "INSERT INTO caldav_sources (id, account_id, name, url, username, auth_type, oauth2_provider,
                 access_token_enc, refresh_token_enc, token_expires_at, provider_type, last_full_sync)
             VALUES (?, ?, 'Calendar', ?, 'host@example.com', 'oauth2', ?, ?, ?, '2099-01-01T00:00:00+00:00', ?, '2026-12-26 00:00:00')",
        )
        .bind(id)
        .bind(account)
        .bind(url)
        .bind(oauth)
        .bind(enc(&format!("{id}-access")))
        .bind(enc(&format!("{id}-refresh")))
        .bind(provider_type)
        .execute(pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO calendars (id, source_id, href, display_name, ctag, sync_token) VALUES (?, ?, ?, 'Main', 'ctag', 'state')")
            .bind(format!("cal-{id}"))
            .bind(id)
            .bind(format!("/{id}/"))
            .execute(pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO events (id, calendar_id, uid, summary, start_at, end_at) VALUES (?, ?, ?, 'Busy', '2027-01-04T10:00:00', '2027-01-04T11:00:00')")
            .bind(format!("ev-{id}"))
            .bind(format!("cal-{id}"))
            .bind(format!("uid-{id}"))
            .execute(pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO caldav_sources (id, account_id, name, url, username, auth_type, password_enc, provider_type)
         VALUES ('feed', 'a2', 'Feed', 'https://calendar.example.com/private.ics', 'feed', 'basic', ?, 'published_ics')",
    )
    .bind(enc("feed-secret"))
    .execute(pool)
    .await
    .unwrap();
    sqlx::raw_sql(
        "INSERT INTO calendars (id, source_id, href, ctag, sync_token) VALUES ('cal-feed', 'feed', '/feed/', 'ctag', 'state');
         UPDATE caldav_sources SET write_calendar_href = '/' || id || '/' WHERE id NOT IN ('google3', 'google4');",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn strings(pool: &SqlitePool, sql: &str) -> Vec<String> {
    sqlx::query_scalar(sql).fetch_all(pool).await.unwrap()
}

async fn recorded(pool: &SqlitePool) -> Vec<String> {
    strings(pool, "SELECT name FROM _migrations ORDER BY name").await
}

async fn tables(pool: &SqlitePool) -> Vec<String> {
    strings(
        pool,
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )
    .await
}

/// Every column, foreign key, index and trigger, whatever the column order:
/// an upgraded database got some columns in another order.
async fn schema(pool: &SqlitePool) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for table in tables(pool).await {
        for sql in [
            "SELECT 'column ' || name || ' ' || type || ' ' || \"notnull\" || ' ' || COALESCE(dflt_value, '-') || ' ' || pk FROM pragma_table_info('T')",
            "SELECT 'key ' || \"from\" || ' ' || \"table\" || ' ' || COALESCE(\"to\", '-') || ' ' || on_delete FROM pragma_foreign_key_list('T')",
            "SELECT 'index ' || (SELECT group_concat(COALESCE(name, '-')) FROM pragma_index_info(l.name)) || ' ' || \"unique\" || ' ' || partial FROM pragma_index_list('T') l",
        ] {
            for line in strings(pool, &sql.replace("'T'", &format!("'{table}'"))).await {
                out.insert(format!("{table}: {line}"));
            }
        }
    }
    out.extend(
        strings(
            pool,
            "SELECT type || ' ' || name || ' ' || sql FROM sqlite_master
             WHERE type IN ('index', 'trigger', 'view') AND sql IS NOT NULL",
        )
        .await,
    );
    out
}

/// Every row of every table, over the columns in `columns`.
async fn rows(
    pool: &SqlitePool,
    columns: &BTreeMap<String, Vec<String>>,
) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for (table, names) in columns {
        let row = names
            .iter()
            .map(|c| format!("'{c}=' || quote(\"{c}\")"))
            .collect::<Vec<_>>()
            .join(" || ' ' || ");
        out.insert(
            table.clone(),
            strings(
                pool,
                &format!("SELECT {row} AS line FROM {table} ORDER BY line"),
            )
            .await,
        );
    }
    out
}

async fn columns(pool: &SqlitePool) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for table in tables(pool).await {
        if table != "_migrations" {
            let sql = format!("SELECT name FROM pragma_table_info('{table}')");
            out.insert(table, strings(pool, &sql).await);
        }
    }
    out
}

async fn assert_sound(pool: &SqlitePool) {
    assert_eq!(strings(pool, "PRAGMA integrity_check").await, ["ok"]);
    let broken = sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(pool)
        .await
        .unwrap();
    assert!(broken.is_empty(), "{} broken foreign keys", broken.len());
}

/// The production upgrade: same schema and migration names as a new
/// database, nothing already applied runs again, and every stored value
/// survives. The second pass is a database that still records the Microsoft
/// schema under its first name.
#[tokio::test]
async fn a_fork_database_upgrades_to_the_schema_of_a_new_one() {
    let fresh = memory_pool().await;
    migrate(&fresh).await.unwrap();
    let registered: Vec<&str> = MIGRATIONS.iter().map(|(name, _)| *name).collect();
    assert_eq!(recorded(&fresh).await, registered);

    for legacy_microsoft_name in [false, true] {
        let pool = fork_database("999", legacy_microsoft_name).await;
        assert_eq!(recorded(&pool).await.len(), 74);
        fill(&pool).await;
        let old_columns = columns(&pool).await;
        let mut expected = rows(&pool, &old_columns).await;

        migrate(&pool).await.unwrap();

        assert_eq!(recorded(&pool).await, registered);
        assert_eq!(schema(&pool).await, schema(&fresh).await);
        assert_sound(&pool).await;
        let kept: Vec<String> =
            sqlx::query_scalar("SELECT name FROM _migrations WHERE applied_at = ? ORDER BY name")
                .bind(APPLIED)
                .fetch_all(&pool)
                .await
                .unwrap();
        let mut adopted: Vec<&str> = registered[..72].to_vec();
        adopted.extend(["20261106163551_booking_firm", MICROSOFT_OAUTH]);
        assert_eq!(kept, adopted, "nothing already applied ran again");

        // Every value is byte for byte what it was, credentials included,
        // but for two things: read-only sources lose their write calendar
        // and sync state, and the fork's Microsoft sources (next test) are
        // switched off.
        let sources = expected.get_mut("caldav_sources").unwrap();
        sources.retain(|line| !line.contains("'microsoft_graph'"));
        assert_eq!(sources.len(), 5);
        for line in sources {
            *line = line.replace("write_calendar_href='/feed/'", "write_calendar_href=NULL");
        }
        for line in expected.get_mut("calendars").unwrap() {
            if !line.contains("source_id='google") {
                *line = line
                    .replace("ctag='ctag'", "ctag=NULL")
                    .replace("sync_token='state'", "sync_token=NULL");
            }
        }
        let mut after = rows(&pool, &old_columns).await;
        after
            .get_mut("caldav_sources")
            .unwrap()
            .retain(|line| !line.contains("provider_type='microsoft'"));
        for (table, before) in &expected {
            assert_eq!(&after[table], before, "{table}");
        }

        assert_eq!(
            strings(
                &pool,
                "SELECT id FROM calendars WHERE read_only = 1 ORDER BY id"
            )
            .await,
            ["cal-feed", "cal-ms1", "cal-ms2"]
        );

        // A second start changes nothing.
        let all_columns = columns(&pool).await;
        let settled = rows(&pool, &all_columns).await;
        migrate(&pool).await.unwrap();
        assert_eq!(recorded(&pool).await, registered);
        assert_eq!(rows(&pool, &all_columns).await, settled);
    }
}

/// The sign-ins and secrets the fork stored open with the 2.0 readers.
#[tokio::test]
async fn stored_sign_ins_work_after_the_upgrade() {
    let pool = fork_database("999", false).await;
    fill(&pool).await;
    migrate(&pool).await.unwrap();

    let config = crate::microsoft_oauth::load_config(&pool).await.unwrap();
    assert_eq!(config.tenant, "example.onmicrosoft.com");
    assert_eq!(
        *crate::crypto::decrypt_value(&KEY, &config.secret_enc).unwrap(),
        "microsoft-secret"
    );
    for id in ["google1", "google2", "google3", "google4"] {
        let (access, refresh): (String, String) = sqlx::query_as(
            "SELECT access_token_enc, refresh_token_enc FROM caldav_sources WHERE id = ? AND enabled = 1",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        for (stored, kind) in [(access, "access"), (refresh, "refresh")] {
            assert_eq!(
                *crate::crypto::decrypt_password(&KEY, &stored).unwrap(),
                format!("{id}-{kind}")
            );
        }
    }
    let feed: String = sqlx::query_scalar(
        "SELECT password_enc FROM caldav_sources WHERE id = 'feed' AND enabled = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        *crate::crypto::decrypt_password(&KEY, &feed).unwrap(),
        "feed-secret"
    );
}

/// The fork's Microsoft sign-ins are not converted: the source is switched
/// off without its tokens and asks the host to connect again.
#[tokio::test]
async fn a_fork_microsoft_source_asks_to_be_connected_again() {
    let pool = fork_database("999", false).await;
    fill(&pool).await;
    migrate(&pool).await.unwrap();
    assert_eq!(
        strings(
            &pool,
            "SELECT id || ' ' || enabled || ' ' || (access_token_enc IS NULL AND refresh_token_enc IS NULL
                    AND token_expires_at IS NULL AND last_full_sync IS NULL AND microsoft_user_id IS NULL AND write_calendar_href IS NULL
                    AND last_sync_error_at IS NOT NULL AND sync_failing_since IS NOT NULL) || ' ' || last_sync_error
             FROM caldav_sources WHERE provider_type = 'microsoft' ORDER BY id"
        )
        .await,
        ["ms1", "ms2"].map(|id| format!(
            "{id} 0 1 Reconnect this Microsoft calendar: its sign-in is from an earlier version of Cascade."
        ))
    );
    assert!(strings(
        &pool,
        "SELECT id FROM caldav_sources WHERE provider_type = 'microsoft_graph'"
    )
    .await
    .is_empty());
}

/// The fork's older production baseline (1.18.0) skips a release.
#[tokio::test]
async fn an_older_fork_database_upgrades_too() {
    let fresh = memory_pool().await;
    migrate(&fresh).await.unwrap();
    let pool = fork_database("065_booking_time_version", true).await;
    sqlx::raw_sql(
        "INSERT INTO users (id, email, name) VALUES ('u1', 'ann@example.com', 'Ann');
         INSERT INTO accounts (id, name, email, timezone, user_id) VALUES ('a1', 'Ann', 'ann@example.com', 'UTC', 'u1');
         INSERT INTO caldav_sources (id, account_id, name, url, username, provider_type)
             VALUES ('ms', 'a1', 'Calendar', 'https://graph.microsoft.com/v1.0', 'ann@example.com', 'microsoft_graph');",
    )
    .execute(&pool)
    .await
    .unwrap();
    migrate(&pool).await.unwrap();
    assert_eq!(recorded(&pool).await, recorded(&fresh).await);
    assert_eq!(schema(&pool).await, schema(&fresh).await);
    assert_eq!(
        strings(
            &pool,
            "SELECT id FROM caldav_sources WHERE provider_type = 'microsoft' AND enabled = 0"
        )
        .await,
        ["ms"]
    );
}

/// A history no release wrote stops the upgrade with nothing changed.
#[tokio::test]
async fn a_contradictory_history_is_refused_whole() {
    let pool = fork_database("999", false).await;
    sqlx::query("INSERT INTO _migrations (name) VALUES ('064_booking_time_version')")
        .execute(&pool)
        .await
        .unwrap();
    let (names, before) = (recorded(&pool).await, schema(&pool).await);
    let error = migrate(&pool).await.unwrap_err().to_string();
    assert!(error.contains("065_booking_time_version"), "{error}");
    assert_eq!(recorded(&pool).await, names);
    assert_eq!(schema(&pool).await, before);
}

/// A migration that fails after the renaming step. Each migration commits by
/// itself, so the database keeps upstream's names and every step before the
/// failing one: 2.0 finishes it at the next start, and the fork's own program,
/// which knows those steps by other names, can no longer open it.
#[tokio::test]
async fn an_upgrade_that_fails_midway_is_finished_by_the_next_start() {
    const FAILS: &str = "20261107214059_user_time_off";
    let fresh = memory_pool().await;
    migrate(&fresh).await.unwrap();
    let pool = fork_database("999", false).await;
    fill(&pool).await;
    let people = strings(&pool, "SELECT id || email FROM users ORDER BY id").await;
    let bookings = "SELECT id || status || start_at FROM bookings ORDER BY id";
    let booked = strings(&pool, bookings).await;
    sqlx::query("CREATE TABLE user_time_off (id TEXT)")
        .execute(&pool)
        .await
        .unwrap();

    let error = migrate(&pool).await.unwrap_err().to_string();
    assert!(error.contains("user_time_off"), "{error}");

    let left = recorded(&pool).await;
    let expected: Vec<String> = MIGRATIONS
        .iter()
        .map(|(name, _)| name.to_string())
        // The fork's Microsoft step has a later one's name upstream.
        .filter(|name| name.as_str() < FAILS || name == "20261108100216_microsoft_oauth")
        .collect();
    assert_eq!(left, expected);
    assert!(
        fork_migrations().keys().any(|name| !left.contains(name)),
        "the fork's program would run its own steps again"
    );
    assert_eq!(strings(&pool, "PRAGMA integrity_check").await, ["ok"]);
    assert_eq!(strings(&pool, bookings).await, booked);

    sqlx::query("DROP TABLE user_time_off")
        .execute(&pool)
        .await
        .unwrap();
    migrate(&pool).await.unwrap();
    assert_eq!(recorded(&pool).await, recorded(&fresh).await);
    assert_eq!(schema(&pool).await, schema(&fresh).await);
    assert_eq!(strings(&pool, bookings).await, booked);
    assert_eq!(
        strings(&pool, "SELECT id || email FROM users ORDER BY id").await,
        people
    );
}

/// Upstream's 074 names a duplicate `slug-<start of its id>`. Where that is
/// taken, by the team or by the creator's own event types, its unique index
/// (or the account's) refused the database.
#[tokio::test]
async fn duplicate_team_slugs_get_a_free_name() {
    let pool = fork_database("999", false).await;
    fill(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO event_types (id, account_id, slug, title, duration_min, team_id, created_at) VALUES
             ('11111111-a', 'a1', 'call', 'Oldest', 30, 't1', '2026-01-01 00:00:00'),
             ('22222222-a', 'a2', 'call', 'Second', 30, 't1', '2026-01-02 00:00:00'),
             ('33333333-a', 'a1', 'call-22222222', 'Squatter', 30, 't1', '2026-01-03 00:00:00'),
             ('44444444-a', 'a1', 'talk', 'Oldest talk', 30, 't1', '2026-01-01 00:00:00'),
             ('55555555-a', 'a2', 'talk', 'Second talk', 30, 't1', '2026-01-02 00:00:00'),
             ('66666666-a', 'a2', 'talk-55555555', 'Personal', 30, NULL, '2026-01-03 00:00:00'),
             ('77777777-a', 'a2', 'demo', 'Newer demo', 30, 't1', '2099-01-01 00:00:00');",
    )
    .execute(&pool)
    .await
    .unwrap();

    migrate(&pool).await.unwrap();

    assert_eq!(
        strings(
            &pool,
            "SELECT id || ' ' || slug FROM event_types WHERE length(id) = 10 ORDER BY id"
        )
        .await,
        [
            "11111111-a call",
            "22222222-a call-22222222-a-1",
            "33333333-a call-22222222",
            "44444444-a talk",
            "55555555-a talk-55555555-a-1",
            "66666666-a talk-55555555",
            "77777777-a demo-77777777",
        ]
    );
}
