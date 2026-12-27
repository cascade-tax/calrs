// Calendar write-back failures: verify, record, retry (#162). A child of
// `web::tests`, so it shares that module's helpers.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DavMode {
    /// Accept writes and keep them.
    Ok,
    /// Answer 201 to a PUT and keep nothing: the Yandex case from #162.
    Drop,
    /// Refuse writes with a 400.
    Reject,
    /// Answer writes with a 404, as a calendar deleted on the server does.
    Gone,
}

/// A tiny CalDAV collection on loopback: PUT, HEAD, PROPFIND and DELETE by
/// path. Keeps each stored event's body so a test can read what the calendar
/// got.
pub(super) struct MockDav {
    mode: std::sync::Mutex<DavMode>,
    stored: std::sync::Mutex<std::collections::HashMap<String, String>>,
    puts: std::sync::atomic::AtomicUsize,
    /// Answer every HEAD with 400, as iCloud does.
    head_bad_request: std::sync::atomic::AtomicBool,
    /// Answer every DELETE with 503 and keep the event.
    delete_fails: std::sync::atomic::AtomicBool,
    /// Google Calendar API side (`/calendar/v3/...`): the Meet link
    /// attached to each event, by iCalUID.
    meet_links: std::sync::Mutex<std::collections::HashMap<String, String>>,
    /// Conferences created so far, numbering the next Meet link.
    conferences: std::sync::atomic::AtomicUsize,
    /// Every non-conference `events.patch`: (iCalUID, body, sendUpdates).
    api_patches: std::sync::Mutex<Vec<(String, serde_json::Value, String)>>,
    /// Every `events.delete`: (iCalUID, sendUpdates).
    api_deletes: std::sync::Mutex<Vec<(String, String)>>,
    /// The attendees an `events.patch` set, by iCalUID; until then the
    /// event has the ATTENDEE lines of its last PUT.
    api_attendees: std::sync::Mutex<std::collections::HashMap<String, Vec<String>>>,
    /// Every CalDAV DELETE of an event that was there: its path.
    dav_deletes: std::sync::Mutex<Vec<String>>,
    /// While set, every write waits here: a slow calendar server.
    held: std::sync::Mutex<Option<Arc<Hold>>>,
}

/// A calendar server that holds its writes until told to go on.
struct Hold {
    reached: tokio::sync::Notify,
    released: tokio::sync::Semaphore,
}

impl MockDav {
    /// Hold every write from now on, until [`MockDav::release`].
    fn hold_writes(&self) -> Arc<Hold> {
        let hold = Arc::new(Hold {
            reached: tokio::sync::Notify::new(),
            released: tokio::sync::Semaphore::new(0),
        });
        *self.held.lock().unwrap() = Some(hold.clone());
        hold
    }
    fn release(&self) {
        if let Some(hold) = self.held.lock().unwrap().take() {
            hold.released.close();
        }
    }
    pub(super) fn set_mode(&self, mode: DavMode) {
        *self.mode.lock().unwrap() = mode;
    }
    pub(super) fn fail_deletes(&self, fail: bool) {
        self.delete_fails
            .store(fail, std::sync::atomic::Ordering::SeqCst);
    }
    fn refuse_head_with_400(&self) {
        self.head_bad_request
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    pub(super) fn puts(&self) -> usize {
        self.puts.load(std::sync::atomic::Ordering::SeqCst)
    }
    pub(super) fn stored(&self) -> usize {
        self.stored.lock().unwrap().len()
    }
    /// The paths of the events the server holds, sorted.
    pub(super) fn paths(&self) -> Vec<String> {
        let mut paths: Vec<String> = self.stored.lock().unwrap().keys().cloned().collect();
        paths.sort();
        paths
    }
    /// Who the event invites, as Google would list them.
    fn attendees(&self, uid: &str) -> Vec<String> {
        if let Some(set) = self.api_attendees.lock().unwrap().get(uid) {
            return set.clone();
        }
        let Some(path) = self.path_of(uid) else {
            return Vec::new();
        };
        let ics = self.stored.lock().unwrap()[&path].replace("\r\n ", "");
        ics.lines()
            .filter(|line| line.starts_with("ATTENDEE"))
            .filter_map(|line| line.rsplit_once("mailto:"))
            .map(|(_, email)| email.to_string())
            .collect()
    }

    /// The stored path of the event with this iCalUID, if the calendar holds it.
    fn path_of(&self, uid: &str) -> Option<String> {
        let suffix = format!("/{uid}.ics");
        self.stored
            .lock()
            .unwrap()
            .keys()
            .find(|path| {
                urlencoding::decode(path)
                    .map(|p| p.ends_with(&suffix))
                    .unwrap_or(false)
            })
            .cloned()
    }

    /// A minimal Google Calendar API over the same store: events are looked
    /// up by iCalUID (which doubles as the event id), a conference patch
    /// attaches a fresh Meet link, other patches are recorded, and a delete
    /// removes the event.
    fn calendar_api(
        &self,
        method: &axum::http::Method,
        rest: &str,
        query: &str,
        body: &str,
    ) -> (axum::http::StatusCode, String) {
        use axum::http::{Method, StatusCode};
        let param = |name: &str| {
            query.split('&').find_map(|pair| {
                let (k, v) = pair.split_once('=')?;
                (k == name).then(|| urlencoding::decode(v).map(|v| v.into_owned()).ok())?
            })
        };
        let mut parts = rest.split('/');
        let _calendar = parts.next();
        let _events = parts.next();
        let event_id = parts
            .next()
            .map(|id| urlencoding::decode(id).map(|v| v.into_owned()).unwrap());
        let Some(uid) = event_id else {
            // events.list?iCalUID=
            let uid = param("iCalUID").unwrap_or_default();
            let items = if self.path_of(&uid).is_some() {
                serde_json::json!([{ "id": uid, "attendees": self
                    .attendees(&uid)
                    .iter()
                    .map(|email| serde_json::json!({ "email": email }))
                    .collect::<Vec<_>>() }])
            } else {
                serde_json::json!([])
            };
            return (
                StatusCode::OK,
                serde_json::json!({ "items": items }).to_string(),
            );
        };
        let Some(path) = self.path_of(&uid) else {
            return (StatusCode::NOT_FOUND, r#"{"error":"notFound"}"#.to_string());
        };
        let event = |link: Option<String>| {
            serde_json::json!({
                "id": uid,
                "hangoutLink": link,
                "conferenceData": { "status": { "statusCode": "success" } },
            })
            .to_string()
        };
        if *method == Method::DELETE {
            self.stored.lock().unwrap().remove(&path);
            self.api_attendees.lock().unwrap().remove(&uid);
            self.api_deletes
                .lock()
                .unwrap()
                .push((uid.clone(), param("sendUpdates").unwrap_or_default()));
            (StatusCode::NO_CONTENT, String::new())
        } else if *method == Method::PATCH {
            let body: serde_json::Value = serde_json::from_str(body).unwrap();
            if body.get("conferenceData").is_some() {
                let n = self
                    .conferences
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    + 1;
                let link = format!("https://meet.google.com/mock-meet-{n:03}");
                self.meet_links
                    .lock()
                    .unwrap()
                    .insert(uid.clone(), link.clone());
                (StatusCode::OK, event(Some(link)))
            } else {
                if let Some(attendees) = body["attendees"].as_array() {
                    self.api_attendees.lock().unwrap().insert(
                        uid.clone(),
                        attendees
                            .iter()
                            .filter_map(|a| a["email"].as_str().map(str::to_string))
                            .collect(),
                    );
                }
                self.api_patches.lock().unwrap().push((
                    uid.clone(),
                    body,
                    param("sendUpdates").unwrap_or_default(),
                ));
                (
                    StatusCode::OK,
                    event(self.meet_links.lock().unwrap().get(&uid).cloned()),
                )
            }
        } else {
            (
                StatusCode::OK,
                event(self.meet_links.lock().unwrap().get(&uid).cloned()),
            )
        }
    }

    /// The body of the one event the collection holds.
    pub(super) fn only_event(&self) -> String {
        let stored = self.stored.lock().unwrap();
        assert_eq!(stored.len(), 1, "expected one stored event");
        stored.values().next().unwrap().clone()
    }
}

/// Start a mock CalDAV server and return its base URL.
pub(super) async fn spawn_mock_dav(mode: DavMode) -> (String, Arc<MockDav>) {
    use axum::http::{Method, StatusCode, Uri};
    let dav = Arc::new(MockDav {
        mode: std::sync::Mutex::new(mode),
        stored: std::sync::Mutex::new(std::collections::HashMap::new()),
        puts: std::sync::atomic::AtomicUsize::new(0),
        head_bad_request: std::sync::atomic::AtomicBool::new(false),
        delete_fails: std::sync::atomic::AtomicBool::new(false),
        meet_links: Default::default(),
        conferences: Default::default(),
        api_patches: Default::default(),
        api_deletes: Default::default(),
        api_attendees: Default::default(),
        dav_deletes: Default::default(),
        held: Default::default(),
    });
    let state = dav.clone();
    let app = Router::new().fallback(move |method: Method, uri: Uri, body: String| {
        let dav = state.clone();
        async move {
            let path = uri.path().to_string();
            let held = dav.held.lock().unwrap().clone();
            if let Some(hold) =
                held.filter(|_| [Method::PUT, Method::PATCH, Method::DELETE].contains(&method))
            {
                hold.reached.notify_one();
                let _ = hold.released.acquire().await;
            }
            if let Some(rest) = path.strip_prefix("/calendar/v3/calendars/") {
                return dav.calendar_api(&method, rest, uri.query().unwrap_or(""), &body);
            }
            if method == Method::PUT {
                dav.puts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mode = *dav.mode.lock().unwrap();
                match mode {
                    DavMode::Reject => (StatusCode::BAD_REQUEST, String::new()),
                    DavMode::Gone => (
                        StatusCode::NOT_FOUND,
                        "<html><body><h1>Not here</h1></body></html>".to_string(),
                    ),
                    DavMode::Drop => (StatusCode::CREATED, String::new()),
                    DavMode::Ok => {
                        let uid = path.rsplit('/').next().unwrap_or("");
                        let uid = urlencoding::decode(uid).unwrap();
                        dav.api_attendees
                            .lock()
                            .unwrap()
                            .remove(uid.trim_end_matches(".ics"));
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
                if dav.delete_fails.load(std::sync::atomic::Ordering::SeqCst) {
                    return (StatusCode::SERVICE_UNAVAILABLE, String::new());
                }
                if dav.stored.lock().unwrap().remove(&path).is_some() {
                    dav.dav_deletes.lock().unwrap().push(path);
                }
                (StatusCode::NO_CONTENT, String::new())
            } else if method == Method::GET {
                // Google's CalDAV shows attendees added through the API too.
                let Some(ics) = dav.stored.lock().unwrap().get(&path).cloned() else {
                    return (StatusCode::NOT_FOUND, String::new());
                };
                let uid = path.rsplit('/').next().unwrap_or("");
                let uid = urlencoding::decode(uid).unwrap();
                let mut lines = String::new();
                if !ics.contains("ATTENDEE") {
                    for email in dav.attendees(uid.trim_end_matches(".ics")) {
                        lines.push_str(&format!("ATTENDEE:mailto:{email}\r\n"));
                    }
                }
                let ics = ics.replace("END:VEVENT", &format!("{lines}END:VEVENT"));
                (StatusCode::OK, ics)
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
pub(super) async fn writeback_state(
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
pub(super) async fn push_fresh(pool: &SqlitePool, host: &str, uid: &str) {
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
        .filter(|m| m.is_to(email))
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
        body.contains("Sync failing since 2026-10-11 8:00 AM UTC"),
        "{body}"
    );
    assert!(
        body.contains("PROPFIND returned 401 Unauthorized"),
        "{body}"
    );
    assert!(body.contains("Choose Edit, check your username"), "{body}");
}

/// #485: a password change only helps with a basic-auth CalDAV 401.
#[tokio::test]
async fn sources_dashboard_only_suggests_a_password_for_editable_caldav_401s() {
    let (app, pool, session, _) = setup_test_app().await;
    let user_id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let source_id = seed_write_source(&pool, &user_id, "http://127.0.0.1:1/dav/").await;
    let unauthorized = "Work: PROPFIND https://example.org/dav/ returned 401 Unauthorized";
    let forbidden = "REPORT https://example.org/dav/401/ returned 403 Forbidden";
    for (provider, auth, managed, error, suggest) in [
        ("caldav", "basic", false, unauthorized, true),
        ("caldav", "basic", false, forbidden, false),
        ("caldav", "oauth2", false, unauthorized, false),
        ("caldav", "basic", true, unauthorized, false),
        ("ews", "basic", false, unauthorized, false),
    ] {
        sqlx::query(
            "UPDATE caldav_sources SET provider_type = ?, auth_type = ?, managed = ?, \
             last_sync_error = ? WHERE id = ?",
        )
        .bind(provider)
        .bind(auth)
        .bind(managed)
        .bind(error)
        .bind(&source_id)
        .execute(&pool)
        .await
        .unwrap();
        let response = app
            .clone()
            .oneshot(get_authed("/dashboard/sources", &session))
            .await
            .unwrap();
        let body = body_string(response).await;
        assert!(body.contains(" returned "), "{body}");
        assert_eq!(
            body.contains("Choose Edit, check your username"),
            suggest,
            "{provider} {auth} managed={managed} {error}"
        );
    }
}

/// How [`claimed_fixture_with`] sets a claim up.
struct ClaimSetup {
    /// The host has a write calendar.
    host_writes: bool,
    /// How the claimant's server answers writes.
    claimant_mode: DavMode,
    /// The claimant writes to the host's own collection (a shared calendar).
    shared_collection: bool,
    /// The booking's status when the claim is posted.
    status: &'static str,
}

impl Default for ClaimSetup {
    fn default() -> Self {
        ClaimSetup {
            host_writes: true,
            claimant_mode: DavMode::Ok,
            shared_collection: false,
            status: "confirmed",
        }
    }
}

/// What [`claimed_fixture_with`] returns.
struct Claimed {
    app: Router,
    pool: SqlitePool,
    host: String,
    id: String,
    uid: String,
    host_dav: Arc<MockDav>,
    claimant_dav: Arc<MockDav>,
    claim_body: String,
}

/// A booking with a phone number claimed by a watcher, each with a write
/// calendar on their own server unless `shared_collection` (#269). The
/// claimant's write calendar has its own href, so a copy recorded in the
/// host's place would show.
async fn claimed_fixture_with(setup: ClaimSetup) -> Claimed {
    let (app, pool, _, et_id) = setup_test_app().await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE email = 'test@example.com'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (host_base, host_dav) = spawn_mock_dav(DavMode::Ok).await;
    if setup.host_writes {
        seed_write_source(&pool, &host, &host_base).await;
    }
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
        setup.status,
        &[("guest_phone", Some("+33612345678".to_string()))],
    )
    .await;
    let watcher = insert_role_user(&pool, "watcher@test.com", "user").await;
    sqlx::query(
        "INSERT INTO accounts (id, name, email, timezone, user_id) \
         VALUES ('acc-watcher-269', 'Watcher', 'watcher@test.com', 'UTC', ?)",
    )
    .bind(&watcher)
    .execute(&pool)
    .await
    .unwrap();
    let (claimant_dav, claimant_base) = if setup.shared_collection {
        (host_dav.clone(), host_base)
    } else {
        let (base, dav) = spawn_mock_dav(setup.claimant_mode).await;
        (dav, base)
    };
    let source = seed_write_source(&pool, &watcher, &claimant_base).await;
    if !setup.shared_collection {
        sqlx::query(
            "UPDATE caldav_sources SET write_calendar_href = '/dav/claimant/' WHERE id = ?",
        )
        .bind(&source)
        .execute(&pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO booking_claim_tokens (id, booking_id, user_id, token, expires_at) \
         VALUES ('bct-269', ?, ?, 'claim-tok-269', datetime('now', '+7 days'))",
    )
    .bind(&id)
    .bind(&watcher)
    .execute(&pool)
    .await
    .unwrap();
    let csrf = "test-csrf-269-claim";
    let response = app
        .clone()
        .oneshot(post_form_unauthed(
            &format!("/booking/claim/{id}"),
            csrf,
            &format!("_csrf={csrf}&token=claim-tok-269"),
        ))
        .await
        .unwrap();
    assert!(response.status().is_success(), "{}", response.status());
    let claim_body = body_string(response).await;
    let uid = format!("uid-{id}");
    Claimed {
        app,
        pool,
        host,
        id,
        uid,
        host_dav,
        claimant_dav,
        claim_body,
    }
}

/// [`claimed_fixture_with`] for a confirmed booking, the host writing to a
/// calendar of their own or not. Returns (pool, host id, booking id, uid,
/// host server, claimant server).
async fn claimed_fixture(
    host_writes: bool,
) -> (
    SqlitePool,
    String,
    String,
    String,
    Arc<MockDav>,
    Arc<MockDav>,
) {
    let c = claimed_fixture_with(ClaimSetup {
        host_writes,
        ..Default::default()
    })
    .await;
    (c.pool, c.host, c.id, c.uid, c.host_dav, c.claimant_dav)
}

/// #269: the claim writes the claimant's copy, without the guest's phone,
/// and leaves the host's href alone so the host's delete still finds it.
#[tokio::test]
async fn a_claim_writes_the_claimants_copy_and_keeps_the_hosts_href() {
    let (pool, _, id, _, host_dav, claimant_dav) = claimed_fixture(true).await;
    // Cascade: no calendar copy carries the guest's phone.
    assert!(!host_dav.only_event().contains("+33612345678"));
    let copy = claimant_dav.only_event();
    assert!(copy.contains("mailto:watcher@test.com"), "{copy}");
    assert!(!copy.contains("+33612345678"), "{copy}");
    let (_, _, _, href, _) = writeback_state(&pool, &id).await;
    assert_eq!(href.as_deref(), Some("/dav/cal/"));
}

/// A host writing to two calendars (a CalDAV source and a Microsoft one,
/// say) gets the booking in both; cancelling it removes both copies, not only
/// the one the stored href names.
#[tokio::test]
async fn cancelling_deletes_the_copy_in_every_host_write_calendar() {
    let (pool, first, host, _, uid) = writeback_fixture(DavMode::Ok).await;
    let (base, second) = spawn_mock_dav(DavMode::Ok).await;
    seed_write_source(&pool, &host, &base).await;
    push_fresh(&pool, &host, &uid).await;
    assert_eq!((first.stored(), second.stored()), (1, 1));
    caldav_delete_booking(&pool, &[0u8; 32], &host, &uid).await;
    assert_eq!((first.stored(), second.stored()), (0, 0));
}

/// A copy recorded at a former destination (#47) does not stop the
/// cancellation from reaching the host's other write calendars: every place
/// the booking was written loses it.
#[tokio::test]
async fn cancelling_with_a_recorded_copy_still_clears_every_write_calendar() {
    let (pool, first, host, _, uid) = writeback_fixture(DavMode::Ok).await;
    let (base, second) = spawn_mock_dav(DavMode::Ok).await;
    seed_write_source(&pool, &host, &base).await;
    let (base, third) = spawn_mock_dav(DavMode::Ok).await;
    let former = seed_write_source(&pool, &host, &base).await;
    push_fresh(&pool, &host, &uid).await;
    assert_eq!((first.stored(), second.stored(), third.stored()), (1, 1, 1));
    // The third calendar is now only a recorded copy, not a write calendar.
    sqlx::query("UPDATE caldav_sources SET write_calendar_href = NULL WHERE id = ?")
        .bind(&former)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO booking_write_copies (booking_uid, user_id, source_id, calendar_href) VALUES (?, ?, ?, '/dav/cal/')")
        .bind(&uid)
        .bind(&host)
        .bind(&former)
        .execute(&pool)
        .await
        .unwrap();
    caldav_delete_booking(&pool, &[0u8; 32], &host, &uid).await;
    assert_eq!((first.stored(), second.stored(), third.stored()), (0, 0, 0));
}

/// A booking cancelled because its event vanished from one calendar loses
/// its other copies too, as on any host cancellation.
#[tokio::test]
async fn an_orphan_cancellation_deletes_the_other_copies() {
    let (pool, first, host, id, uid) = writeback_fixture(DavMode::Ok).await;
    let (base, second) = spawn_mock_dav(DavMode::Ok).await;
    seed_write_source(&pool, &host, &base).await;
    push_fresh(&pool, &host, &uid).await;
    assert_eq!((first.stored(), second.stored()), (1, 1));
    let stored_source: String =
        sqlx::query_scalar("SELECT caldav_source_id FROM bookings WHERE id = ?")
            .bind(&id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(
        crate::commands::sync::cancel_orphan_unverified(&pool, &[0u8; 32], &stored_source, &uid)
            .await
    );
    assert_eq!((first.stored(), second.stored()), (0, 0));
    let (_, _, _, _, status) = writeback_state(&pool, &id).await;
    assert_eq!(status, "cancelled");
}

/// A legacy booking (a wall clock, stored before UTC times) that is over is
/// left alone when its event leaves the synced window, as a UTC one is: the
/// check could not read its time, so every sync treated a meeting of months
/// ago as upcoming and asked the server again. A legacy one still to come is
/// cancelled as before.
#[tokio::test]
async fn an_ended_legacy_booking_is_not_an_orphan() {
    let (pool, _dav, host, id, uid) = writeback_fixture(DavMode::Ok).await;
    push_fresh(&pool, &host, &uid).await;
    let source: String = sqlx::query_scalar("SELECT caldav_source_id FROM bookings WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let legacy = |start: chrono::NaiveDateTime| {
        let pool = pool.clone();
        let id = id.clone();
        async move {
            sqlx::query(
                "UPDATE bookings SET time_version = 0, start_at = ?, end_at = ? WHERE id = ?",
            )
            .bind(start.format("%Y-%m-%dT%H:%M:%S").to_string())
            .bind(
                (start + chrono::Duration::hours(1))
                    .format("%Y-%m-%dT%H:%M:%S")
                    .to_string(),
            )
            .bind(&id)
            .execute(&pool)
            .await
            .unwrap();
        }
    };
    let now = chrono::Utc::now().naive_utc();
    legacy(now - chrono::Duration::days(100)).await;
    assert!(
        !crate::commands::sync::cancel_orphan_unverified(&pool, &[0u8; 32], &source, &uid).await
    );
    let (_, _, _, _, status) = writeback_state(&pool, &id).await;
    assert_eq!(status, "confirmed", "a meeting held months ago");

    legacy(now + chrono::Duration::days(30)).await;
    assert!(
        crate::commands::sync::cancel_orphan_unverified(&pool, &[0u8; 32], &source, &uid).await
    );
    let (_, _, _, _, status) = writeback_state(&pool, &id).await;
    assert_eq!(status, "cancelled", "a legacy meeting still to come");
}

/// A legacy wall clock is read in its event's zone, else its owner's: the
/// assigned member's own zone does not count. A meeting that ended an hour
/// ago in Tokyo (the owner's zone, the event type has none) is not upcoming
/// for a member in UTC, for whom the same wall clock is eight hours ahead.
#[tokio::test]
async fn an_ended_legacy_booking_is_read_in_its_owners_zone() {
    let (pool, _dav, host, id, uid) = writeback_fixture(DavMode::Ok).await;
    push_fresh(&pool, &host, &uid).await;
    let source: String = sqlx::query_scalar("SELECT caldav_source_id FROM bookings WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let owner = insert_role_user(&pool, "owner@wb.test", "user").await;
    sqlx::query("INSERT INTO accounts (id, name, email, timezone, user_id) VALUES ('owner-account', 'O', 'owner@wb.test', 'UTC', ?)")
        .bind(&owner)
        .execute(&pool)
        .await
        .unwrap();
    let owners_et = insert_personal_et(&pool, &owner, "wb-owner").await;
    sqlx::query("UPDATE users SET timezone = CASE id WHEN ? THEN 'Asia/Tokyo' ELSE 'UTC' END WHERE id IN (?, ?)")
        .bind(&owner)
        .bind(&owner)
        .bind(&host)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE event_types SET timezone = NULL WHERE id = ?")
        .bind(&owners_et)
        .execute(&pool)
        .await
        .unwrap();
    // Tokyo is UTC+9 all year: a wall clock of now + 8 h ended an hour ago.
    let end = Utc::now().naive_utc() + Duration::hours(8);
    sqlx::query(
        "UPDATE bookings SET event_type_id = ?, assigned_user_id = ?, time_version = 0, start_at = ?, end_at = ? WHERE id = ?",
    )
    .bind(&owners_et)
    .bind(&host)
    .bind((end - Duration::hours(1)).format("%Y-%m-%dT%H:%M:%S").to_string())
    .bind(end.format("%Y-%m-%dT%H:%M:%S").to_string())
    .bind(&id)
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        !crate::commands::sync::cancel_orphan_unverified(&pool, &[0u8; 32], &source, &uid).await
    );
    let (_, _, _, _, status) = writeback_state(&pool, &id).await;
    assert_eq!(status, "confirmed");
}

/// Cancelling a claimed booking removes the claimant's copy with the host's.
#[tokio::test]
async fn cancelling_a_claimed_booking_deletes_the_claimants_copy() {
    let (pool, host, _, uid, host_dav, claimant_dav) = claimed_fixture(true).await;
    caldav_delete_booking(&pool, &[0u8; 32], &host, &uid).await;
    assert_eq!(host_dav.stored(), 0);
    assert_eq!(claimant_dav.stored(), 0);
}

/// The host may have no write calendar at all: the claimant's copy is still
/// deleted, although the booking records no href of its own.
#[tokio::test]
async fn the_claimants_copy_is_deleted_when_the_host_has_no_write_calendar() {
    let (pool, host, id, uid, _, claimant_dav) = claimed_fixture(false).await;
    assert_eq!(claimant_dav.stored(), 1);
    let (_, _, _, href, _) = writeback_state(&pool, &id).await;
    assert_eq!(href, None);
    caldav_delete_booking(&pool, &[0u8; 32], &host, &uid).await;
    assert_eq!(claimant_dav.stored(), 0);
}

/// A reschedule deletes the booking from the calendars and pushes it at its
/// new time: the claimant's copy moves with the host's.
#[tokio::test]
async fn a_rescheduled_claimed_booking_moves_the_claimants_copy() {
    let (pool, host, id, uid, host_dav, claimant_dav) = claimed_fixture(true).await;
    caldav_delete_booking(&pool, &[0u8; 32], &host, &uid).await;
    assert_eq!(claimant_dav.stored(), 0);
    let start = Utc::now() + Duration::days(12);
    sqlx::query("UPDATE bookings SET start_at = ?, end_at = ? WHERE id = ?")
        .bind(utc_stamp(start))
        .bind(utc_stamp(start + Duration::minutes(30)))
        .bind(&id)
        .execute(&pool)
        .await
        .unwrap();
    push_fresh(&pool, &host, &uid).await;
    let stamp = format!("DTSTART:{}", start.format("%Y%m%dT%H%M%SZ"));
    assert!(host_dav.only_event().contains(&stamp));
    let copy = claimant_dav.only_event();
    assert!(copy.contains(&stamp), "{copy}");
    assert!(!copy.contains("+33612345678"), "{copy}");
}

/// A pending guest reschedule deletes the claimant's copy even when the host
/// has no write calendar, so a decline or expiry leaves nothing behind.
#[tokio::test]
async fn a_pending_reschedule_deletes_the_claimants_copy_without_a_host_calendar() {
    let c = claimed_fixture_with(ClaimSetup {
        host_writes: false,
        ..Default::default()
    })
    .await;
    assert_eq!(c.claimant_dav.stored(), 1);
    sqlx::query(
        "UPDATE event_types SET requires_confirmation = 1 \
         WHERE id = (SELECT event_type_id FROM bookings WHERE id = ?)",
    )
    .bind(&c.id)
    .execute(&c.pool)
    .await
    .unwrap();
    let token: String = sqlx::query_scalar("SELECT reschedule_token FROM bookings WHERE id = ?")
        .bind(&c.id)
        .fetch_one(&c.pool)
        .await
        .unwrap();
    // The fixture is available Mon-Fri in UTC. A fixed offset can land on
    // a weekend, which rejects the reschedule before exercising write-back.
    let mut new_date = Utc::now().date_naive() + Duration::days(12);
    while matches!(
        new_date.weekday(),
        chrono::Weekday::Sat | chrono::Weekday::Sun
    ) {
        new_date += Duration::days(1);
    }
    let new_date = new_date.format("%Y-%m-%d").to_string();
    let csrf = "csrf-269-resched";
    let response = c
        .app
        .oneshot(post_form_unauthed(
            &format!("/booking/reschedule/{token}"),
            csrf,
            &format!("_csrf={csrf}&date={new_date}&time=10%3A00&tz=UTC"),
        ))
        .await
        .unwrap();
    assert!(response.status().is_success(), "{}", response.status());
    let (_, _, _, _, status) = writeback_state(&c.pool, &c.id).await;
    assert_eq!(status, "pending");
    assert_eq!(c.claimant_dav.stored(), 0);
}

/// A claimant whose copy cannot be written leaves the host's write-back
/// bookkeeping alone: the retries and the alert are about the host.
#[tokio::test]
async fn a_failed_claimant_copy_is_not_recorded_as_a_host_failure() {
    let c = claimed_fixture_with(ClaimSetup {
        claimant_mode: DavMode::Reject,
        ..Default::default()
    })
    .await;
    assert_eq!(c.claimant_dav.puts(), 1);
    assert_eq!(c.claimant_dav.stored(), 0);
    let (error, attempts, next, href, _) = writeback_state(&c.pool, &c.id).await;
    assert_eq!(error, None);
    assert_eq!(attempts, 0);
    assert_eq!(next, None);
    assert_eq!(href.as_deref(), Some("/dav/cal/"));
}

/// A claimant writing to the host's own collection gets no second PUT, which
/// would replace the host's event with the copy that leaves the phone out.
#[tokio::test]
async fn a_claimant_sharing_the_hosts_calendar_does_not_overwrite_it() {
    let c = claimed_fixture_with(ClaimSetup {
        shared_collection: true,
        ..Default::default()
    })
    .await;
    assert_eq!(c.host_dav.puts(), 1);
    // Cascade: no calendar copy carries the guest's phone.
    assert!(!c.host_dav.only_event().contains("+33612345678"));
}

/// A claim link outlives the booking it was sent for: a cancelled booking
/// can no longer be claimed, and nothing is written for it.
#[tokio::test]
async fn a_cancelled_booking_cannot_be_claimed() {
    let c = claimed_fixture_with(ClaimSetup {
        status: "cancelled",
        ..Default::default()
    })
    .await;
    assert!(c.claim_body.contains("no longer valid"), "{}", c.claim_body);
    let claimed: Option<String> =
        sqlx::query_scalar("SELECT claimed_by_user_id FROM bookings WHERE id = ?")
            .bind(&c.id)
            .fetch_one(&c.pool)
            .await
            .unwrap();
    assert_eq!(claimed, None);
    assert_eq!(c.claimant_dav.puts(), 0);
    assert_eq!(c.host_dav.puts(), 0);
}

/// A fresh push that lands after the booking was cancelled (a claim racing
/// the cancellation) deletes what it just wrote, host's and claimant's.
#[tokio::test]
async fn a_push_finishing_after_a_cancellation_cleans_up_after_itself() {
    let c = claimed_fixture_with(ClaimSetup::default()).await;
    sqlx::query("UPDATE bookings SET status = 'cancelled' WHERE id = ?")
        .bind(&c.id)
        .execute(&c.pool)
        .await
        .unwrap();
    push_fresh(&c.pool, &c.host, &c.uid).await;
    assert_eq!(c.host_dav.stored(), 0);
    assert_eq!(c.claimant_dav.stored(), 0);
}

/// A claimant with one collection shared with the host and one of their
/// own still gets their copy in the one of their own.
#[tokio::test]
async fn only_the_shared_collection_is_skipped_for_the_claimant() {
    let c = claimed_fixture_with(ClaimSetup {
        shared_collection: true,
        ..Default::default()
    })
    .await;
    let watcher: String =
        sqlx::query_scalar("SELECT id FROM users WHERE email = 'watcher@test.com'")
            .fetch_one(&c.pool)
            .await
            .unwrap();
    let (own_base, own_dav) = spawn_mock_dav(DavMode::Ok).await;
    seed_write_source(&c.pool, &watcher, &own_base).await;
    push_fresh(&c.pool, &c.host, &c.uid).await;
    // Cascade: no calendar copy carries the guest's phone.
    assert!(!c.host_dav.only_event().contains("+33612345678"));
    assert!(!own_dav.only_event().contains("+33612345678"));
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
    // The quiet Google writes go to the Calendar API the same mock answers.
    crate::caldav::CaldavClient::treat_as_google(
        base.trim_end_matches("dav/"),
        &format!("{}calendar/v3", base.trim_end_matches("dav/")),
    );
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

// --- Google Meet: a reschedule sent for approval (2026-12-08 incident) ---

/// The test host's own Google calendar on a mock that also answers the
/// Calendar API, with `test-meeting` minting Google Meet. Returns the app,
/// pool, mock, captured mail, the host id, the source id and the mock base.
#[allow(clippy::type_complexity)]
async fn google_meet_fixture() -> (
    Router,
    SqlitePool,
    Arc<MockDav>,
    Arc<std::sync::Mutex<Vec<CapturedMail>>>,
    String,
    String,
    String,
) {
    let (app, pool, _, _) = setup_test_app().await;
    let (port, mails) = spawn_capturing_mta().await;
    use_capturing_mta(&pool, port).await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (base, dav) = spawn_mock_dav(DavMode::Ok).await;
    let source_id = seed_google_write_source(&pool, &host, &base, "test@example.com").await;
    std::env::set_var(
        "CALRS_TEST_GOOGLE_CALENDAR_API",
        format!("{}calendar/v3", base.trim_end_matches("dav/")),
    );
    sqlx::query("UPDATE event_types SET location_type = 'google_meet' WHERE slug = 'test-meeting'")
        .execute(&pool)
        .await
        .unwrap();
    (app, pool, dav, mails, host, source_id, base)
}

#[allow(clippy::type_complexity)]
async fn meet_booking_state(
    pool: &SqlitePool,
    guest: &str,
) -> (String, Option<String>, Option<String>, Option<String>) {
    sqlx::query_as(
        "SELECT status, meeting_url, caldav_calendar_href, writeback_error \
         FROM bookings WHERE guest_email = ?",
    )
    .bind(guest)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// The test host's dashboard session, which `setup_test_app` made.
async fn session_for_testuser(pool: &SqlitePool) -> String {
    sqlx::query_scalar(
        "SELECT s.id FROM sessions s JOIN users u ON u.id = s.user_id WHERE u.username = 'testuser'",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Run the orphan sweep the calendar sync runs after each pass, with the
/// HEAD check against the mock calendar.
async fn orphan_sweep(pool: &SqlitePool, source_id: &str, base: &str) {
    let client = crate::caldav::CaldavClient::with_bearer(base, "token");
    crate::commands::sync::cancel_orphaned_bookings(pool, &[0u8; 32], Some(&client), source_id)
        .await;
}

/// A guest moves a confirmed Google Meet booking on an event type that
/// requires approval, and the host approves. The quiet delete took the old
/// event and its Meet with it, so the approval has to mint a new event and
/// Meet, invite the guest through Google, and keep the booking confirmed
/// through later syncs. Before the fix the approval reused the dead Meet
/// link, created no event, recorded an href anyway, and the next sync
/// cancelled the booking as "deleted by the host".
///
/// `legacy_row` replays a booking the old code already left pending with
/// the dead link, which the approval must recover just the same.
async fn meet_reschedule_approval_survives_the_orphan_sweep(legacy_row: bool) {
    let (app, pool, dav, mails, _host, source_id, base) = google_meet_fixture().await;
    let guest = "meet-mover@test.com";
    book_as(&app, guest).await;

    let (status, first_meet, href, _) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "confirmed");
    let first_meet = first_meet.expect("the booking got a Meet link");
    assert!(first_meet.starts_with("https://meet.google.com/mock-meet-"));
    assert!(href.is_some(), "the Meet event was recorded as written");
    let (uid, _, reschedule) = booking_tokens(&pool, guest).await;
    assert!(dav.path_of(&uid).is_some());

    // The host now approves changes: the guest's move waits for them.
    sqlx::query("UPDATE event_types SET requires_confirmation = 1 WHERE slug = 'test-meeting'")
        .execute(&pool)
        .await
        .unwrap();
    let csrf = "csrf-meet-move";
    let new_date = (chrono::NaiveDate::parse_from_str(&far_future_monday(), "%Y-%m-%d").unwrap()
        + Duration::days(3))
    .format("%Y-%m-%d")
    .to_string();
    let response = app
        .clone()
        .oneshot(post_form_unauthed(
            &format!("/booking/reschedule/{reschedule}"),
            csrf,
            &format!("_csrf={csrf}&date={new_date}&time=10%3A30&tz=UTC"),
        ))
        .await
        .unwrap();
    assert!(response.status() == 200 || response.status().is_redirection());
    settle_background().await;

    let (status, meet, href, _) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "pending");
    assert_eq!(href, None, "the old event was removed while pending");
    assert!(dav.path_of(&uid).is_none(), "and Google no longer has it");
    assert_eq!(meet, None, "its Meet link went with it");
    if legacy_row {
        sqlx::query("UPDATE bookings SET meeting_url = ? WHERE guest_email = ?")
            .bind(&first_meet)
            .bind(guest)
            .execute(&pool)
            .await
            .unwrap();
    }
    let guest_mails = settled_mails_to(&mails, guest).await.len();
    let invites_before = dav.api_patches.lock().unwrap().len();

    let confirm_token: String =
        sqlx::query_scalar("SELECT confirm_token FROM bookings WHERE guest_email = ?")
            .bind(guest)
            .fetch_one(&pool)
            .await
            .unwrap();
    let response = app
        .clone()
        .oneshot(post_bare(&format!("/booking/approve/{confirm_token}")))
        .await
        .unwrap();
    assert!(response.status().is_success() || response.status().is_redirection());
    settle_background().await;

    let (status, meet, href, writeback_error) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "confirmed");
    let meet = meet.expect("the approval minted a Meet link");
    assert_ne!(meet, first_meet, "a new conference, not the deleted one");
    assert!(href.is_some());
    assert_eq!(writeback_error, None);
    assert!(
        dav.path_of(&uid).is_some(),
        "the host's Google calendar holds the event again"
    );
    {
        let patches = dav.api_patches.lock().unwrap();
        let invite = patches[invites_before..]
            .iter()
            .find(|(patched, body, _)| patched == &uid && body.get("attendees").is_some())
            .expect("Google invited the attendees to the new event");
        assert_eq!(invite.2, "all");
    }
    assert_eq!(
        settled_mails_to(&mails, guest).await.len(),
        guest_mails,
        "Google's invitation is the guest's one email for the approval"
    );

    // Calendar syncs after the approval find the event and leave it alone.
    for _ in 0..2 {
        orphan_sweep(&pool, &source_id, &base).await;
    }
    let (status, _, _, _) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "confirmed", "the sync must not cancel it");
    assert_eq!(
        settled_mails_to(&mails, guest).await.len(),
        guest_mails,
        "and the guest gets no cancellation"
    );
}

#[tokio::test]
async fn an_approved_meet_reschedule_gets_a_new_event_and_stays_confirmed() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    meet_reschedule_approval_survives_the_orphan_sweep(false).await;
}

#[tokio::test]
async fn a_pending_meet_reschedule_left_with_a_dead_link_recovers_on_approval() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    meet_reschedule_approval_survives_the_orphan_sweep(true).await;
}

/// The write-back's Meet branch patches the host's Google event instead of
/// writing it. When Google has no event for the booking, the patch fails and
/// no href may be recorded: one would tell the orphan sweep the host deleted
/// an event that was never there. The failure is recorded for a retry
/// instead, and the booking stays confirmed.
#[tokio::test]
async fn a_meet_patch_with_no_google_event_records_no_href() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let (app, pool, dav, _mails, host, source_id, base) = google_meet_fixture().await;
    let guest = "meet-ghost@test.com";
    book_as(&app, guest).await;
    let (uid, _, _) = booking_tokens(&pool, guest).await;

    // The state the old pending-reschedule path left behind: the event and
    // href gone, the Meet link kept.
    let path = dav.path_of(&uid).unwrap();
    dav.stored.lock().unwrap().remove(&path);
    sqlx::query("UPDATE bookings SET caldav_calendar_href = NULL WHERE guest_email = ?")
        .bind(guest)
        .execute(&pool)
        .await
        .unwrap();

    push_fresh(&pool, &host, &uid).await;

    let (status, meet, href, writeback_error) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "confirmed");
    assert!(meet.is_some());
    assert_eq!(href, None, "no href for an event Google does not have");
    let error = writeback_error.expect("the missing event is a recorded failure");
    assert!(error.contains("Google event not found"), "{error}");

    orphan_sweep(&pool, &source_id, &base).await;
    let (status, _, _, _) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "confirmed");
}

// --- Cascade: answers at once, and a client that leaves loses nothing ---

/// The guest's browser goes away while the calendar is still being written:
/// the event, its Meet, the attendee invitation through Google and the
/// host's email all still happen, under the Firm title (#480).
#[tokio::test]
async fn a_dropped_connection_still_invites_through_google_under_the_firm_title() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let (app, pool, dav, mails, _, _, _) = google_meet_fixture().await;
    let guest = "left-early@test.com";
    let hold = dav.hold_writes();
    let csrf = "csrf-left-early";
    let form = format!(
        "_csrf={csrf}&date={}&time=10%3A00&name=Left+Early&email={}&notes=&tz=UTC&firm=Acme+%26+Co.",
        far_future_monday(),
        urlencoding::encode(guest)
    );
    // select! drops the request once the calendar server has been reached.
    tokio::select! {
        _ = hold.reached.notified() => {}
        response = app.clone().oneshot(post_form_unauthed(
            "/u/testuser/test-meeting/book",
            csrf,
            &form,
        )) => panic!("answered before the calendar was reached: {response:?}"),
        _ = tokio::time::sleep(std::time::Duration::from_secs(10)) => panic!("no calendar write"),
    }
    dav.release();
    settle_background().await;

    let (status, meet, href, error) = meet_booking_state(&pool, guest).await;
    assert_eq!(status, "confirmed");
    assert!(meet.is_some());
    assert!(href.is_some());
    assert_eq!(error, None);
    let (uid, _, _) = booking_tokens(&pool, guest).await;
    let path = dav.path_of(&uid).expect("the event was written");
    let event = dav.stored.lock().unwrap()[&path].replace("\r\n ", "");
    assert!(event.contains("SUMMARY:Cascade <> Acme & Co."), "{event}");
    {
        let patches = dav.api_patches.lock().unwrap();
        let (_, body, updates) = patches
            .iter()
            .find(|(patched, body, _)| patched == &uid && body.get("attendees").is_some())
            .expect("Google invited the guest");
        assert_eq!(updates, "all");
        assert!(body.to_string().contains(guest), "{body}");
    }
    let host_mails = settled_mails_to(&mails, "test@example.com").await;
    assert_eq!(host_mails.len(), 1, "the host still hears of the booking");
    assert!(settled_mails_to(&mails, guest).await.is_empty());
}

/// Approving, moving and cancelling answer while the calendar server is
/// still working; the calendar change follows as tracked background work.
#[tokio::test]
async fn approvals_and_cancellations_answer_before_the_calendar_does() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let within = std::time::Duration::from_secs(5);

    for by_dashboard in [false, true] {
        let (app, pool, dav, _mails, _, _, _) = google_meet_fixture().await;
        let session = session_for_testuser(&pool).await;
        sqlx::query("UPDATE event_types SET requires_confirmation = 1")
            .execute(&pool)
            .await
            .unwrap();
        let guest = "patient@test.com";
        book_as(&app, guest).await;
        let (id, uid, confirm, cancel): (String, String, String, String) = sqlx::query_as(
            "SELECT id, uid, confirm_token, cancel_token FROM bookings WHERE guest_email = ?",
        )
        .bind(guest)
        .fetch_one(&pool)
        .await
        .unwrap();
        let csrf = "csrf-patient";
        let form = format!("_csrf={csrf}");

        dav.hold_writes();
        let approve = if by_dashboard {
            post_form(
                &format!("/dashboard/bookings/{id}/confirm"),
                &session,
                csrf,
                &form,
            )
        } else {
            post_bare(&format!("/booking/approve/{confirm}"))
        };
        let response = tokio::time::timeout(within, app.clone().oneshot(approve))
            .await
            .expect("the approval waited for the calendar")
            .unwrap();
        assert!(response.status().is_success() || response.status().is_redirection());
        assert_eq!(meet_booking_state(&pool, guest).await.0, "confirmed");
        assert!(dav.path_of(&uid).is_none(), "nothing is written yet");
        dav.release();
        settle_background().await;
        assert!(dav.path_of(&uid).is_some(), "the approval wrote the event");

        dav.hold_writes();
        let cancel = if by_dashboard {
            post_form(
                &format!("/dashboard/bookings/{id}/cancel"),
                &session,
                csrf,
                &form,
            )
        } else {
            post_form_unauthed(&format!("/booking/cancel/{cancel}"), csrf, &form)
        };
        let response = tokio::time::timeout(within, app.clone().oneshot(cancel))
            .await
            .expect("the cancellation waited for the calendar")
            .unwrap();
        assert!(response.status().is_success() || response.status().is_redirection());
        assert_eq!(meet_booking_state(&pool, guest).await.0, "cancelled");
        assert!(dav.path_of(&uid).is_some(), "nothing is deleted yet");
        dav.release();
        settle_background().await;
        assert!(dav.path_of(&uid).is_none(), "the cancellation deleted it");
    }
}

/// Google's own cancellation cannot carry the host's reason, so with one the
/// event is deleted quietly and Cascade's email tells the guest why. Without
/// one, Google's cancellation is the guest's one email.
#[tokio::test]
async fn a_host_cancellation_with_a_reason_deletes_quietly_and_says_why() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    for reason in ["", "The office is closed"] {
        let (app, pool, dav, mails, _, _, _) = google_meet_fixture().await;
        let session = session_for_testuser(&pool).await;
        let guest = "told-why@test.com";
        book_as(&app, guest).await;
        let (uid, _, _) = booking_tokens(&pool, guest).await;
        let id: String = sqlx::query_scalar("SELECT id FROM bookings WHERE uid = ?")
            .bind(&uid)
            .fetch_one(&pool)
            .await
            .unwrap();
        let csrf = "csrf-told-why";
        let response = app
            .oneshot(post_form(
                &format!("/dashboard/bookings/{id}/cancel"),
                &session,
                csrf,
                &format!("_csrf={csrf}&reason={}", urlencoding::encode(reason)),
            ))
            .await
            .unwrap();
        assert!(response.status().is_redirection());
        let told = settled_mails_to(&mails, guest).await;
        assert!(dav.path_of(&uid).is_none());
        if reason.is_empty() {
            assert!(told.is_empty(), "{told:?}");
            assert!(dav.api_deletes.lock().unwrap().is_empty());
            assert_eq!(dav.dav_deletes.lock().unwrap().len(), 1);
        } else {
            assert_eq!(told.len(), 1);
            assert!(told[0].contains(reason), "{}", told[0]);
            assert_eq!(
                *dav.api_deletes.lock().unwrap(),
                [(uid.clone(), "none".to_string())]
            );
            assert!(dav.dav_deletes.lock().unwrap().is_empty());
        }
    }
}

/// Drop `request` as soon as what it does to the booking is committed: the
/// browser goes away the moment after the click took effect. `done` is a query
/// that answers whether it has. The request is polled only between two looks,
/// so it never gets further than its own commit.
async fn leave_after_the_commit(
    app: Router,
    pool: &SqlitePool,
    request: axum::http::Request<Body>,
    done: &str,
    id: &str,
) {
    use std::future::Future;
    let mut request = Box::pin(app.oneshot(request));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    loop {
        let answered =
            std::future::poll_fn(|cx| std::task::Poll::Ready(request.as_mut().poll(cx))).await;
        if let std::task::Poll::Ready(response) = answered {
            panic!("answered before the change was seen: {response:?}");
        }
        // A look can have to wait for the request's own transaction, which
        // only goes on once it is polled again.
        let look = sqlx::query_scalar::<_, bool>(done).bind(id).fetch_one(pool);
        if matches!(
            tokio::time::timeout(std::time::Duration::from_millis(50), look).await,
            Ok(Ok(true))
        ) {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "no change: {done}");
        tokio::task::yield_now().await;
    }
}

/// Every action on a booking finishes when the browser that asked for it goes
/// away right after the change is committed (#480). Before, whoever had to
/// hear of it never did. Each path arms its own `BookingCommit`, so each is
/// tried by itself.
#[tokio::test]
async fn every_booking_action_finishes_without_its_browser() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let guest = "left@test.com";
    let csrf = "csrf-left";
    let status = |status: &str| format!("SELECT status = '{status}' FROM bookings WHERE id = ?");
    let new_time = format!(
        "_csrf={csrf}&date={}&time=11%3A00&tz=UTC",
        (chrono::NaiveDate::parse_from_str(&far_future_monday(), "%Y-%m-%d").unwrap()
            + Duration::days(1))
        .format("%Y-%m-%d")
    );
    let plain = format!("_csrf={csrf}");
    let claim = format!("_csrf={csrf}&token=claim-left");

    let mut lost = Vec::new();
    for (name, pending, uri, body, done, told) in [
        (
            "claim",
            false,
            "/booking/claim/{id}",
            &claim,
            "SELECT claimed_by_user_id IS NOT NULL FROM bookings WHERE id = ?".to_string(),
            "watcher@test.com",
        ),
        (
            "approve",
            true,
            "/booking/approve/{confirm}",
            &plain,
            status("confirmed"),
            guest,
        ),
        (
            "decline",
            true,
            "/booking/decline/{confirm}",
            &plain,
            status("declined"),
            guest,
        ),
        (
            "guest cancel",
            false,
            "/booking/cancel/{cancel}",
            &plain,
            status("cancelled"),
            guest,
        ),
        (
            "guest reschedule",
            false,
            "/booking/reschedule/{reschedule}",
            &new_time,
            "SELECT ics_sequence > 0 FROM bookings WHERE id = ?".to_string(),
            guest,
        ),
        (
            "dashboard cancel",
            false,
            "/dashboard/bookings/{id}/cancel",
            &plain,
            status("cancelled"),
            guest,
        ),
        (
            "dashboard confirm",
            true,
            "/dashboard/bookings/{id}/confirm",
            &plain,
            status("confirmed"),
            guest,
        ),
        (
            "dashboard reschedule request",
            false,
            "/dashboard/bookings/{id}/reschedule",
            &plain,
            "SELECT reschedule_by_host = 1 FROM bookings WHERE id = ?".to_string(),
            guest,
        ),
        (
            "dashboard reschedule resend",
            false,
            "/dashboard/bookings/{id}/reschedule/resend",
            &plain,
            "SELECT reschedule_requested_at > 1 FROM bookings WHERE id = ?".to_string(),
            guest,
        ),
    ] {
        let (app, pool, session, _) = setup_test_app().await;
        let (port, mails) = spawn_capturing_mta().await;
        use_capturing_mta(&pool, port).await;
        sqlx::query("UPDATE event_types SET requires_confirmation = ?")
            .bind(pending)
            .execute(&pool)
            .await
            .unwrap();
        book_as(&app, guest).await;
        if name == "dashboard reschedule resend" {
            sqlx::query("UPDATE bookings SET reschedule_by_host = 1, reschedule_requested_at = 1")
                .execute(&pool)
                .await
                .unwrap();
        }
        let (id, confirm, cancel, reschedule): (String, Option<String>, String, String) =
            sqlx::query_as(
                "SELECT id, confirm_token, cancel_token, reschedule_token FROM bookings",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
        let watcher = insert_role_user(&pool, "watcher@test.com", "user").await;
        sqlx::query(
            "INSERT INTO booking_claim_tokens (id, booking_id, user_id, token, expires_at) \
             VALUES ('bct-left', ?, ?, 'claim-left', datetime('now', '+7 days'))",
        )
        .bind(&id)
        .bind(&watcher)
        .execute(&pool)
        .await
        .unwrap();
        let before = settled_mails_to(&mails, told).await.len();

        let uri = uri
            .replace("{id}", &id)
            .replace("{confirm}", confirm.as_deref().unwrap_or_default())
            .replace("{cancel}", &cancel)
            .replace("{reschedule}", &reschedule);
        let request = post_form(&uri, &session, csrf, body);
        leave_after_the_commit(app, &pool, request, &done, &id).await;
        settle_background().await;
        if settled_mails_to(&mails, told).await.len() == before {
            lost.push(name);
        }
    }
    assert!(lost.is_empty(), "nobody was told of: {lost:?}");
}

/// A host cancels while an approval is still writing the calendar. The
/// cancellation is the last word: no confirmation follows it, by email or
/// SMS, from either approval path.
#[tokio::test]
async fn a_booking_cancelled_during_its_approval_is_not_confirmed_to_the_guest() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    for (by_dashboard, cancelled) in [(false, true), (true, true), (false, false), (true, false)] {
        let (app, pool, session, et_id) = setup_test_app().await;
        let (port, mails) = spawn_capturing_mta().await;
        use_capturing_mta(&pool, port).await;
        let (sms_port, texts) = emails::spawn_sms_webhook().await;
        emails::use_sms_webhook(&pool, sms_port).await;
        let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
            .fetch_one(&pool)
            .await
            .unwrap();
        let (base, dav) = spawn_mock_dav(DavMode::Ok).await;
        seed_write_source(&pool, &host, &base).await;
        sqlx::query("UPDATE event_types SET sms_phone_mode = 'optional'")
            .execute(&pool)
            .await
            .unwrap();
        let guest = "changed@test.com";
        let id = insert_v1_booking(
            &pool,
            &et_id,
            guest,
            Utc::now() + Duration::days(10),
            30,
            "pending",
            &[("guest_phone", Some("+33612345678".to_string()))],
        )
        .await;

        let csrf = "csrf-changed";
        let form = format!("_csrf={csrf}");
        let hold = dav.hold_writes();
        let approve = if by_dashboard {
            let uri = format!("/dashboard/bookings/{id}/confirm");
            post_form(&uri, &session, csrf, &form)
        } else {
            post_bare(&format!("/booking/approve/confirm-{id}"))
        };
        let response = app.clone().oneshot(approve).await.unwrap();
        assert!(response.status().is_success() || response.status().is_redirection());
        tokio::time::timeout(std::time::Duration::from_secs(10), hold.reached.notified())
            .await
            .expect("the approval writes the calendar");
        if cancelled {
            let uri = format!("/dashboard/bookings/{id}/cancel");
            let response = app
                .clone()
                .oneshot(post_form(&uri, &session, csrf, &form))
                .await
                .unwrap();
            assert!(response.status().is_redirection());
        }
        dav.release();
        settle_background().await;

        let told: Vec<String> = settled_mails_to(&mails, guest)
            .await
            .iter()
            .map(|mail| mail_header(mail, "Subject").unwrap().to_string())
            .collect();
        let texts = texts.lock().unwrap().clone();
        assert_eq!(told.len(), 1, "{by_dashboard} {cancelled}: {told:?}");
        assert_eq!(texts.len(), 1, "{by_dashboard} {cancelled}: {texts:?}");
        assert_eq!(told[0].starts_with("Cancelled"), cancelled, "{told:?}");
        assert_eq!(texts[0].contains("cancelled"), cancelled, "{texts:?}");
    }
}

/// The host took the guest off the Google event and left a colleague on it.
/// Google then writes to the colleague only, so the guest hears of a change
/// from Cascade.
#[tokio::test]
async fn a_guest_the_host_took_off_the_google_event_is_told_by_cascade() {
    let _env = crate::test_support::ENV_LOCK.lock().await;
    let _vars = crate::test_support::EnvGuard::new();
    std::env::set_var("CALRS_BASE_URL", "https://cal.test");
    let guest = "removed@test.com";
    for (listed, own_mails) in [("Removed@Test.com", 0), ("colleague@test.com", 1)] {
        let (app, pool, dav, mails, _, _, _) = google_meet_fixture().await;
        book_as(&app, guest).await;
        let (uid, _, reschedule) = booking_tokens(&pool, guest).await;
        dav.api_attendees
            .lock()
            .unwrap()
            .insert(uid.clone(), vec![listed.to_string()]);

        let csrf = "csrf-removed";
        let new_date = (chrono::NaiveDate::parse_from_str(&far_future_monday(), "%Y-%m-%d")
            .unwrap()
            + Duration::days(1))
        .format("%Y-%m-%d");
        let response = app
            .clone()
            .oneshot(post_form_unauthed(
                &format!("/booking/reschedule/{reschedule}"),
                csrf,
                &format!("_csrf={csrf}&date={new_date}&time=11%3A00&tz=UTC"),
            ))
            .await
            .unwrap();
        assert!(response.status().is_success() || response.status().is_redirection());
        settle_background().await;
        assert_eq!(
            settled_mails_to(&mails, guest).await.len(),
            own_mails,
            "the move, with {listed} on the event"
        );
        let updates = dav.api_patches.lock().unwrap().last().unwrap().2.clone();
        assert_eq!(updates, if own_mails == 0 { "all" } else { "none" });

        let (_, cancel, _) = booking_tokens(&pool, guest).await;
        let response = app
            .oneshot(post_form_unauthed(
                &format!("/booking/cancel/{cancel}"),
                csrf,
                &format!("_csrf={csrf}"),
            ))
            .await
            .unwrap();
        assert!(response.status().is_success() || response.status().is_redirection());
        assert_eq!(
            settled_mails_to(&mails, guest).await.len(),
            2 * own_mails,
            "the cancellation, with {listed} on the event"
        );
        assert!(dav.path_of(&uid).is_none());
    }
}

/// Opening the approve page already refreshes the host's calendars, which the
/// approval checks again.
#[tokio::test]
async fn opening_the_approve_page_starts_the_calendar_refresh() {
    let (app, pool, _, et_id) = setup_test_app().await;
    let host: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'testuser'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/dav/", listener.local_addr().unwrap());
    seed_write_source(&pool, &host, &base).await;
    let start = Utc::now() + Duration::days(10);
    let id = insert_v1_booking(&pool, &et_id, "g@test.com", start, 30, "pending", &[]).await;

    let page = app
        .oneshot(get(&format!("/booking/approve/confirm-{id}")))
        .await
        .unwrap();
    assert_eq!(page.status(), 200);
    tokio::time::timeout(std::time::Duration::from_secs(10), listener.accept())
        .await
        .expect("the host's calendar server is asked")
        .unwrap();
}
