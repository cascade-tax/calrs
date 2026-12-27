# Upgrading to v2

**From 2.0.0, 2.0.1 or 2.0.2 to 2.0.3**, keep your data directory and key. Replace the container image or install the new binary and matching templates together. This update adds no database migrations or configuration requirements.

**From 1.x or a 2.0 prerelease**, review the changes below before upgrading.

## Choose an image

Cascade's images are built from this repository and tagged with the upstream version they follow and a Cascade build number, such as `2.0.3-cascade.1`. Pin an installation to an exact tag, or better to its digest; [CASCADE.md](https://github.com/cascade-tax/calrs/blob/cascade-main/CASCADE.md#cascade-image-builds) has the build command. Upstream's own images lack Cascade's changes: do not use one with a Cascade data directory.

## Coming from a Cascade 1.20.6 build

- The database is recognised at startup and moved onto upstream's migration names, with nothing to run by hand.
- Microsoft 365 sources are switched off until their host connects again, because their old sign-in cannot be reused. Busy times already read keep blocking. See [Sources connected before 2.0](./microsoft-calendar.md#sources-connected-before-20).
- When two event types of the same team shared an address, one of them gets a new, free one. Check links to team meetings.

## Back up and test the upgrade

1. Record the current version, container tag, environment settings and any service overrides.
2. Stop calrs for a consistent filesystem backup, then copy the **whole data directory**, including `calrs.db`, `secret.key` and uploaded assets. Preserve any SQLite WAL files if present. If `CALRS_SECRET_KEY` supplies the key, back up that secret separately. Protect the backup like the running instance.
3. Try the selected build against a copy of the backup in an isolated test environment. Stored calendar credentials and queued work remain active: restrict outbound access or use test integrations so a test copy cannot update real calendars or send real notifications.
4. Deploy the new image, or install the matching binary **and templates**, retaining the existing data directory and key. Startup applies pending database migrations automatically; no manual SQL conversion is needed.
5. Verify sign-in, calendar synchronization, available slots, a test booking, approval, cancellation and calendar write-back. Check notification delivery, public links and embeds.

Database migrations and UTC booking storage are not a supported downgrade path. To roll back, stop the new version and restore the pre-upgrade data, key, binary/templates or image together. Bookings and configuration changes made after that backup will not be in the restored database.

## Changes to review

### Calendar access and recurrence

Private CalDAV/EWS hosts, resource feeds and server-discovered calendar hosts are checked on outgoing connections. Add intended internal hosts to the [private-host allowlist](./security.md#allowing-private-caldav-hosts-self-hosting), including private IP literals. With an outbound proxy, destination filtering is the proxy's responsibility; see [outbound proxies](./security.md#behind-an-outbound-proxy).

Malformed CalDAV/EWS replies now count as sync failures instead of empty calendars. Calendar sources show errors and retain previously cached data. Unsupported recurrence rules conservatively block time, so an upgrade may reveal previously missing conflicts. Use **Troubleshoot** to inspect these blocks.

Microsoft calendars require a successful first sync before their hosts are offered as free. Read [Microsoft Calendar](./microsoft-calendar.md) for its sync window and shared-calendar behavior.

### Proxy trust

Set [trusted proxies](./security.md#trusted-proxies) for your actual deployment. Only trusted peers can supply `X-Forwarded-For` for rate limiting. For a directly exposed LAN service, use `CALRS_TRUSTED_PROXIES=none`; behind a reverse proxy, list its addresses or ranges. The default trusts private and local networks, which is broader than many installations need.

### Authentication

OIDC identities already linked to an account cannot claim a different account just because an email address was recycled. Local accounts with MFA are not automatically linked to SSO; review [authentication](./authentication.md).

### Guest footers

Per-event-type guest footers are administrator-controlled. They start restricted to admins unless the policy is enabled.

### SMS limits

The daily SMS limit counts **billed segments**, including paid test messages, rather than logical messages. A long or non-GSM message can consume several segments. Existing numeric limits stay in place, so review them against actual usage. Unknown gateway outcomes keep their reservation to avoid undercounting possible charges. See [SMS notifications](./sms.md).

### Booking and interface changes

The dashboard and public pages have new layouts, searchable paginated lists, and meeting sections. Existing booking URLs remain usable. Availability override management URLs now use event type IDs; use the current dashboard links if you bookmarked an old slug-based management URL.

New bookings store UTC instants; old bookings retain their legacy interpretation until rescheduled. See [timezone handling](./booking-flow.md#timezones-and-existing-installations). A pending request can hold a slot and expire, and approval re-checks availability; review those settings on event types that require confirmation.

For the complete feature set and setup links, see [Features in v2](./features.md).
