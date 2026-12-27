//! Cascade: the 2.0 integrations this deployment does not offer.
//!
//! Upstream 2.0 added a REST API with personal tokens, an MCP server, an OAuth
//! authorization server for connected apps, outgoing booking webhooks and
//! organization-wide Exchange access. Cascade has not taken any of them into
//! use. [`offered`] is the one switch: while it is off their addresses answer
//! 404 (`web::create_router`), no webhook is queued or delivered, the Exchange
//! configuration reads as absent and the pages do not link to them, whatever
//! the database says. Meeting-link webhooks (`/dashboard/admin/meeting-webhook`)
//! and a host's own Exchange calendar are not part of this.

/// Whether the integrations are offered.
#[cfg(not(test))]
pub const fn offered() -> bool {
    false
}

#[cfg(test)]
thread_local! {
    static OFFERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub fn offered() -> bool {
    OFFERED.get()
}

/// Upstream's own tests of the integrations turn them on for their thread.
#[cfg(test)]
pub fn set_offered(offered: bool) {
    OFFERED.set(offered);
}

/// Addresses that exist only for the integrations, each with everything below
/// it, so a new upstream route there is covered from the start. `/api`,
/// `/oauth` and their `/book` can be the old single-user pages of an event
/// type, so the two end in a slash and leave `book` out.
const PREFIXES: &[&str] = &[
    "/api/",
    "/static/swagger-ui",
    "/dashboard/settings/api-tokens",
    "/dashboard/admin/api-tokens",
    "/mcp",
    "/oauth/",
    "/.well-known/oauth-authorization-server",
    "/.well-known/oauth-protected-resource",
    "/dashboard/settings/apps",
    "/dashboard/webhooks",
    "/dashboard/admin/webhooks",
    "/dashboard/admin/ews",
];

/// Whether `path` belongs to one of the integrations.
pub fn is_integration_path(path: &str) -> bool {
    PREFIXES.iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| match prefix.ends_with('/') {
                true => rest != "book",
                false => rest.is_empty() || rest.starts_with('/'),
            })
    }) || (path.starts_with("/dashboard/admin/users/") && path.ends_with("/revoke-apps"))
}
