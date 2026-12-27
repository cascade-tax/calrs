//! Cascade: the 2.0 integrations stay switched off (`crate::exposure`), also
//! after a merge that adds routes to them. Upstream's own tests of the
//! integrations use the setup helpers here, which switch them on.

use super::*;
use crate::exposure::{is_integration_path, set_offered};
use std::collections::BTreeSet;

pub(super) async fn setup_test_db() -> SqlitePool {
    set_offered(true);
    super::setup_test_db().await
}

pub(super) async fn setup_test_db_with(connections: u32) -> SqlitePool {
    set_offered(true);
    super::setup_test_db_with(connections).await
}

pub(super) async fn setup_test_app() -> (Router, SqlitePool, String, String) {
    set_offered(true);
    super::setup_test_app().await
}

/// Every address of an integration. A route a merge adds fails the test below
/// until it is listed here.
const SWITCHED_OFF: [&str; 36] = [
    "/.well-known/oauth-authorization-server",
    "/.well-known/oauth-protected-resource/api/v1",
    "/.well-known/oauth-protected-resource/mcp",
    "/api/docs",
    "/api/v1/bookings",
    "/api/v1/bookings/{id}",
    "/api/v1/bookings/{id}/cancel",
    "/api/v1/bookings/{id}/request-reschedule",
    "/api/v1/event-types",
    "/api/v1/event-types/{id}",
    "/api/v1/event-types/{id}/slots",
    "/api/v1/openapi.json",
    "/dashboard/admin/api-tokens",
    "/dashboard/admin/ews",
    "/dashboard/admin/ews/remove",
    "/dashboard/admin/ews/remove-user",
    "/dashboard/admin/ews/trust",
    "/dashboard/admin/users/{id}/revoke-apps",
    "/dashboard/admin/webhooks/policy",
    "/dashboard/settings/api-tokens",
    "/dashboard/settings/api-tokens/{id}/revoke",
    "/dashboard/settings/apps",
    "/dashboard/settings/apps/{grant_id}/revoke",
    "/dashboard/webhooks",
    "/dashboard/webhooks/{id}/adopt",
    "/dashboard/webhooks/{id}/delete",
    "/dashboard/webhooks/{id}/test",
    "/dashboard/webhooks/{id}/toggle",
    "/dashboard/webhooks/{id}/update",
    "/mcp",
    "/oauth/authorize",
    "/oauth/consent",
    "/oauth/register",
    "/oauth/revoke",
    "/oauth/token",
    "/static/swagger-ui/{file}",
];

/// The modules that hold nothing but an integration's handlers.
const INTEGRATION_FILES: [&str; 9] = [
    "src/oauth.rs",
    "src/web/api.rs",
    "src/web/api_doc.rs",
    "src/web/api_tokens.rs",
    "src/web/connected_apps.rs",
    "src/web/ews_admin.rs",
    "src/web/mcp.rs",
    "src/web/webhook_pages.rs",
    "src/web/webhooks.rs",
];

/// What the source declares: `.route` and `.nest` addresses with the names
/// their handlers mention, and the functions of the file.
#[derive(Default)]
struct Declared {
    routes: Vec<(String, BTreeSet<String>)>,
    nests: Vec<String>,
    functions: BTreeSet<String>,
}

#[derive(Default)]
struct Names(BTreeSet<String>);

impl<'ast> syn::visit::Visit<'ast> for Names {
    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        self.0.insert(segment.ident.to_string());
        syn::visit::visit_path_segment(self, segment);
    }
}

impl<'ast> syn::visit::Visit<'ast> for Declared {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.functions.insert(function.sig.ident.to_string());
        syn::visit::visit_item_fn(self, function);
    }

    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        if module.ident != "tests" {
            syn::visit::visit_item_mod(self, module);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if matches!(
            call.method.to_string().as_str(),
            "route" | "nest" | "nest_service" | "route_service"
        ) {
            let Some(syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(path),
                ..
            })) = call.args.first()
            else {
                panic!("a router address that is not a literal: write it out, so this guard can read it");
            };
            if call.method.to_string().starts_with("nest") {
                self.nests.push(path.value());
            } else {
                let mut names = Names::default();
                syn::visit::Visit::visit_expr(&mut names, &call.args[1]);
                for method in ["get", "post", "put", "patch", "delete", "any"] {
                    names.0.remove(method);
                }
                self.routes.push((path.value(), names.0));
            }
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().unwrap() != "tests" {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.file_name().unwrap() != "tests.rs"
        {
            out.push(path);
        }
    }
}

#[test]
fn every_integration_route_is_known_and_switched_off() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    let mut declared = Vec::new();
    for path in files {
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        let source = syn::parse_file(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut found = Declared::default();
        syn::visit::Visit::visit_file(&mut found, &source);
        declared.push((name, found));
    }
    let handlers: BTreeSet<&String> = INTEGRATION_FILES
        .iter()
        .flat_map(|file| {
            let (_, found) = declared
                .iter()
                .find(|(name, _)| name == file)
                .unwrap_or_else(|| panic!("{file} is gone: update INTEGRATION_FILES"));
            &found.functions
        })
        .collect();

    let mut switched_off = BTreeSet::new();
    let mut reachable = Vec::new();
    let mut total = 0;
    for (file, found) in &declared {
        let integration = INTEGRATION_FILES.contains(&file.as_str());
        assert!(
            found.nests.is_empty() || (file == "src/web/api.rs" && found.nests == ["/api/v1"]),
            "{file} nests a router: teach this guard its addresses"
        );
        for (route, names) in &found.routes {
            total += 1;
            let path = format!("{}{route}", found.nests.concat());
            if is_integration_path(&path) {
                switched_off.insert(path);
            } else if integration || names.iter().any(|name| handlers.contains(name)) {
                reachable.push(format!("{path} ({file})"));
            }
        }
    }
    assert!(total > 150, "found only {total} routes");
    assert!(
        reachable.is_empty(),
        "integration routes that answer: {reachable:?}"
    );
    assert_eq!(
        switched_off,
        SWITCHED_OFF.map(String::from).into(),
        "a merge changed the integrations' routes: check that each belongs there, then list it"
    );
}

/// Everything the admin pages and the database can turn on, turned on.
async fn turn_everything_on(pool: &SqlitePool) {
    let secret = crate::crypto::encrypt_value(&[0u8; 32], "svc-pass").unwrap();
    sqlx::query(
        "UPDATE auth_config SET api_tokens_allow_all_users = 1, webhooks_allow_all_users = 1,
             ews_global_enabled = 1, ews_global_url = 'https://mail.example.com/EWS/Exchange.asmx',
             ews_service_username = 'svc', ews_service_password_enc = ?, ews_lock_user_sources = 1,
             ews_auto_provision = 1 WHERE id = 'singleton'",
    )
    .bind(&secret)
    .execute(pool)
    .await
    .unwrap();
    sqlx::raw_sql(
        "UPDATE users SET email_trusted = 1;
         INSERT INTO webhooks (id, user_id, url, secret_enc)
             SELECT 'wh', id, 'https://93.184.215.14/h', 'x' FROM users WHERE username = 'testuser';",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn no_integration_answers_whatever_the_database_says() {
    set_offered(false);
    let (_, pool, session, _) = super::setup_test_app().await;
    turn_everything_on(&pool).await;
    let data_dir = TestDataDir::new();
    let app = create_router(pool.clone(), data_dir.to_path_buf(), [0u8; 32])
        .await
        .layer(local_proxy_peer());

    let mut paths: Vec<String> = SWITCHED_OFF
        .iter()
        .map(|path| path.replace("{id}", "wh").replace("{grant_id}", "g1"))
        .collect();
    paths.extend(
        [
            "/api/v2/later",
            "/oauth/later",
            "/mcp/later",
            "/static/swagger-ui/swagger-ui.css",
        ]
        .map(String::from),
    );
    for path in &paths {
        for method in ["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"] {
            let request = axum::http::Request::builder()
                .method(method)
                .uri(path)
                .header("cookie", format!("__Host-calrs_session={session}"))
                .header("authorization", "Bearer calrs_pat_x")
                .body(Body::empty())
                .unwrap();
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), 404, "{method} {path}");
            assert!(response.headers().contains_key("content-security-policy"));
            let body = body_string(response).await;
            assert!(
                body.contains("This page does not exist") && body.contains("</html>"),
                "{method} {path}: not the styled page"
            );
        }
    }

    // What Cascade does use keeps answering.
    let teams = app
        .clone()
        .oneshot(post_form(
            "/dashboard/admin/meeting-webhook",
            &session,
            "csrf-exposure",
            "_csrf=csrf-exposure",
        ))
        .await
        .unwrap();
    assert_ne!(teams.status(), 404);
    for legacy in ["/api", "/api/book", "/oauth", "/oauth/book", "/apiary"] {
        assert!(!is_integration_path(legacy), "{legacy}");
    }
}

#[tokio::test]
async fn no_integration_works_in_the_background() {
    set_offered(false);
    let (app, pool, _, _) = super::setup_test_app().await;
    turn_everything_on(&pool).await;

    let csrf = "csrf-exposure";
    let response = app
        .oneshot(post_form_unauthed(
            "/u/testuser/test-meeting/book",
            csrf,
            &book_body(csrf),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let counts: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM bookings), (SELECT COUNT(*) FROM webhook_deliveries)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(counts, (1, 0), "a booking and no webhook");

    // The delivery task ends at once instead of waiting for work.
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        run_webhook_loop(pool.clone(), [0u8; 32].into()),
    )
    .await
    .expect("no webhook delivery runs");
    assert!(
        crate::ews::global::load_ews_global_config(&pool, &[0u8; 32])
            .await
            .is_none()
    );
}

/// No page links or posts to an address that is switched off.
#[tokio::test]
async fn no_page_leads_to_an_integration() {
    set_offered(false);
    let (app, pool, session, _) = super::setup_test_app().await;
    turn_everything_on(&pool).await;
    for page in [
        "/dashboard",
        "/dashboard/event-types",
        "/dashboard/event-types/test-meeting/edit",
        "/dashboard/settings",
        "/dashboard/sources",
        "/dashboard/admin",
    ] {
        let response = app
            .clone()
            .oneshot(get_authed(page, &session))
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{page}");
        let body = body_string(response).await;
        let links: Vec<&str> = body
            .split("href=\"")
            .chain(body.split("action=\""))
            .filter_map(|rest| rest.split(['"', '?', '#']).next())
            .filter(|path| is_integration_path(path))
            .collect();
        assert!(links.is_empty(), "{page}: {links:?}");
    }
}
