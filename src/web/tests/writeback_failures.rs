// Calendar write-back failures: verify, record, retry (#162). A child of
// `web::tests`, so it shares that module's helpers.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DavMode {
    /// Accept writes and keep them.
    Ok,
    /// Answer 201 to a PUT and keep nothing: the Yandex case from #162.
    Drop,
    /// Refuse writes with a 400.
    Reject,
}

/// A tiny CalDAV collection on loopback: PUT, HEAD, PROPFIND and DELETE by
/// path. Keeps each stored event's body so a test can read what the calendar
/// got.
struct MockDav {
    mode: std::sync::Mutex<DavMode>,
    stored: std::sync::Mutex<std::collections::HashMap<String, String>>,
    puts: std::sync::atomic::AtomicUsize,
    /// Answer every HEAD with 400, as iCloud does.
    head_bad_request: std::sync::atomic::AtomicBool,
}

impl MockDav {
    fn set_mode(&self, mode: DavMode) {
        *self.mode.lock().unwrap() = mode;
    }
    fn refuse_head_with_400(&self) {
        self.head_bad_request
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    fn puts(&self) -> usize {
        self.puts.load(std::sync::atomic::Ordering::SeqCst)
    }
    fn stored(&self) -> usize {
        self.stored.lock().unwrap().len()
    }
    /// The body of the one event the collection holds.
    fn only_event(&self) -> String {
        let stored = self.stored.lock().unwrap();
        assert_eq!(stored.len(), 1, "expected one stored event");
        stored.values().next().unwrap().clone()
    }
}

/// Start a mock CalDAV server and return its base URL.
async fn spawn_mock_dav(mode: DavMode) -> (String, Arc<MockDav>) {
    use axum::http::{Method, StatusCode, Uri};
    let dav = Arc::new(MockDav {
        mode: std::sync::Mutex::new(mode),
        stored: std::sync::Mutex::new(std::collections::HashMap::new()),
        puts: std::sync::atomic::AtomicUsize::new(0),
        head_bad_request: std::sync::atomic::AtomicBool::new(false),
    });
    let state = dav.clone();
    let app = Router::new().fallback(move |method: Method, uri: Uri, body: String| {
        let dav = state.clone();
        async move {
            let path = uri.path().to_string();
            if method == Method::PUT {
                dav.puts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mode = *dav.mode.lock().unwrap();
                match mode {
                    DavMode::Reject => (StatusCode::BAD_REQUEST, String::new()),
                    DavMode::Drop => (StatusCode::CREATED, String::new()),
                    DavMode::Ok => {
                        dav.stored.lock().unwrap().insert(path, body);
                        (StatusCode::CREATED, String::new())
                    }
                }
            } else if method == Method::HEAD {
                let status = if dav
                    .head_bad_request
                    .load(std::sync::atomic::Ordering::SeqCst)
                {
                    StatusCode::BAD_REQUEST
                } else if dav.stored.lock().unwrap().contains_key(&path) {
                    StatusCode::OK
                } else {
                    StatusCode::NOT_FOUND
                };
                (status, String::new())
            } else if method.as_str() == "PROPFIND" {
                // Always 207, as servers do: whether the event exists is the
                // resource's own status inside the body, not the outer one.
                let inner = if dav.stored.lock().unwrap().contains_key(&path) {
                    "<d:propstat><d:prop><d:getetag>\"1\"</d:getetag></d:prop>\
                     <d:status>HTTP/1.1 200 OK</d:status></d:propstat>"
                } else {
                    "<d:status>HTTP/1.1 404 Not Found</d:status>"
                };
                let xml = format!(
                    "<?xml version=\"1.0\"?><d:multistatus xmlns:d=\"DAV:\"><d:response>\
                     <d:href>{path}</d:href>{inner}</d:response></d:multistatus>"
                );
                (StatusCode::MULTI_STATUS, xml)
            } else if method == Method::DELETE {
                dav.stored.lock().unwrap().remove(&path);
                (StatusCode::NO_CONTENT, String::new())
            } else {
                (StatusCode::METHOD_NOT_ALLOWED, String::new())
            }
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://127.0.0.1:{port}/dav/"), dav)
}

/// A host with a write source on a fresh mock server, and a confirmed
/// booking ten days out. Returns (pool, mock, host id, booking id, uid).
async fn writeback_fixture(mode: DavMode) -> (SqlitePool, Arc<MockDav>, String, String, String) {
    let pool = setup_test_db().await;
    let host = insert_role_user(&pool, "host@wb.test", "user").await;
    let et_id = insert_personal_et(&pool, &host, "wb").await;
    let (base, dav) = spawn_mock_dav(mode).await;
    seed_write_source(&pool, &host, &base).await;
    let id = insert_v1_booking(
        &pool,
        &et_id,
        "guest@wb.test",
        Utc::now() + Duration::days(10),
        30,
        "confirmed",
        &[],
    )
    .await;
    let uid = format!("uid-{id}");
    (pool, dav, host, id, uid)
}

#[allow(clippy::type_complexity)]
async fn writeback_state(
    pool: &SqlitePool,
    id: &str,
) -> (Option<String>, i64, Option<String>, Option<String>, String) {
    sqlx::query_as(
        "SELECT writeback_error, writeback_attempts, writeback_next_attempt_at, caldav_calendar_href, status \
         FROM bookings WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Push the booking the way a booking handler does.
async fn push_fresh(pool: &SqlitePool, host: &str, uid: &str) {
    let (details, _) = writeback::writeback_details(pool, uid).await.unwrap();
    caldav_push_booking(pool, &[0u8; 32], host, uid, &details).await;
}

#[test]
fn retry_schedule_backs_off_and_stops() {
    let now = Utc::now();
    assert_eq!(
        writeback::next_attempt_at(1, now),
        Some(now + Duration::minutes(5))
    );
    assert_eq!(
        writeback::next_attempt_at(2, now),
        Some(now + Duration::minutes(15))
    );
    assert_eq!(
        writeback::next_attempt_at(writeback::MAX_ATTEMPTS - 1, now),
        Some(now + Duration::minutes(480))
    );
    assert_eq!(
        writeback::next_attempt_at(writeback::MAX_ATTEMPTS, now),
        None
    );
    assert_eq!(writeback::next_attempt_at(0, now), None);
}

/// The #162 repro: the server accepts the PUT, the event is not there. The
/// booking stays confirmed, the failure is recorded and a retry scheduled.
#[tokio::test]
async fn unreadable_writeback_is_recorded_and_the_booking_stays_confirmed() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Drop).await;
    push_fresh(&pool, &host, &uid).await;

    let (error, attempts, next, href, status) = writeback_state(&pool, &id).await;
    assert_eq!(status, "confirmed");
    let error = error.expect("the failure must be recorded");
    assert!(error.contains("not readable back"), "{error}");
    assert!(error.contains("Work calendar"), "names the source: {error}");
    assert_eq!(attempts, 1);
    assert!(next.is_some(), "a retry is scheduled");
    assert_eq!(
        href.as_deref(),
        Some("/dav/cal/"),
        "the write was accepted, so cancellation must still try to delete it"
    );
    assert_eq!(dav.puts(), 1);
}

/// A refused write is recorded too, and does not claim an href: there is
/// nothing on the calendar for a cancellation to delete.
#[tokio::test]
async fn refused_writeback_is_recorded_without_an_href() {
    let (pool, _dav, host, id, uid) = writeback_fixture(DavMode::Reject).await;
    push_fresh(&pool, &host, &uid).await;

    let (error, attempts, _, href, _) = writeback_state(&pool, &id).await;
    assert!(error.unwrap().contains("400"));
    assert_eq!(attempts, 1);
    assert_eq!(href, None);
}

#[tokio::test]
async fn verified_writeback_records_nothing() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Ok).await;
    push_fresh(&pool, &host, &uid).await;

    let (error, attempts, next, href, _) = writeback_state(&pool, &id).await;
    assert_eq!(error, None);
    assert_eq!(attempts, 0);
    assert_eq!(next, None);
    assert_eq!(href.as_deref(), Some("/dav/cal/"));
    assert_eq!(dav.stored(), 1);
}

/// iCloud stores the event but answers the verifying HEAD with 400. The
/// check falls back to PROPFIND, as for 405 and 501, instead of recording a
/// failure and rewriting the event eight times.
#[tokio::test]
async fn head_refused_with_400_is_verified_by_propfind() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Ok).await;
    dav.refuse_head_with_400();
    push_fresh(&pool, &host, &uid).await;

    let (error, attempts, next, _, _) = writeback_state(&pool, &id).await;
    assert_eq!(error, None);
    assert_eq!(attempts, 0);
    assert_eq!(next, None);
    assert_eq!(dav.puts(), 1);
}

/// The other half: HEAD is refused with 400 and the server dropped the event.
/// PROPFIND answers 207 with a 404 for the event itself, and that must be read
/// as a failed write-back, not as confirmation by the outer 207.
#[tokio::test]
async fn propfind_207_reporting_a_missing_event_is_a_failure() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Drop).await;
    dav.refuse_head_with_400();
    push_fresh(&pool, &host, &uid).await;

    let (error, attempts, next, _, status) = writeback_state(&pool, &id).await;
    assert_eq!(status, "confirmed");
    let error = error.expect("the failure must be recorded");
    assert!(error.contains("not readable back"), "{error}");
    assert_eq!(attempts, 1);
    assert!(next.is_some(), "a retry is scheduled");
}

/// A retry that lands clears the failure, and retrying never duplicates the
/// event: the PUT is keyed on the booking uid.
#[tokio::test]
async fn retry_success_clears_the_error_without_duplicating() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Drop).await;
    push_fresh(&pool, &host, &uid).await;
    assert!(writeback_state(&pool, &id).await.0.is_some());

    // Not due yet: nothing happens.
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], Utc::now()).await,
        0
    );

    dav.set_mode(DavMode::Ok);
    let later = Utc::now() + Duration::minutes(10);
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], later).await,
        1
    );
    let (error, attempts, next, _, status) = writeback_state(&pool, &id).await;
    assert_eq!(error, None);
    assert_eq!(attempts, 0);
    assert_eq!(next, None);
    assert_eq!(status, "confirmed");
    assert_eq!(dav.stored(), 1);

    // Nothing left to retry, and a second push replaces the same event.
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], later).await,
        0
    );
    push_fresh(&pool, &host, &uid).await;
    assert_eq!(dav.stored(), 1, "a re-push must not add a second event");
}

/// #266: a retry rebuilds the event with the same guest input as the first
/// push: the notes. Cascade: and the guest's links, never the phone, which
/// Google would show every attendee.
#[tokio::test]
async fn a_retried_writeback_keeps_the_notes_and_links_but_not_the_phone() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Reject).await;
    sqlx::query(
        "UPDATE event_types SET sms_phone_mode = 'optional' \
         WHERE id = (SELECT event_type_id FROM bookings WHERE id = ?)",
    )
    .bind(&id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE bookings SET guest_phone = '+33612345678', notes = 'Bring the quote' WHERE id = ?",
    )
    .bind(&id)
    .execute(&pool)
    .await
    .unwrap();
    push_fresh(&pool, &host, &uid).await;
    assert_eq!(dav.stored(), 0);

    dav.set_mode(DavMode::Ok);
    let later = Utc::now() + Duration::minutes(10);
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], later).await,
        1
    );
    let event = dav.only_event();
    assert!(!event.contains("+33612345678"), "{event}");
    assert!(event.contains("Bring the quote"), "{event}");
    let cancel_token: String = sqlx::query_scalar("SELECT cancel_token FROM bookings WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let unfolded = event.replace("\r\n ", "");
    assert!(
        unfolded.contains(&format!("https://cal.test/booking/cancel/{cancel_token}")),
        "{event}"
    );
}

/// #266: a claim listed the claimant before the attendees the guest invited,
/// the reverse of every later push. Cascade: and the re-pushed event carries
/// no phone, in any language.
#[tokio::test]
async fn a_claim_keeps_the_attendee_order_and_no_phone() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let (app, pool, _, et_id) = setup_test_app().await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE email = 'test@example.com'")
        .fetch_one(&pool)
        .await
        .unwrap();
    set_user_language(&pool, "test@example.com", "fr").await;
    let (base, dav) = spawn_mock_dav(DavMode::Ok).await;
    seed_write_source(&pool, &host, &base).await;
    sqlx::query("UPDATE event_types SET sms_phone_mode = 'optional' WHERE id = ?")
        .bind(&et_id)
        .execute(&pool)
        .await
        .unwrap();
    let id = insert_v1_booking(
        &pool,
        &et_id,
        "guest@test.com",
        Utc::now() + Duration::days(10),
        30,
        "confirmed",
        &[("guest_phone", Some("+33612345678".to_string()))],
    )
    .await;
    sqlx::query(
        "INSERT INTO booking_attendees (id, booking_id, email, created_at) \
         VALUES ('att-266', ?, 'friend@test.com', '2026-01-01 00:00:00')",
    )
    .bind(&id)
    .execute(&pool)
    .await
    .unwrap();
    let watcher = insert_role_user(&pool, "watcher@test.com", "user").await;
    sqlx::query(
        "INSERT INTO booking_claim_tokens (id, booking_id, user_id, token, expires_at) \
         VALUES ('bct-266', ?, ?, 'claim-tok-266', datetime('now', '+7 days'))",
    )
    .bind(&id)
    .bind(&watcher)
    .execute(&pool)
    .await
    .unwrap();

    let csrf = "test-csrf-266-claim";
    let response = app
        .oneshot(post_form_unauthed(
            &format!("/booking/claim/{id}"),
            csrf,
            &format!("_csrf={csrf}&token=claim-tok-266"),
        ))
        .await
        .unwrap();
    assert!(response.status().is_success(), "{}", response.status());

    let event = dav.only_event();
    assert!(!event.contains("+33612345678"), "{event}");
    let friend = event.find("mailto:friend@test.com").expect("friend listed");
    let claimant = event
        .find("mailto:watcher@test.com")
        .expect("claimant listed");
    assert!(friend < claimant, "{event}");
}

/// A booking cancelled (or declined) after its write-back failed is never
/// pushed again: retrying would put a cancelled meeting on the calendar.
#[tokio::test]
async fn cancelled_and_past_bookings_are_not_retried() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Reject).await;
    push_fresh(&pool, &host, &uid).await;
    sqlx::query("UPDATE bookings SET status = 'cancelled' WHERE id = ?")
        .bind(&id)
        .execute(&pool)
        .await
        .unwrap();
    dav.set_mode(DavMode::Ok);
    let later = Utc::now() + Duration::hours(1);
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], later).await,
        0
    );
    assert_eq!(dav.puts(), 1, "only the original push");

    // Same for a confirmed booking whose start has passed.
    sqlx::query("UPDATE bookings SET status = 'confirmed' WHERE id = ?")
        .bind(&id)
        .execute(&pool)
        .await
        .unwrap();
    let after_start = Utc::now() + Duration::days(11);
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], after_start).await,
        0
    );
    assert_eq!(dav.puts(), 1);
}

/// Retries continue the attempt count and stop once it is used up.
#[tokio::test]
async fn retries_stop_after_the_last_attempt() {
    let (pool, dav, host, id, uid) = writeback_fixture(DavMode::Reject).await;
    push_fresh(&pool, &host, &uid).await;
    for _ in 1..writeback::MAX_ATTEMPTS {
        let later = Utc::now() + Duration::days(1);
        assert_eq!(
            writeback::retry_failed_writebacks(&pool, &[0u8; 32], later).await,
            1
        );
    }
    let (error, attempts, next, _, status) = writeback_state(&pool, &id).await;
    assert!(error.is_some());
    assert_eq!(attempts, writeback::MAX_ATTEMPTS);
    assert_eq!(next, None, "no retry after the last attempt");
    assert_eq!(status, "confirmed");
    assert_eq!(
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], Utc::now() + Duration::days(2)).await,
        0
    );
    assert_eq!(dav.puts() as i64, writeback::MAX_ATTEMPTS);
}

/// Exhausting the retries emails the host exactly once, in the host's own
/// language, and later failed retries do not email again.
#[tokio::test]
async fn persistent_writeback_failure_emails_the_host_once() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _guard = crate::test_support::EnvGuard::new();
    let (pool, _dav, host, id, uid) = writeback_fixture(DavMode::Drop).await;
    sqlx::query("UPDATE users SET language = 'fr', name = 'Hélène Hôte' WHERE id = ?")
        .bind(&host)
        .execute(&pool)
        .await
        .unwrap();
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;

    push_fresh(&pool, &host, &uid).await;
    for _ in 1..writeback::MAX_ATTEMPTS {
        let later = Utc::now() + Duration::days(1);
        writeback::retry_failed_writebacks(&pool, &[0u8; 32], later).await;
    }
    let (_, attempts, next, _, _) = writeback_state(&pool, &id).await;
    assert_eq!(attempts, writeback::MAX_ATTEMPTS);
    assert_eq!(next, None);

    // Inline sends: every message has been delivered by now.
    let body = mail_to(&mails, "host@wb.test").await;
    assert!(body.contains("Une réservation manque"), "in French: {body}");
    assert!(
        body.contains("Work calendar"),
        "names the failing source: {body}"
    );
    let alerted: Option<String> =
        sqlx::query_scalar("SELECT writeback_alerted_at FROM bookings WHERE id = ?")
            .bind(&id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(alerted.is_some());
    assert_eq!(
        mails.lock().unwrap().len(),
        1,
        "one email for the whole failure, not one per retry"
    );
}

/// Before the alert threshold nobody is emailed: a brief outage that a
/// retry fixes stays quiet.
#[tokio::test]
async fn a_writeback_fixed_by_a_retry_sends_no_email() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _guard = crate::test_support::EnvGuard::new();
    let (pool, dav, host, _id, uid) = writeback_fixture(DavMode::Reject).await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;

    push_fresh(&pool, &host, &uid).await;
    writeback::retry_failed_writebacks(&pool, &[0u8; 32], Utc::now() + Duration::hours(1)).await;
    dav.set_mode(DavMode::Ok);
    writeback::retry_failed_writebacks(&pool, &[0u8; 32], Utc::now() + Duration::hours(2)).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(mails.lock().unwrap().is_empty());
}

/// The bookings dashboard flags a booking whose write-back is failing, with
/// the error.
#[tokio::test]
async fn bookings_dashboard_flags_failed_writebacks() {
    let (app, pool, session, et_id) = setup_test_app().await;
    let id = insert_v1_booking(
        &pool,
        &et_id,
        "flagged@wb.test",
        Utc::now() + Duration::days(3),
        30,
        "confirmed",
        &[(
            "writeback_error",
            Some("Work calendar: PUT returned 400 Bad Request".into()),
        )],
    )
    .await;
    insert_v1_booking(
        &pool,
        &et_id,
        "fine@wb.test",
        Utc::now() + Duration::days(4),
        30,
        "confirmed",
        &[],
    )
    .await;

    let response = app
        .oneshot(get_authed("/dashboard/bookings", &session))
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let body = body_string(response).await;
    assert_eq!(body.matches("not in your calendar").count(), 1, "{body}");
    assert!(body.contains("PUT returned 400 Bad Request"), "{body}");
    assert!(!id.is_empty());
}

// --- Calendar source sync failures (#162) ---

/// A host whose only source points at a closed loopback port, so every sync
/// fails fast with a connection error. Returns (pool, host id, source id).
async fn failing_source_fixture() -> (SqlitePool, String, String) {
    let pool = setup_test_db().await;
    let host = insert_role_user(&pool, "owner@sync.test", "user").await;
    sqlx::query("UPDATE users SET name = 'Olga Owner', language = 'de' WHERE id = ?")
        .bind(&host)
        .execute(&pool)
        .await
        .unwrap();
    insert_personal_et(&pool, &host, "sync").await;
    let source_id = seed_write_source(&pool, &host, "http://127.0.0.1:1/dav/").await;
    (pool, host, source_id)
}

async fn sync_once(pool: &SqlitePool, source_id: &str) -> anyhow::Result<()> {
    let (url, password_enc): (String, Option<String>) =
        sqlx::query_as("SELECT url, password_enc FROM caldav_sources WHERE id = ?")
            .bind(source_id)
            .fetch_one(pool)
            .await
            .unwrap();
    crate::commands::sync::sync_one_source(
        pool,
        &[0u8; 32],
        source_id,
        &url,
        "u",
        password_enc.as_deref(),
        "basic",
        None,
        None,
        "caldav",
    )
    .await
}

async fn source_health(
    pool: &SqlitePool,
    source_id: &str,
) -> (Option<String>, i64, Option<String>) {
    sqlx::query_as(
        "SELECT last_sync_error, sync_failure_count, sync_alerted_at FROM caldav_sources WHERE id = ?",
    )
    .bind(source_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn backdate_failing_since(pool: &SqlitePool, source_id: &str) {
    sqlx::query(
        "UPDATE caldav_sources SET sync_failing_since = datetime('now', '-2 hours') WHERE id = ?",
    )
    .bind(source_id)
    .execute(pool)
    .await
    .unwrap();
}

/// Mails to `email` once the background sends settle.
async fn settled_mail_count(mails: &std::sync::Mutex<Vec<CapturedMail>>, email: &str) -> usize {
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    mails
        .lock()
        .unwrap()
        .iter()
        .filter(|m| m.rcpt.iter().any(|r| r.contains(email)))
        .count()
}

/// Failures are recorded; the owner is emailed once the failure has lasted
/// an hour over three attempts, not before and not twice; a recovery clears
/// everything and re-arms the alert.
#[tokio::test]
async fn source_sync_failure_is_recorded_alerted_once_and_cleared() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _guard = crate::test_support::EnvGuard::new();
    let (pool, _host, source_id) = failing_source_fixture().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;

    for _ in 0..3 {
        assert!(sync_once(&pool, &source_id).await.is_err());
    }
    let (error, count, alerted) = source_health(&pool, &source_id).await;
    assert!(error.is_some());
    assert_eq!(count, 3);
    assert_eq!(alerted, None, "three quick failures are not an hour yet");
    assert_eq!(settled_mail_count(&mails, "owner@sync.test").await, 0);

    backdate_failing_since(&pool, &source_id).await;
    assert!(sync_once(&pool, &source_id).await.is_err());
    let body = mail_to(&mails, "owner@sync.test").await;
    assert!(
        body.contains("Eine Kalenderquelle synchronisiert nicht mehr"),
        "in the owner's language: {body}"
    );
    assert!(body.contains("Work calendar"), "{body}");
    assert!(sync_once(&pool, &source_id).await.is_err());
    assert_eq!(
        settled_mail_count(&mails, "owner@sync.test").await,
        1,
        "one email per failure run"
    );

    // Recovery clears the record and re-arms the alert.
    crate::commands::sync_health::record_sync_outcome(&pool, &[0u8; 32], &source_id, &Ok(())).await;
    assert_eq!(source_health(&pool, &source_id).await, (None, 0, None));

    // Failing again for long enough alerts again.
    for _ in 0..3 {
        assert!(sync_once(&pool, &source_id).await.is_err());
    }
    backdate_failing_since(&pool, &source_id).await;
    assert!(sync_once(&pool, &source_id).await.is_err());
    assert_eq!(settled_mail_count(&mails, "owner@sync.test").await, 2);
}

/// On-demand syncs (slot pages) do not retry a source that failed within
/// the last five minutes, so a dead server does not slow every page load.
#[tokio::test]
async fn on_demand_sync_backs_off_after_a_failure() {
    let (pool, host, source_id) = failing_source_fixture().await;
    crate::commands::sync::sync_if_stale(&pool, &[0u8; 32], &host).await;
    assert_eq!(source_health(&pool, &source_id).await.1, 1);
    crate::commands::sync::sync_if_stale(&pool, &[0u8; 32], &host).await;
    assert_eq!(
        source_health(&pool, &source_id).await.1,
        1,
        "not retried within the stale window"
    );
}

/// `calrs sync` used to print "Sync complete." after a failure and exit 0.
#[tokio::test]
async fn cli_sync_fails_when_a_source_fails() {
    let (pool, _host, source_id) = failing_source_fixture().await;
    let err = crate::commands::sync::run(&pool, &[0u8; 32], false)
        .await
        .expect_err("a failed source must fail the command");
    assert!(err.to_string().contains("1 of 1 source(s) failed"), "{err}");
    assert!(source_health(&pool, &source_id).await.0.is_some());
}

/// The calendar sources page shows a failing source's error.
#[tokio::test]
async fn sources_dashboard_shows_the_sync_error() {
    let (app, pool, session, _et_id) = setup_test_app().await;
    let user_id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let source_id = seed_write_source(&pool, &user_id, "http://127.0.0.1:1/dav/").await;
    sqlx::query(
        "UPDATE caldav_sources SET last_sync_error = 'PROPFIND returned 401 Unauthorized', \
         sync_failing_since = '2026-10-11 08:00:00', sync_failure_count = 4 WHERE id = ?",
    )
    .bind(&source_id)
    .execute(&pool)
    .await
    .unwrap();

    let response = app
        .oneshot(get_authed("/dashboard/sources", &session))
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let body = body_string(response).await;
    assert!(
        body.contains("Sync failing since 2026-10-11 08:00:00 UTC"),
        "{body}"
    );
    assert!(
        body.contains("PROPFIND returned 401 Unauthorized"),
        "{body}"
    );
}

// --- Cascade: one email per booking event when Google invites the guest ---

/// A Google write source on the mock server whose calendar is
/// `calendar_email`'s own, as an OAuth-connected Google calendar is.
async fn seed_google_write_source(
    pool: &SqlitePool,
    user_id: &str,
    base: &str,
    calendar_email: &str,
) -> String {
    let account_id: String = sqlx::query_scalar("SELECT id FROM accounts WHERE user_id = ?")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .unwrap();
    let source_id = uuid::Uuid::new_v4().to_string();
    let href = format!(
        "/dav/caldav/v2/{}/events/",
        urlencoding::encode(calendar_email)
    );
    let expires = (Utc::now() + Duration::hours(2)).to_rfc3339();
    sqlx::query(
        "INSERT INTO caldav_sources (id, account_id, name, url, username, enabled, write_calendar_href, \
         auth_type, oauth2_provider, access_token_enc, token_expires_at) \
         VALUES (?, ?, 'Google', ?, ?, 1, ?, 'oauth2', 'google', ?, ?)",
    )
    .bind(&source_id)
    .bind(&account_id)
    .bind(base)
    .bind(calendar_email)
    .bind(&href)
    .bind(crate::crypto::encrypt_password(&[0u8; 32], "token").unwrap())
    .bind(&expires)
    .execute(pool)
    .await
    .unwrap();
    source_id
}

#[test]
fn google_mails_attendees_only_from_the_organizers_own_google_calendar() {
    let own = "https://apidata.googleusercontent.com/caldav/v2/host%40firm.test/events/";
    assert!(google_mails_attendees(
        "oauth2",
        Some("google"),
        own,
        "Host@Firm.test"
    ));
    // A co-host's or a shared calendar: that copy sends nothing.
    assert!(!google_mails_attendees(
        "oauth2",
        Some("google"),
        "https://apidata.googleusercontent.com/caldav/v2/other%40firm.test/events/",
        "host@firm.test"
    ));
    // Any other server, or Google over a password, gets Cascade's emails.
    assert!(!google_mails_attendees(
        "basic",
        None,
        own,
        "host@firm.test"
    ));
    assert!(!google_mails_attendees(
        "oauth2",
        Some("microsoft"),
        own,
        "host@firm.test"
    ));
    assert!(!google_mails_attendees(
        "oauth2",
        Some("google"),
        "/dav/cal/",
        "host@firm.test"
    ));
}

/// Book the test event type as `guest` and wait for the background work.
async fn book_as(app: &Router, guest: &str) {
    let csrf = "csrf-google-invite";
    let form = format!(
        "_csrf={}&date={}&time=10%3A00&name=Google+Guest&email={}&notes=Agenda&tz=UTC",
        csrf,
        far_future_monday(),
        urlencoding::encode(guest)
    );
    let response = app
        .clone()
        .oneshot(post_form_unauthed(
            "/u/testuser/test-meeting/book",
            csrf,
            &form,
        ))
        .await
        .unwrap();
    assert!(response.status() == 200 || response.status().is_redirection());
    settle_background().await;
}

async fn booking_tokens(pool: &SqlitePool, guest: &str) -> (String, String, String) {
    sqlx::query_as("SELECT uid, cancel_token, reschedule_token FROM bookings WHERE guest_email = ?")
        .bind(guest)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The host's own Google calendar emails the guest Google's invitation when
/// the event is written there, so Cascade sends the guest nothing more. The
/// event carries the guest's links and no phone; the host still hears from
/// Cascade.
#[tokio::test]
async fn a_booking_google_invites_the_guest_to_sends_no_second_confirmation() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let (app, pool, _, _) = setup_test_app().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (base, dav) = spawn_mock_dav(DavMode::Ok).await;
    seed_google_write_source(&pool, &host, &base, "test@example.com").await;

    book_as(&app, "invited@test.com").await;

    assert!(
        settled_mails_to(&mails, "invited@test.com")
            .await
            .is_empty(),
        "Google's invitation is the guest's one email"
    );
    assert!(!settled_mails_to(&mails, "test@example.com")
        .await
        .is_empty());
    let (_, cancel, reschedule) = booking_tokens(&pool, "invited@test.com").await;
    let event = dav.only_event().replace("\r\n ", "");
    assert!(
        event.contains(&format!("https://cal.test/booking/cancel/{cancel}")),
        "{event}"
    );
    assert!(
        event.contains(&format!("https://cal.test/booking/reschedule/{reschedule}")),
        "{event}"
    );
    assert!(event.contains("ATTENDEE"), "{event}");
}

/// A Google calendar that is not the organizer's, or a write Google refused,
/// sends nothing to the guest, so Cascade's confirmation still goes out.
#[tokio::test]
async fn the_guest_keeps_cascades_confirmation_when_google_will_not_send_one() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    for (mode, calendar, guest) in [
        (DavMode::Ok, "shared@example.com", "shared-cal@test.com"),
        (DavMode::Reject, "test@example.com", "refused@test.com"),
        (DavMode::Drop, "test@example.com", "unreadable@test.com"),
    ] {
        let (app, pool, _, _) = setup_test_app().await;
        let (port, mails) = spawn_capturing_mta().await;
        use_capturing_mta(&pool, port).await;
        let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
            .fetch_one(&pool)
            .await
            .unwrap();
        let (base, _dav) = spawn_mock_dav(mode).await;
        seed_google_write_source(&pool, &host, &base, calendar).await;

        book_as(&app, guest).await;

        let to_guest = settled_mails_to(&mails, guest).await;
        assert_eq!(to_guest.len(), 1, "{mode:?} on {calendar}: {to_guest:?}");
    }
}

/// The plain CalDAV path is unchanged: Cascade confirms to the guest.
#[tokio::test]
async fn a_password_caldav_calendar_still_gets_cascades_confirmation() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let (app, pool, _, _) = setup_test_app().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (base, dav) = spawn_mock_dav(DavMode::Ok).await;
    seed_write_source(&pool, &host, &base).await;

    book_as(&app, "plain@test.com").await;

    assert_eq!(settled_mails_to(&mails, "plain@test.com").await.len(), 1);
    assert_eq!(dav.stored(), 1);
}

/// A guest reschedule and cancellation through the links are each one email
/// from Google: Cascade tells only the host.
#[tokio::test]
async fn guest_reschedule_and_cancel_leave_the_guest_emails_to_google() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let (app, pool, _, _) = setup_test_app().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (base, dav) = spawn_mock_dav(DavMode::Ok).await;
    seed_google_write_source(&pool, &host, &base, "test@example.com").await;
    book_as(&app, "mover@test.com").await;
    let host_mails = settled_mails_to(&mails, "test@example.com").await.len();
    let puts = dav.puts();

    let (_, _, reschedule) = booking_tokens(&pool, "mover@test.com").await;
    let csrf = "csrf-google-move";
    let new_date = (chrono::NaiveDate::parse_from_str(&far_future_monday(), "%Y-%m-%d").unwrap()
        + Duration::days(1))
    .format("%Y-%m-%d")
    .to_string();
    let response = app
        .clone()
        .oneshot(post_form_unauthed(
            &format!("/booking/reschedule/{reschedule}"),
            csrf,
            &format!("_csrf={csrf}&date={new_date}&time=11%3A00&tz=UTC"),
        ))
        .await
        .unwrap();
    assert!(response.status() == 200 || response.status().is_redirection());
    settle_background().await;
    assert!(dav.puts() > puts, "the move is written to Google");
    assert!(settled_mails_to(&mails, "mover@test.com").await.is_empty());
    let after_move = settled_mails_to(&mails, "test@example.com").await.len();
    assert!(after_move > host_mails, "the host still hears of the move");
    // The rewritten event carries the rotated links.
    let (_, cancel, _) = booking_tokens(&pool, "mover@test.com").await;
    let event = dav.only_event().replace("\r\n ", "");
    assert!(
        event.contains(&format!("https://cal.test/booking/cancel/{cancel}")),
        "{event}"
    );

    let csrf = "csrf-google-cancel";
    let response = app
        .clone()
        .oneshot(post_form_unauthed(
            &format!("/booking/cancel/{cancel}"),
            csrf,
            &format!("_csrf={csrf}"),
        ))
        .await
        .unwrap();
    assert!(response.status().is_success() || response.status().is_redirection());
    settle_background().await;
    assert_eq!(dav.stored(), 0, "the event is deleted from Google");
    assert!(settled_mails_to(&mails, "mover@test.com").await.is_empty());
    assert!(settled_mails_to(&mails, "test@example.com").await.len() > after_move);
}
