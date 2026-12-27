# Cascade-maintained fork

This public fork is the source for Cascade's Cal.rs deployment. Its default
branch is based on the production release pinned by
`cascade-tax/cascade-calendar`, not on unreleased upstream `main`. It is
upstream `v2.0.3` plus the customizations below; `Cargo.toml` keeps
upstream's version and the image tag carries Cascade's (`2.0.3-cascade.1`).

## Customizations

- Human-facing times always render in 12-hour format: pages, emails and text
  messages, including the stored stamps on Sources, Admin and Invites. No
  12/24-hour choice is offered. Stored values, form submissions, calendar
  payloads, and timezone math remain 24-hour.
- Month and week views, plus weekly booking-limit windows, start on Sunday.
  Upstream 2.0's week-start preference (site, user, event type) always
  resolves to Sunday and its controls are not rendered.
- Upstream 2.0's layout is used as shipped, recolored by one file,
  `templates/_cascade_theme.html`, to Cascade's exact light and dark
  design-system colors; `src/web/tests/theme.rs` pins every color variable.
- Browser titles, dashboard branding, generated embed snippets, calendar test
  events, and notification emails use Cascade naming. The bundled favicon and
  sidebar mark are exact copies of the Cascade marketing-site assets. Internal
  compatibility identifiers retain their upstream names. Upstream's
  `i18n/<lang>/main.ftl` files stay as shipped: `src/i18n.rs` writes
  Cascade's name over upstream's when the strings load, and Cascade's own
  strings live in `i18n/<lang>/cascade.ftl`.
- Every page outside the dashboard carries the Cascade mark above its card:
  sign-in, register, two-factor, the booking action pages (approve, decline,
  claim, cancel, reschedule and their results), error pages and the
  calendar-choice step. The old fork had it on sign-in and register only.
  The mark shows light on a dark page; a dark logo uploaded in Admin,
  Branding replaces it. Embeds carry no mark.
  `pages_outside_the_dashboard_carry_the_mark` holds this. Meeting dials and
  faces on public pages use the palette instead of generated colors.
- A booking a week or more away names its month ("Tue Jan 12", upstream
  "Tue 12"), and a time range never breaks before AM or PM
  (`a_far_off_booking_names_its_month`). Dashboard pages fit a 390px phone.
- `Cargo.lock` is upstream 2.0.3's except for security updates taken inside
  the version ranges `Cargo.toml` already allows: lettre 0.11.27 (with
  email-encoding, email_address and base64), rustls 0.23.49, rustls-webpki
  0.103.17, webpki-roots 1.0.12, serde_json 1.0.157 and rpassword 7.5.5.
  `Cargo.toml` is unchanged. Expect a conflict in `Cargo.lock` at the next
  upstream merge: take upstream's file, then run `cargo update -p <crate>`
  again for any of these that upstream still locks below the versions here.
- Microsoft 365 runs on upstream 2.0's Graph provider, read-only: it requests
  delegated `Calendars.Read`, has no write-calendar step after connecting, and
  cannot be selected as a booking write-back target. Only CalDAV and Exchange
  (EWS) sources are written to (`factory::supports_write_back`); the
  write-back path refuses read-only providers (Microsoft 365, published
  calendar feeds) outright. The provider's `event_exists` is a read-only
  lookup. Sync sweeps of read-only sources (vanished events, delta
  tombstones) only update the local event cache: they never look up, verify
  against the provider, or cancel a booking. A tentative Outlook event blocks
  time (upstream frees it). Between the daily full snapshots a Graph delta
  keeps the cache current, falling back to a full snapshot for anything
  recurring, incomplete or unknown.
- Published calendar feeds (ICS links) are a read-only source kind of
  Cascade's own: guarded fetch on the shared resource-feed path, future
  availability only, the link stored encrypted and kept out of errors and
  logs.
- Migrations carry upstream's file names. Cascade adds
  `20261106163551_booking_firm` and `20261227150000_read_only_sources`; a new
  Cascade migration takes a UTC timestamp name, as upstream's do. Databases of
  1.20.6-cascade.8 and older numbered Cascade's `064_microsoft_graph` (first
  recorded as `062_microsoft_graph`) and `074_booking_firm` between
  upstream's, which shifted upstream's 064–072 by one. `src/db/cascade.rs`
  gives those rows upstream's names at startup, in one transaction, so none of
  them runs again; upstream's newer migrations then run one by one. If one of
  those fails, the ones before it stay: the next start of 2.0 goes on from
  there, but 1.20.6 cannot open the database any more, and the way back to it is
  the backup. The tests build such a database from the old files in
  `src/db/fixtures`. A Microsoft
  365 source from before 2.0 is switched off and asks its host to connect
  again. The same file gives duplicate team event-type addresses a free name
  before upstream's unique index (074) is built.
- The REST API with its documentation page and personal tokens, the MCP
  server, the OAuth authorization server with connected apps, booking webhooks
  and organization-wide Exchange access are switched off in `src/exposure.rs`:
  their addresses answer the styled 404, their background work does not run
  and no setting or database value turns them on. A test in
  `src/web/tests/exposure.rs` lists every such route and fails when a merge
  adds or moves one.
- Windows timezone names in calendar data resolve through upstream's CLDR
  table (`src/windows_zones.rs`), except that India Standard Time keeps the
  canonical `Asia/Kolkata` rather than CLDR's alias `Asia/Calcutta`. Quoted
  TZID parameters are unquoted before the lookup. The vendored chrono-tz
  (IANA 2026f) and its Dockerfile copy are kept exactly as upstream ships them.
- A token endpoint reply that fails to parse during OIDC sign-in logs its
  status, media type and value-free body shape only. Upstream 1.20.3's echo of
  short non-200 body text is not ported: a refusal can quote credentials.
- Calendar invitation titles are the event name only (for example `Demo`);
  guest and host names are not appended.
- The booking form has an optional Firm field (`bookings.firm`). When the
  guest fills it, the calendar invitation, its updates and its cancellation
  are titled `Cascade <> {firm}` instead of the event name, and host emails
  show the firm.
- Host emails about a booking (new booking, approval request and reminder,
  approval confirmation, reminder) list the attendees the guest added.
- The overview's event-type count includes team event types, matching the
  Event types page.
- Failures that upstream answers with a bare HTTP 200 text body render the
  styled Cascade error card with a truthful status (404, 409, 429, ...), in
  the page's language on guest-facing pages. This includes every failure of
  the Google Calendar connect callback, whose echoed provider text the card's
  template escapes (upstream #299 escapes the bare-text version).
- Collective co-hosts are listed as attendees on the guest's invitation,
  confirmation and reschedule alike, without receiving the guest-style
  attendee email.
- Duplicating an event type uses upstream 2.0's implementation
  (`duplicate_event_type_rows` in `src/web/event_types.rs`) with Cascade's
  rules: one action in the row menu, the copy starts disabled with a `-copy`
  slug, and a guard test fails when a migration adds an `event_type_id` table
  without deciding whether it is copied.
- A request that commits a booking change finishes it when the browser
  disconnects midway (upstream #480, `BookingCommit`). Cascade's own paths
  are covered the same way: claim, approve, decline, guest cancel, guest
  reschedule, dashboard cancel, dashboard confirm, and the dashboard's
  reschedule request and its resend.
- The reason given for a cancellation or a decline is cut at 5,000 characters
  (`given_reason`), so ending a booking never fails over it and a run of line
  breaks cannot hold up the mail builder (RUSTSEC-2026-0666).
- Pending and expiry emails leave out what the guest typed (upstream #473);
  Cascade's Firm and guest-added attendees are left out with it.
- Approving a pending booking (email link or dashboard) answers as soon as
  the booking is confirmed. The meeting link, calendar write-back, watcher
  offers, SMS and emails run afterwards as tracked background work that a
  graceful shutdown waits for, so a slow meeting webhook neither stalls the
  page nor is cut off when the host clicks again. Cancellations delete the
  calendar copies the same way. Opening the approve page starts the hosts'
  calendar refresh that the approval re-check needs. A booking cancelled or
  moved while its approval is still writing the calendar gets no confirmation
  or SMS after it, as upstream does for a new booking. A decline link for a
  booking that is no longer pending says it was already approved, declined
  or cancelled, as the approve link does.
- Meeting-provider webhooks always send explicit UTC start and end times
  (`...Z`), including for bookings stored before 1.18.0; the Teams bridge in
  `cascade-tax/cascade-calendar` reads them as UTC.

- Upstream 2.0.3 contains what earlier versions of this fork backported
  (1.23.1 to 1.23.4 and 2.0.0-rc.4: account linking, private-address checks,
  fail-closed availability reads, trusted-peer rate limits, no-redirect
  captcha and meeting webhooks, IANA 2026f, decoded CalDAV deletions, host
  `METHOD:PUBLISH` copies). Those run on upstream's code now; the fork's test
  cases that upstream lacked are kept beside upstream's.
- One email per booking event when Google invites the guest. Google runs its
  own scheduling for a CalDAV write to the organizer's own Google calendar and
  ignores `SCHEDULE-AGENT=CLIENT` (measured 2026-12-07): a PUT that creates
  the event emails an invitation, a later PUT an update, a DELETE a
  cancellation. When such a write or delete is verified on the host's own
  OAuth Google calendar (`google_mails_attendees`), Cascade sends the guest
  and the guest-added attendees no confirmation, reschedule notice or
  cancellation of its own; host emails are unchanged. Any other outcome (no
  write-back, a refused or unreadable write, another provider, a co-host's
  calendar, approval pending) keeps Cascade's guest emails, so a failure
  gives a duplicate rather than silence. So does an event the host took the
  guest off: for a Meet reschedule and a cancellation, Google counts only when
  the event lists the guest's own address. The CalDAV copy's description holds
  the notes plus the guest's Reschedule and Cancel links in the guest's
  language (with the notice windows); the guest phone is never written to the
  shared event. A Google Meet booking PUTs the event without attendees,
  attaches Meet, then adds the attendees (all required) with the Calendar API
  and `sendUpdates=all`, so Google's one invitation carries the Meet link; a
  Meet reschedule patches the times the same way. A dashboard cancellation
  with a reason, and a reschedule sent for approval, delete the Google event
  with `sendUpdates=none` so Cascade's email is the guest's one; if that
  quiet delete fails, the CalDAV delete runs and the reason still goes out.
  The Meet conference goes with that event, so a reschedule sent for approval
  also forgets the booking's Meet link (`forget_detached_meet`): the approval
  mints a new event and Meet, and Google's invitation carries them. The Meet
  write-back records no `caldav_calendar_href` when Google has no event for
  the booking (a recorded write-back failure instead), so the sync's orphan
  sweep cannot cancel it as deleted by the host (2026-12-08 incident).

## Merging upstream again

- Conflicts in `migrations/` never rename an upstream file. A new Cascade
  migration takes a fresh timestamp from `scripts/new-migration.sh`.
- A new upstream route, background task or setting that belongs to a
  switched-off integration is added to `src/exposure.rs`; the route guard
  test fails until it is, and `cascade-tax/cascade-calendar`'s Caddyfile
  refuses the same addresses.
- New upstream pages are checked for 24-hour times, week-start controls,
  upstream's name and its theme colors.
- `scripts/check-migrations.sh` skips its rules for the one step whose base
  is the 1.20.6 fork (it still has `migrations/074_booking_firm.sql`).

The deployment repository's weekly upstream review compares this branch with
`olivierlambert/calrs`, reviews new releases and security changes, and reports
whether these commits apply cleanly before any production update.

## Cascade image builds

`cloudbuild.yaml` stores BuildKit's complete multi-stage cache in Artifact
Registry. The cache preserves compiled Rust dependencies and intermediate
builder layers across Cloud Build workers. Build release images with:

```bash
gcloud builds submit . \
  --project cascade-calendar-prod \
  --config cloudbuild.yaml \
  --substitutions _TAG=2.0.3-cascade.1
```

The `build-cache` tag is build infrastructure, not a deployable release. Pin
production to the immutable digest of the versioned image tag.
