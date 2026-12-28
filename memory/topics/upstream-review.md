# Cal.rs upstream review and production baseline

## December 28, 2026 — upstream 2.1.0 reviewed; fork retained

Daily-hygiene source review of the 32 commits in
[0ef7ac8f...48801e95](https://github.com/olivierlambert/calrs/compare/0ef7ac8f4fac106ec3b79c459db8ef7ea0292fe8...48801e95c68bb5dc70b531292857fbfb26ec9d5f).
Production stays on `2.0.3-cascade.1`. Nothing was merged, built, tested or
deployed here; upstream's
[CI](https://github.com/olivierlambert/calrs/actions/runs/52174067762) passed.
No security fix was identified and no dependency changed. quick-xml is still
0.39.4, so RUSTSEC-2026-0195 stays open.

One fix applies to this fork by source reading (not reproduced): when the host
asks to move a request that is still pending, the guest's new time confirms it,
but `guest_reschedule_booking` never calls `resolve_booking_location`. An
event type with an automatic meeting link is then confirmed without one. 2.1.0
creates the link there. It is the first candidate for a small port, with a
regression test.

What a 2.1.0 port has to settle:

- `git merge-tree` against `cascade-main` reports 41 conflicts, 15 under
  `src`, including `booking_actions.rs`, `pending.rs`, `notify.rs`,
  `sources.rs`, `microsoft.rs` and `sync.rs`.
- Seven migrations run from 2.0.3: 2.0.4's request expiry and six new ones.
- Calendars a source lists for the first time start off until the host picks
  them. Upstream's Microsoft connect flow changes with it, and Cascade's is
  read-only with no write-calendar step.
- Hosts get up to two reminders by email about an open request, also where no
  timeout is set, and one can go out right after the upgrade.
- Hosts can move a booking themselves at `/dashboard/bookings/{id}/move`;
  moving a pending request approves it. Host SMS alerts start off.
- The new MCP tools and scopes sit under addresses `src/exposure.rs` already
  closes. Host alert settings and the move page are not integrations and
  would be live.
- Upstream now finishes a guest reschedule after a disconnect. This fork
  already covers that path.

## December 27, 2026 — 2.0.3-cascade.1 deployed (move to upstream 2.0, PTP-2231)

Production runs `2.0.3-cascade.1`, built from
`f86e029aaa32002e592687306eaf02749b9c4519`: one merge of upstream `v2.0.3`
(0cc0ca61) into `cascade-main`, digest
`sha256:0b8bd1e19e1135e6b3cd26db6271c8e048acc17b2f95d442c7a5ee27dfaefc1e`.
`CASCADE.md` lists what Cascade keeps on top of upstream; the deployment
record is `docs/plans/2026-12-27-calrs-2.0.3-cascade1.md` in
`cascade-tax/cascade-calendar`.

- The move closes #480, #473, #481 and #475 from the review below, #480 also on
  Cascade's own booking paths.
- Production's 74 migrations became 114 at the first start: 11 adopted under
  upstream's names, 40 applied, bookings unchanged. 2.0 cannot go back to
  1.20.6 except by restoring the pre-upgrade backup.
- The REST API, MCP, the OAuth server, booking webhooks and managed Exchange
  stay switched off in `src/exposure.rs`; live, every such address answers 404.
- Tests on this tree: 2,636 passed, 2 ignored (upstream's). CI run 52152161187
  passed. CodeQL flags eight lines identical to upstream; none was dismissed.
- `scripts/check-migrations.sh` skipped its rules for this one step and
  applies in full from here on.

Carried to the next weekly review:

- quick-xml 0.39.4, RUSTSEC-2026-0195: the one open advisory that can be
  reached (a connected calendar server could make one reply use about 240 to
  270 MB). It needs a `Cargo.toml` change.
- Upstream 2.0.4 (December 27, no security content): unanswered requests close
  when the meeting starts, with migration `20261227154018`. It changes
  `src/web/booking_actions.rs`, which Cascade changed too, so it is a second
  port.
- `templates/slots.html` line 1040 uses `default(value='')`: on the
  reschedule page, where no invite exists, slot links carry
  `invite={"value": ""}`. Upstream's line, harmless, worth a report upstream.

## December 27, 2026 — upstream 2.0.1 and 2.0.2 reviewed; fork retained

Daily-hygiene source review of
[eac29735...b1157965](https://github.com/olivierlambert/calrs/compare/eac2973569881c1883b5f4afbac8e6824dddd225...b11579654f972ed844d05163bae661fe9d98ffa7).
Production stays on `1.20.6-cascade.8`. No migrations or third-party
dependency changes. Nothing was built, tested or deployed here; upstream's
[CI](https://github.com/olivierlambert/calrs/actions/runs/52029082745) passed.

Merged upstream fixes for defects this fork still has by source reading:

- #480 (2.0.2): a booking request now finishes its calendar writes and emails
  after the guest disconnects. The fork's four booking handlers still run them
  inside the request. `src/web/booking_commit.rs` holds upstream's approach.
- #481 (2.0.1): `google_callback` reports a failed credential save. The fork
  still discards both database results.
- #475 (2.0.1): the availability overlay is dismissed on Back or Forward.
- #473 (2.0.2): pending emails omit the submitted name and notes, and expiry
  emails omit the name, because the address is unverified. The fork's pending
  email still includes both.

These are candidates for a small hand port through the weekly review and its
deployment approval. Longer durations and buffers, the Kerio Connect preset and
the favicon preview have no identified Cascade need.

## December 8, 2026 — 1.20.6-cascade.8 deployed (Google Meet reschedule-approval fix)

An approved guest reschedule of a Google Meet booking was cancelled by the
next sync as "deleted by the host": the pending step quietly deleted the
Google event but kept the Meet link, so the approval created no event, the
write-back still recorded an href, and the orphan sweep cancelled it. Fixed on
`cascade-main` (recorded in CASCADE.md) with end-to-end regression tests
against a mock Google Calendar API. Arthur approved the deploy; source
`5432e670f05b391c33266577449b832fc294977a` is in production as
`1.20.6-cascade.8`, digest
`sha256:2a570935489c687974e3665d91a5869d93b1e2ed51c6a15bc647afe0a42b9d7d`.
A move to upstream 2.0.x must keep the fix, including recovery of already
pending bookings with a detached Meet link and the write-back failure when
Google has no event.

The regression test reproduced the cancellation with the fix disabled. The
mock API tests cover approval followed by an orphan sweep, recovery of legacy
pending bookings, and a Meet patch with no Google event. All 1,401 tests,
formatting, Clippy, and CI passed. A pre-deploy backup and a startup rehearsal
on a copy of production data confirmed all 74 migrations were intact and
database integrity passed. The post-deploy checks confirmed the pinned digest,
healthy services, a completed sync, unchanged bookings, and reachable public
booking and sign-in pages. The guest reschedule and host approval sequence
was verified against the mock API. See the [December 9 archive note](../recent/2026-12-09.md).

## December 7, 2026 — 1.20.6-cascade.7 deployed

Source `503045a796a3320e9ea132e675563ea3a3e39508` (one email per booking event
when the organizer's Google calendar invites the guest; recorded in CASCADE.md)
is in production as `1.20.6-cascade.7`, digest
`sha256:ce02d2e3cfd0ce0784e250235d5a0a614a9d1e62912f645d91eae7de1e32bc24`.
1397 tests passed. A move to upstream 2.0.x must keep it: Google ignores
`SCHEDULE-AGENT=CLIENT` on the organizer's own calendar, so upstream's
write-back still double-emails Google guests.

## November 22, 2026 — 1.20.6-cascade.6 deployed

Source `e8416472718fd82799aebf3f18cb11153c078a2b` (upstream #460/#461 and
#462/#464 backports, recorded in CASCADE.md) is in production as
`1.20.6-cascade.6`, digest `sha256:e4184fab18f32b9780fa7473a879daafa4782f84bd57e4696681798b1fa74537`.
1386 tests passed. A later move to upstream 2.0.x drops both backports as
already present. Details are in the deployment repository.

## November 22, 2026 — upstream 2.0.0 final; narrow backport proposed

Upstream released [2.0.0](https://github.com/olivierlambert/calrs/releases/tag/v2.0.0)
(eac29735) on November 20 after [rc.4](https://github.com/olivierlambert/calrs/releases/tag/v2.0.0-rc.4);
rc.3 to 2.0.0 adds no migrations. The fork stays on `1.20.6-cascade.5`. The weekly
review proposes `1.20.6-cascade.6`, pending approval, with two hand ports:

- [#460](https://github.com/olivierlambert/calrs/issues/460)/[#461](https://github.com/olivierlambert/calrs/pull/461):
  percent-decode CalDAV deletion hrefs in `delete_events_by_href` and the
  provider `sync_delta`. Production logged 13 missed Google deletions in six days.
- [#462](https://github.com/olivierlambert/calrs/issues/462)/[#464](https://github.com/olivierlambert/calrs/pull/464):
  host new-booking and cancellation emails attach a METHOD:PUBLISH copy
  without ATTENDEE instead of REQUEST/CANCEL.

Neither applies cleanly to this branch. The rc.4 month-navigation redesign and
#468's delta memo are not proposed. Details are in the deployment repository.

## November 18, 2026 — retain the stable fork through upstream 2.0.0-rc.3

Retain `1.20.6-cascade.5`. The maintenance review covered the five upstream
release merges from beta.2 through [rc.3 at 67b25c8427db2311d14e1261c533f3a8ad402d72](https://github.com/olivierlambert/calrs/commit/67b25c8427db2311d14e1261c533f3a8ad402d72).
I checked the commit inventory (429 commits, 277 excluding merges), the
earlier release assessments below, the permission and provider paths, package
changes and migration compatibility against fork revision
`08c7b7a378e08fb7d81852580d9768494c371eb4`.

- **Database.** All 74 fork SQL files and all 112 upstream SQL files applied
  separately to empty SQLite databases with clean integrity and foreign-key
  checks. I populated the fork schema with a synthetic account, event type
  and booking with a Firm value. Selecting pending files by migration name,
  as upstream does, first tries `064_booking_time_version`, whose column
  already exists under Cascade's `065` identity. Independently, upstream's
  timestamped Microsoft migration tries to add the existing client ID column.
  Both transactions rolled back with the schema, all migration identities
  and the booking intact. A future port needs explicit adoption for both
  histories and preservation of the Firm data.
- **Provider access.** Cascade requests Microsoft `Calendars.Read`. The rc.3
  authorization request and token check both require `Calendars.ReadWrite`.
  Upstream selects writable calendars per host and reconciles vanished
  provider copies. Cascade must preserve its read-only Microsoft and feed
  behavior, including the prohibition on cancelling a booking from such a
  sweep. Managed Exchange adds a service-account impersonation path that
  rechecks the enabled user, trusted address and derived mailbox. Google
  adds absence reads and guest-copy handling. These provider behaviors
  require separate adoption decisions if a port is undertaken.
- **Application permissions and disclosure.** The OAuth server binds grants
  to the REST or MCP resource, enforces PKCE, and rechecks the user, scopes
  and grant on use. REST accepts personal tokens as well, checks the
  operation's scope and reduces a write-only booking response to ID and
  status. MCP exposes event-type lookup, the caller's busy intervals and
  invite-link creation, gated by separate scopes. Booking webhooks can send
  guest contact details, answers and attendees to a configured receiver.
  Signing, checked destinations and management permissions govern delivery.
  Host notes have a separate recipient check. Retain the fork's existing
  exposure. [OAuth](https://github.com/olivierlambert/calrs/blob/67b25c8427db2311d14e1261c533f3a8ad402d72/src/oauth.rs),
  [MCP](https://github.com/olivierlambert/calrs/blob/67b25c8427db2311d14e1261c533f3a8ad402d72/src/web/mcp.rs),
  [REST](https://github.com/olivierlambert/calrs/blob/67b25c8427db2311d14e1261c533f3a8ad402d72/src/web/api.rs)
  and [webhook payloads](https://github.com/olivierlambert/calrs/blob/67b25c8427db2311d14e1261c533f3a8ad402d72/src/web/webhooks.rs).
- **Scheduling and presentation.** Upstream spends limited invitations
  inside the booking transaction, blocks unreadable recurrence conservatively,
  adds per-server background scheduling and reserves SMS usage by segment.
  Dashboard and guest templates changed throughout the range. Carry the
  existing Cascade booking follow-up behavior, guest-facing times, week
  start, branding and invitation rules into any future candidate. The older
  release assessments below identify individual booking and timezone fixes.
- **Dependencies.** All four new or changed registry package/version/checksum
  entries in Cargo.lock matched the crates.io index. Swagger UI's JavaScript,
  CSS and three license/notice files matched the integrity-verified
  `swagger-ui-dist@5.34.1` npm archive byte for byte. The viewer disables
  the external validator and persistent authorization and omits cookies on
  requests. Diff whitespace warnings were confined to two vendored license
  files.

Upstream's [exact-revision CI](https://github.com/olivierlambert/calrs/actions/runs/43702292902/job/132775836362)
reported 2,479 passing tests and two ignored. Its log includes OAuth, MCP,
REST, Exchange, webhook, concurrency and write-destination suites. Locally,
all 25 Cascade behavior tests and the Microsoft read-only sync regression
passed against the fork. This closes the decision to retain the fork at
this upstream revision. Integration, a production-data migration rehearsal,
live-provider tests and deployment remain outside this review.

## November 15, 2026 — 1.20.6-cascade.5 deployed

The private deployment repository now pins source
`ba43c2a89732af82f03a7e829d09713930e3767f` and immutable Artifact Registry
digest `sha256:33c36947846348b96d19a54389f1278d74adddc2b660b02037f72c428ce8cf5e`.
Cloud Build `bcf61417-8fb5-4946-8760-c4a2e7386ac9` succeeded; its source archive
matches the commit except upload-filtered `.gitignore`, with the archive hash
verified against build metadata. Arthur's 15:39 PST approval (“yeah okay go
for it”) is resolved against those artifacts and the pre-deploy backup in
the private repository.

The real image migration/startup path passed on an isolated copy of the live
database without changing schema, 74 migration identities or booking/account
hashes. Production is healthy on the new digest, with the same hashes and
integrity ok. Public full slots and Firm form work; Sunday-first month/week,
forced 12-hour display, exact light/dark CSS and styled 404 remain. Teams
meeting creation and deletion succeeded, unsigned bridge requests return 401,
and no application warnings/errors were observed after restart. No real
booking, approval, guest email or sign-in was exercised. Source CI and CodeQL
passed. The complete verification and rollback receipt lives in the private
`cascade-tax/cascade-calendar` review topic and execution plan.

No additional source change, database migration, feature adoption, Graph write
permission or policy setting was introduced during deployment. The wider
beta.3–rc.3 review gap and assistant hygiene watermark remain unchanged.


## November 15, 2026 — approved stable security/availability patch

Arthur approved the weekly proposal at 15:39 PST: “yeah okay go for it”.
The release label is `1.20.6-cascade.5`; the binary retains the 1.20.6 base.
Deployment approval `f8caeee8d9394e29967287f93c8c7193` belongs to the private
deployment repository. This entry records the source candidate, not deployment.

Ported stable commits ae370a94/98661355 (strict availability SQL reads),
2728ca2c/8e4e0578 (trusted peers, outbound checked-address resolution, literal
and redirect guards, captcha/meeting no-redirect policy), and the complete
v1.23.3→v1.23.4 timezone-data/test/currentness delta. Hyper 0.14 becomes a direct
dependency naming an already-locked type; no dependency version changes.
No migrations, templates, Graph scopes, read-only orphan guards, Firm fields,
invitation naming or detached approval follow-up were removed or replaced.
The existing horizon-only schema uses a strict horizon lookup instead of
upstream's newer fixed-date window fields.

One independent security-boundary investigation and one candidate review ran.
The review found two defects in the upstream backports: failed timezone SQL
reads could still be accepted at approval, and opaque parsed scheme-less proxy
URLs lost their hostname exemption. Reused the existing strict event_timezone
helper for mutating availability checks and require a parsed proxy hostname
before accepting the URL form. Regression coverage includes both approval
routes and actual proxied requests with scheme-less names and credentials.
No additional concrete review findings were reported.

Verification: formatting and all-target clippy with warnings denied passed;
full suite 1377 passed, zero failed, two opt-in tests ignored. The ignored
IANA cross-check was run separately: 1,092,840 offsets across 597 zones agree
except 141 documented historic parser differences. Seven failure-injection
cases and 17 outbound-guard cases pass. Temporarily restoring old redirect
behavior fails both captcha/meeting tests; restoring empty-on-error reads
accepts the booking (200 instead of 500). The approval timezone regression
and scheme-less proxy parser test also failed before their corrections.
The imported allowlist test now pins its initial environment policy under
the existing lock so another test's DB cache cannot supply it. No production
allowlist or proxy policy was changed to make tests pass. The IANA currentness
check reports both bundled/latest as 2026f. Private deployment tests pass.

This patch does not promise provider freshness after a refresh timeout and
does not add 1.21–1.23 features or 2.0 prerelease fixes. The wider upstream
review gap remains; the assistant hygiene watermark is not advanced.


## November 15, 2026 — rc.3 incremental review; full review outstanding

Reviewed the complete 22-commit, 13-file incremental diff from
`27a4918cea677ffacc95302f29193c4d52cbbadb` through
[`67b25c8427db2311d14e1261c533f3a8ad402d72`](https://github.com/olivierlambert/calrs/commit/67b25c8427db2311d14e1261c533f3a8ad402d72),
upstream `2.0.0-rc.3`. The gap from the completed beta.2 watermark is now
429 commits across 404 files. This incremental review does not complete the
outstanding beta.3–rc.2 API/OAuth/MCP, provider, security and compatibility
review; the assistant policy's completed-review watermark remains unchanged.

- Calendar/provider sync and resource feeds now resolve DTEND's own timezone,
  including VTIMEZONE definitions, and convert it to DTSTART's stored zone.
  A converted end in the second occurrence of a repeated hour advances to
  the first wall time that readers interpret at or after that instant. This
  deliberately may block through the repeated hour's end. Unknown/floating
  zones remain unchanged. Cascade's current helper returns explicit DTEND
  unchanged, so it does not contain this correction.
- Orphan cancellation now interprets legacy booking times in the event's
  timezone, falling back to its owner's timezone rather than the assigned
  host's. Cascade retains the older UTC-only ended check. A later port must
  preserve Cascade's prohibition on cancelling bookings from read-only
  Microsoft/feed sync, plus its detached notification/cancellation work.
- MiniJinja enables its existing `urlencode` feature to fix private-team
  invite rendering. Cargo.lock adds percent-encoding to that package's
  dependency list; no package version changes beyond Cal.rs occur. Upstream
  adds an HTTP regression test; it was inspected but not executed here.
- Troubleshoot changes available/busy colours, and documentation updates the
  edit URL and image examples. Preserve Cascade's exact theme requirements
  when considering that presentation change.
- No migrations or Microsoft OAuth source changed in this incremental range.
  The previously reproduced schema collision and upstream ReadWrite versus
  Cascade read-only permission mismatch remain unresolved.

Verification: compiled unchanged upstream `utils`, `tzid` and `windows_zones`
modules in a disposable Rust test harness against existing cached dependencies.
All three focused upstream end-time tests passed (mixed zones, repeated-hour
ends and unresolved zones). The cached timezone dependency is not a validation
of upstream's new vendored timezone data. Incremental diff whitespace checks
passed. Temporary files were removed. Full app, sync/database integration,
private-invite HTTP rendering, provider behaviour and populated Cascade
migration were not tested.

Disposition: retain the custom fork and previously recorded deployment.
Only this maintenance record changed; no source integration, dependency
installation, service restart, permission change or production deployment.
The broader upstream review remains an unresolved hygiene finding. Live
production was not reverified.

## November 13, 2026 — release-candidate assessment; full review outstanding

Inspected the release inventory and selected booking, OIDC, availability and
timezone source at
[`27a4918cea677ffacc95302f29193c4d52cbbadb`](https://github.com/olivierlambert/calrs/commit/27a4918cea677ffacc95302f29193c4d52cbbadb),
upstream `2.0.0-rc.2`. Since the November 10 beta.4 assessment the range adds
58 commits across 156 files (7,838 insertions, 1,764 deletions). The full gap
from the completed beta.2 watermark is 407 commits and 403 changed files.
This remains a partial assessment, not a completed release or security review;
the assistant policy's reviewed-upstream watermark stays at
`b42fa9ecf22549f9f86e8e18b42608b6925cab6f`.

- Booking queries widen calendar-event windows before timezone conversion;
  bookings retain their own event-type buffers. `booking_time.rs` pads UTC
  instants before conversion and preserves legacy meeting-zone timestamps,
  including spring gaps. CLI booking now shares date-override selection with
  the web path. These changes overlap Cascade's booking/approval customizations
  and require integration tests before a port.
- Guest rescheduling rereads status, token and stored times under the booking
  lock, then repeats those conditions in its UPDATE. A zero-row update refuses
  the move before notifications. Source inspection is not a concurrency test.
- OIDC requests UserInfo only when the ID token lacks email, passes the verified
  subject to the client check, and retains email-verification requirements.
  Intentional refusals render HTTP 403; an explicitly empty groups array clears
  old memberships. Provider HTTP requests gain a 30-second timeout. The
  network flow, error disclosure and broader beta.3 permission paths have not
  received full behavioral/security validation here.
- The vendored timezone files move from 2026b to 2026f. Upstream adds currentness
  and transition cross-check tooling, with wall-time adjustments for the old
  parser's Alaska and Dublin suffix handling. The Cargo dependency list and
  versions do not change in this incremental range; the package version and
  vendoring comments do. Timezone data provenance and the Rust parser's full
  transition comparison were not independently verified.
- There are no migration changes since beta.4. The actual Microsoft scripts
  still collide on `microsoft_oauth2_client_id`, and upstream continues to
  request and require `Calendars.ReadWrite`. Cascade's read-only permission,
  schema adoption, booking customization, branding and display constraints
  therefore remain unresolved for a full upgrade.

Verification: the unchanged upstream `availability_rules.rs` ran directly
with `rustc --test`: all five tests passed. Eight selected offset fixtures
passed with the actual vendored data compiled by the system `zic` and read by
Python `zoneinfo`; this does not test chrono-tz's parser. Python compilation,
shell syntax and incremental diff whitespace checks passed. An in-memory
SQLite fixture using the actual Cascade and upstream Microsoft scripts again
reproduced the duplicate-column failure. All temporary fixtures were removed.
No full application build, HTTP/OIDC/provider/concurrency test, populated
Cascade migration rehearsal or independent timezone-source check ran.

Disposition: retain the custom fork and the previously recorded deployment.
Full review of the API/OAuth/MCP, provider, security and compatibility changes
since beta.2 remains an outstanding hygiene finding. Only this maintenance
record changed; no source integration, dependency install, restart, permission
change or deployment occurred, and live production was not reverified.

## November 10, 2026 — beta.4 incremental assessment; full review outstanding

Inspected the release inventory, all eight additional migrations, and selected
network, proxy, credential, resource-feed and Microsoft compatibility source at
[`a37c6d50e120b064372f02af9a6bc5eb32a3d5fe`](https://github.com/olivierlambert/calrs/commit/a37c6d50e120b064372f02af9a6bc5eb32a3d5fe),
upstream `2.0.0-beta.4`. Since yesterday's beta.3 assessment this adds 104
commits and changes 223 files (25,918 insertions, 5,148 deletions). The total
range from the completed beta.2 watermark is 349 commits and 301 files.
This is a partial assessment; the assistant repository's reviewed-upstream
watermark remains `b42fa9ecf22549f9f86e8e18b42608b6925cab6f`.

- The Microsoft migration collision remains reproducible against Cascade's
  actual `064_microsoft_graph.sql`. Upstream `src/microsoft_oauth.rs` still
  requests and validates `Calendars.ReadWrite`. Preserve Cascade's schema
  adoption and read-only provider contract; the beta.3 constraints below remain.
- `src/net_guard.rs` supplies a checked DNS resolver for calendar/feed clients,
  checks private literals and redirect targets, and refuses requests naming an
  outbound proxy's own host unless allowlisted. Proxied destinations rely on
  the proxy's filtering; fixed provider/admin endpoints use `plain_builder`.
  `src/resources.rs` now uses the guarded client. A port needs direct and
  proxied request checks, including existing private calendar sources.
- `src/trusted_proxies.rs` adds configurable trusted peers, defaulting to
  loopback/private/link-local ranges; invalid environment configuration trusts
  no proxy. `src/web/mod.rs` adds persistent booking-rate counters with
  in-memory fallback on database-write failure. These are new behavior and
  deployment assumptions, not verification of Cascade's live network boundary.
- The manifest upgrades reqwest from 0.11 to 0.12 and enables AES zeroization.
  `src/crypto.rs` wraps key material and decrypted strings in `Zeroizing`.
  No dependency provenance, full credential-lifetime or runtime validation was
  completed; no packages were installed.
- The eight migrations add background full-sync attempt time, recurring-event
  RDATE flags, API consent attribution, SMS delivery status, trusted proxies,
  persisted rate counters, and landing-page ordering/profile fields. The
  `rename_next_free_slugs` migration is deliberately a no-op (`SELECT 1`).
  The release inventory also changes recurrence, booking concurrency, Exchange
  parsing, SMS accounting, pagination and public/dashboard presentation. Those
  broader implementations and the unfinished beta.3 API/OAuth/MCP permission
  paths still need full review; release notes alone do not establish correctness.

Verification: all 112 actual upstream SQL scripts applied to an empty in-memory
SQLite database with foreign keys enabled; integrity and foreign-key checks
passed. Populated minimal fixtures verified RDATE backfill for series masters,
overrides and ordinary events in both caches, and preservation of existing SMS
usage as `sent`. The actual Microsoft scripts reproduced
`duplicate column name: microsoft_oauth2_client_id`. These disposable in-memory
checks do not validate a populated Cascade upgrade, the migration runner,
application compilation, HTTP/provider behavior, browser behavior or security.

Disposition: retain the custom fork and the previously recorded
`1.20.6-cascade.4` deployment; live deployment was not reverified. Full beta.3/4
review remains an outstanding hygiene finding. Only this maintenance record
changed; no application integration, install, restart, permission change or
deployment occurred.

## November 9, 2026 — beta.3 initial assessment; full review outstanding

Inspected the release inventory and selected compatibility-sensitive source at
[`35b2d221d56a82c43bc8513e69149d53ea25afb1`](https://github.com/olivierlambert/calrs/commit/35b2d221d56a82c43bc8513e69149d53ea25afb1),
upstream `2.0.0-beta.3`. The delta since the completed November 8 watermark
`b42fa9ecf22549f9f86e8e18b42608b6925cab6f` is 245 commits, 200 files,
66,574 added lines and 4,528 removed lines, including 23 new migrations.
This is an initial compatibility assessment, **not a completed release review**.
The assistant repository's reviewed-upstream watermark remains unchanged.

Confirmed integration constraints:

- Upstream `migrations/20261108100216_microsoft_oauth.sql` adds the same
  three authentication configuration columns already shipped in Cascade's
  `064_microsoft_graph.sql`. Applying the upstream script after the Cascade
  script fails with `duplicate column name: microsoft_oauth2_client_id`.
  A port needs deliberate schema adoption preserving existing encrypted
  settings, migration identities and Cascade's legacy adoption path.
- Upstream `src/microsoft_oauth.rs` requests `Calendars.ReadWrite`; Cascade's
  `CASCADE.md` requires delegated read-only Microsoft access. Upstream's Graph
  provider also implements event writes/deletes and cross-calendar orphan
  checks. These paths require explicit reconciliation with Cascade's ban on
  Microsoft write-back and booking cancellation from read-only sync sweeps.
- The release inventory adds an OAuth authorization server, HTTP MCP, REST
  API, outgoing booking webhooks, global Exchange impersonation, booking
  questions/notes, time off, per-event-type write targets and Google absence
  reads. Booking serialization and fail-closed availability also change.
  The new permission, data-disclosure, provider and concurrency paths have
  **not** received a full source or behavioral review in this hygiene run.
- `Cargo.toml` adds quick-xml, encoding_rs and utoipa, plus parser support for
  tests. Dependency provenance and vendored Swagger UI remain unreviewed.
  Prior migration-builder, presentation, Firm/attendee and detached-approval
  constraints continue to apply.

Verification: all 104 upstream SQL scripts applied to an empty in-memory
SQLite database with foreign keys enabled; foreign-key checks and integrity
passed. A separate minimal fixture reproduced the Microsoft-column collision
using the actual two migration scripts. These checks do not validate populated
Cascade migration, provider behavior, compilation, browser behavior or release
security. No dependencies were installed and no application source was changed.

Disposition: retain the current custom fork; the preceding November 8 weekly
record reports deployment of `1.20.6-cascade.4`. No runtime or deployment state
was reverified here. Full beta.3 review remains an outstanding hygiene finding;
no integration, restart, credential/authorization change or deployment occurred.


## November 8, 2026 (weekly) — 1.23.1 security release; backport proposed

Upstream `main` is unchanged at `b42fa9ec` (reviewed above). Upstream
published [v1.23.1](https://github.com/olivierlambert/calrs/releases/tag/v1.23.1)
(`a688eb4`, branch `1.23.x`, not on `main`), a security-only release with no
migrations. All three fixed defects exist in the `1.20.6-cascade.3` baseline:

- Account adoption (#371; `0cd7eb0`, `6526dbd`, `51df835`): registration, OIDC
  auto-registration and `calrs user create` take any `accounts` row with the
  same email, even an owned one (`src/auth.rs` ~897 and ~1545,
  `src/commands/user.rs` ~92). Startup orphan linking in `src/db.rs` ~419.
- Private-address check (`4b6b0bf`, `d536c45`): `src/caldav/mod.rs`
  `is_private_ip` matches only `fe80`/`fc00`/`fd00` first segments and misses
  IPv4-embedded IPv6 forms, multicast and benchmark ranges.
- Recycled-address SSO takeover (`51c695f`): `find_or_create_oidc_user` links
  by email to an account already holding another `oidc_subject` (~1483, ~1499).

Trial cherry-pick onto `2c425d1`: `4b6b0bf` and `d536c45` apply cleanly; the
other four conflict in `src/auth.rs`, `src/commands/user.rs`, `src/db.rs`,
`src/web/tests/auth_pages.rs` and `CLAUDE.md` and need a manual port. Not
compiled. Proposed `1.20.6-cascade.4` as a backport only; the 1.21–2.0 port
constraints above still apply to any later move.

Open upstream defects in code present in our base: #375 (collective busy time
counts weight-0 excluded members, `src/booking_time.rs` team predicate), plus
#373, #374, #376, #377 and #363 opened Nov 7–8. #121/#161 closed and
#143/#182 merged. No published GitHub security advisories.

Production pin reverified: tag `1.20.6-cascade.3` resolves to
`sha256:a8232bc7…dc6ad7`; Cloud Build `7a823e66` source archive matches
`2c425d1` file for file (only `.gitignore`, `.worktrees/`, `temp/` differ).
Live public pages: Sunday-first week, AM/PM formatter, all 64 light/dark theme
tokens identical to `templates/base.html`, styled 404. Fork CI and Docker
publish pass on head. Production approval `35d638b5506449e5acfd0273993d5169`
was approved and `1.20.6-cascade.4` (revision `782350c`, digest
`sha256:a99232cd…c302e8`) deployed the same day; the four conflicting commits
were hand-ported. Deployment record: `cascade-tax/cascade-calendar`
`memory/topics/calrs-upstream-review.md`.

## November 8, 2026 — 2.0.0-beta.2 maintenance review; retain custom fork

Reviewed the release inventory and compatibility-sensitive source in the
50-commit, 86-file range from `37f8f378ed3e126fcbaf18744f169e61751007e0` through
[`b42fa9ecf22549f9f86e8e18b42608b6925cab6f`](https://github.com/olivierlambert/calrs/commit/b42fa9ecf22549f9f86e8e18b42608b6925cab6f).
This covers the 2.0.0 beta dashboard redesign, migration discovery, CLI input
handling, Markdown links, and fixed-timezone embeds. It is a maintenance and
portability assessment, not an exhaustive security or visual audit.

- [Beta 1 / #348](https://github.com/olivierlambert/calrs/pull/348) replaces
  the dashboard/admin presentation, adds week/usage views, sidebar hints,
  search, keyboard shortcuts and unsaved-form guards. Archivo is bundled and
  served locally. The overview scopes booking reads to hosts and renders
  synced calendar events as anonymous busy blocks; admin statistics remain
  behind `AdminUser`. New formatting in `web/format.rs` and
  `overview_stats.rs` uses 24-hour times. A port must restore Cascade's
  12-hour display and Sunday-first behavior throughout these new surfaces,
  retain its exact themes/branding, and preserve the team-inclusive event
  count: upstream's new overview still counts only personal event types.
- Migrations 080 and 081 add last-login tracking and dashboard indexes.
  Login triggers defer new MFA-required local sign-ins until verification;
  the initial backfill takes the newest retained session without that filter.
  Admin upcoming-booking statistics intentionally approximate legacy local
  timestamps as UTC; source comments acknowledge an offset-sized boundary
  error. Do not treat those figures as exact booking-time reconciliation.
- [#351](https://github.com/olivierlambert/calrs/pull/351) replaces the manual
  migration array with `build.rs` discovery. Existing names stay fixed; new
  names use UTC timestamps. SQL and tracking rows still commit together.
  **Confirmed port blocker:** Cascade's previously planned offset puts
  upstream 080/081 at 082/083, but the unchanged builder rejects numbered
  migrations above 081. Adapt the legacy ceiling and name-pinning tests, or
  deliberately map these not-yet-shipped scripts to timestamp names. Preserve
  all shipped Cascade names and the legacy `062_microsoft_graph` adoption
  before applying migrations; merely replacing `src/db.rs` would lose it.
- [#352](https://github.com/olivierlambert/calrs/pull/352) and
  [#353](https://github.com/olivierlambert/calrs/pull/353) restrict server and
  preview Markdown links to HTTP, HTTPS, mailto and relative destinations;
  the preview also escapes quotes before constructing attributes. The current
  fork lacks these new checks. Carry these fixes explicitly into a separately
  authorized update; this review did not reproduce browser exploitation or
  apply a security patch.
- [#354](https://github.com/olivierlambert/calrs/pull/354) adds stdin password
  input, refuses failed terminal reads and empty source passwords, and makes
  source IDs literal, unambiguous prefixes. Booking cancellation gains the
  same literal-prefix selection. No credentials were read or changed here.
- [#355](https://github.com/olivierlambert/calrs/pull/355) and
  [#357](https://github.com/olivierlambert/calrs/pull/357) add fixed-format and
  fixed-event-timezone embeds, including booking POST handling. Normal links
  ignore these options without embed mode. Rescheduling still uses the normal
  visitor-zone page. The 12-hour formatter moves into the page head so the
  initial slot rendering can call it. Keep Cascade's forced 12-hour behavior,
  Firm field and invitation titles when reconciling these paths.

Verification: all 81 upstream SQL scripts applied to in-memory SQLite.
Populated checks passed for login backfill, ordinary login, MFA completion,
required-MFA deferral, OIDC, foreign keys and database integrity. The actual
upstream `build.rs` compiled and generated all 81 ordered names; adding a
synthetic 082 script reproduced its rejection. Three unchanged upstream
build-script unit tests passed in a dependency-free Rust harness. Embed
JavaScript, both migration shell scripts and diff whitespace checks passed.
Temporary fixtures were removed. Full application compilation, HTTP/provider
tests, browser tests, translation accuracy, fork integration and a production
backup migration rehearsal were not verified. Cargo changes only the app
version; no dependency changes occur in this range.

Disposition: retain the recorded `1.20.6-cascade.3` baseline and all
`CASCADE.md` customizations. Carry forward prior slug-collision, Microsoft
read-only/cancellation, migration, and detached approval-follow-up constraints.
Only maintenance records changed; no source integration, dependency install,
restart, application configuration change or deployment occurred.

## November 7, 2026 — 1.23.0 reviewed; retain custom fork

Reviewed all substantive source changes in the 16-commit, 46-file range from
`c18f088076cfeab488e6c652858bf9d84bba74a6` through
[`37f8f378ed3e126fcbaf18744f169e61751007e0`](https://github.com/olivierlambert/calrs/commit/37f8f378ed3e126fcbaf18744f169e61751007e0).
This includes the 1.23.0 release and the subsequent Docker-tag correction.

- [#337](https://github.com/olivierlambert/calrs/pull/337) adds a booking
  directory and per-user favorites. Discovery and saves recheck visibility,
  enabled state and expiry; private-team host searches are membership scoped.
  Internal meetings on private teams remain discoverable by authenticated
  colleagues under upstream's documented internal-meeting semantics. Favorite
  writes require CSRF and are idempotent; internal invites remain single use.
  A port must review this discovery behavior and preserve Cascade branding.
- [#339](https://github.com/olivierlambert/calrs/pull/339) adds per-source
  calendar selection in the UI and CLI. Disabled calendars retain discovery
  metadata but lose cached events and stop contributing busy time. If an event
  type's selected conflict calendars are all disabled, it falls back to the
  remaining synced calendars. All-disabled sources intentionally have none.
  Re-enabling invalidates sync state; a generation check rejects stale sync
  markers. The orphan-booking sweep skips disabled write calendars.
- The source-selection route checks ownership and CSRF. Source colors are
  restricted to hex before rendering. CLI source prefixes reject ambiguity.
  Preserve the fork's Microsoft read-only/write-back and cancellation guards;
  upstream's statement that any calendar can receive bookings must not replace
  Cascade's provider restrictions.
- Migrations 078 (favorites) and 079 (sync flags/generation) are registered in
  `src/db.rs`. Cascade now occupies 074 with Firm: a future port must place
  upstream 077/078/079 at 079/080/081, after reconciling earlier migrations.
  This supersedes the November 3 proposed 077-to-078 mapping. Include the new
  favorites table in the duplication guard's explicit exclusion decision;
  personal favorites must not be blindly copied with event types.
- [#329](https://github.com/olivierlambert/calrs/pull/329) adds a Baikal preset;
  [#338](https://github.com/olivierlambert/calrs/pull/338) removes external DNS
  from source-edit test fixtures. [#342](https://github.com/olivierlambert/calrs/pull/342)
  makes Docker `latest` follow stable tags and `next` follow prerelease tags.
  Cargo changes only the application version, with no dependency delta.

Verification: all 79 registered upstream migration scripts applied in memory.
Populated fixtures verified preserved/default-on existing calendars, default-on
new calendars, favorite deduplication and cascading removal on event deletion.
The new browser-test script passes Node syntax checking; diff whitespace checks
pass. Rust compilation, HTTP/provider tests, browser tests and production-shaped
migration rehearsal were not run. Translation wiring was reviewed, not linguistic
accuracy. This is maintenance review, not deployment or full security clearance.

Disposition: retain `1.20.6-cascade.3` and all custom behavior in `CASCADE.md`,
including Firm, detached approval follow-up, attendee emails, team counts,
12-hour times and Sunday-first weeks. Carry forward the earlier slug-collision
and port constraints. No source integration, dependency installation, service
restart, configuration change or deployment occurred.

## November 6, 2026 — Firm field and approval attendees; baseline 1.20.6-cascade.3

Production moved to `1.20.6-cascade.3` (fork revision `2c425d1`). It adds
Cascade migration `074_booking_firm`, so an upstream port shifts upstream's
074 onward by one more than previously recorded. The booking form's Firm
field titles invitations `Cascade <> {firm}`; host emails list guest-added
attendees and the firm; the overview count includes team event types. The
deployment record is in `cascade-tax/cascade-calendar`
`memory/topics/calrs-upstream-review.md`.

## November 5, 2026 — approval follow-up detached; baseline 1.20.6-cascade.2

Production moved to `1.20.6-cascade.2` (fork revision `4578242`), a fork
patch with no migration; the deployment record is in
`cascade-tax/cascade-calendar` `memory/topics/calrs-upstream-review.md`.
Approvals (email link and dashboard) now answer once the guarded status
flip commits; the meeting link, write-back, watcher offers, SMS and emails
run through `spawn_after_response`, tracked with the email tasks. Host and
guest cancellations delete calendar copies the same way. Upstream `main`
(through `c18f088`) still runs this work inline in `approve_booking_by_token`
and `confirm_booking`: a port must keep the detached follow-up and the
`settle_background` waits in tests that read approval side effects.

## November 3, 2026 — week-start preferences reviewed; retain custom fork

Reviewed the 15-commit, 37-file delta from
`79f3942f3ed4978ded7bb76cdd3fbb43c2eec043` through
[`c18f088076cfeab488e6c652858bf9d84bba74a6`](https://github.com/olivierlambert/calrs/commit/c18f088076cfeab488e6c652858bf9d84bba74a6).
These changes are under Unreleased; the manifest remains 1.22.0.

- [#332](https://github.com/olivierlambert/calrs/pull/332) adds event → account
  owner → site week-start preferences, with Monday as the initial site and
  fallback value. Availability editors, personal/team/dynamic-group booking,
  embeds and rescheduling use that order. Stored availability keys remain
  Sunday=0; weekly booking limits are unchanged. Copy-to-all selects the first
  enabled day in displayed order. AJAX navigation updates headings and the
  week anchor together. Forms distinguish absent (preserve), empty (inherit),
  and invalid (reject) values; duplication copies the preference.
- Migration 077 adds a required site setting and nullable user/event
  overrides, constrained to seven named weekday keys. It is registered in
  `src/db.rs`. A Cascade port must shift it to 078 after the previously
  reviewed migrations and preserve fixed Sunday-first display and booking
  limits. Adopting upstream's configurable controls or Monday defaults would
  change the fork's recorded behavior; this review does not authorize that.
- [#328](https://github.com/olivierlambert/calrs/pull/328) adds a noindex,
  nofollow response header and HTML meta tag. Crawling is not blocked; this
  is a search-indexing directive, not access control. [#331](https://github.com/olivierlambert/calrs/pull/331)
  vertically centers the base container, requiring visual checking against
  Cascade's customized pages before a port.
- [#335](https://github.com/olivierlambert/calrs/pull/335) fixes test fixtures:
  English browser assertions, available weekdays for pending reschedules,
  and actually offered DST-crossing slots. No dependency or provider-module
  changes occur in this range. Translation wiring was inspected; translation
  prose was not linguistically audited.

Verification: all 77 upstream migration scripts applied to in-memory SQLite.
A populated fixture for migration 077 preserved availability rows and inherited
user/event defaults, accepted seven weekday keys and rejected malformed values.
The changed Python and JavaScript test scripts parse; `git diff --check`
passed. Full compilation remains blocked before app compilation by missing
cached `totp-rs` under `cargo test --offline --locked --no-run`. No package
was installed. Rust/HTTP/browser tests, fork integration and live behavior
were not verified; the disposable upstream archive was removed.

Disposition: retain the customized fork and recorded `1.20.6-cascade.1`
production baseline. Carry forward the November 1 slug-collision reproduction
and other porting constraints. Only maintenance records changed; no source
integration, configuration change, restart or deployment occurred.

## November 1, 2026 — 1.22.0 maintenance review; retain custom fork

Reviewed the upstream release delta from
`0e2bfced8440560fa30826286d535f253d979cbf` through
[`79f3942f3ed4978ded7bb76cdd3fbb43c2eec043`](https://github.com/olivierlambert/calrs/commit/79f3942f3ed4978ded7bb76cdd3fbb43c2eec043):
46 commits and 84 changed files. This is a maintenance/portability assessment,
not an approval to install or a complete security audit. Source inspection
covered authentication, booking-window enforcement, event-type copying and
form handling, migration SQL/registration, email formatting, localization
wiring, affected templates, and the dependency delta.

- [#214](https://github.com/olivierlambert/calrs/pull/214) adds optional local
  TOTP MFA and an administrator-controlled enrollment requirement. Password
  authentication creates a short-lived challenge before a session; secrets
  are encrypted, recovery codes hashed, and code consumption transactional.
  Account-wide throttling, session revocation, impersonation restrictions and
  refusal to auto-link an MFA-enrolled local account to OIDC are present in
  source. This review neither enables MFA nor changes account policy.
- [#238](https://github.com/olivierlambert/calrs/pull/238) intersects inclusive
  event-timezone date bounds with the rolling horizon. Slot lists, booking
  submissions, guest reschedules and CLI paths use the shared window;
  existing bookings remain intact. Preserve Cascade's Sunday-first calendar
  while integrating the changed month/week navigation.
- [#311](https://github.com/olivierlambert/calrs/pull/311) overlaps Cascade's
  existing duplication feature. Upstream copies schema-derived event columns
  and seven explicit child tables transactionally, starts disabled, credits
  the copier, and disables copied SMS when the copier lacks that permission.
  Reconcile this implementation with the fork's existing copy-completeness
  guard; do not introduce a second duplicate action.
- [#313](https://github.com/olivierlambert/calrs/issues/313) fixes team slug
  uniqueness and reports rejected writes without dropping submitted fields.
  Avatar failures become visible, group forms retain the saved phone mode,
  and CalDAV/resource feeds normalize bare CR/LF to CRLF.
- Email dates and deadlines are localized, and watcher/claimant notifications
  use the recipient's zone. The new deadline formatter uses `%H:%M`; a port
  must restore Cascade's 12-hour display. Formal German is an optional overlay
  falling back to German, then English. Translation prose was not audited.

Upstream migrations 073–076 add the German setting, a team-slug unique index,
MFA state, and date bounds. All four are registered in `src/db.rs`. Cascade
already uses 073 for booking ICS sequence: renumber these migrations and
rehearse against a production-shaped backup before any upgrade.

**Observed migration constraint:** the 074 repair appends the first eight ID
characters to a duplicate slug without checking that the resulting slug is
free. A disposable SQLite fixture with two team rows named `demo` and a third
named `demo-22222222` fails the unique-index creation when the second row's ID
begins `22222222`. The ordinary two-row fixture passes and preserves the
oldest URL. A later port must handle suffix collisions before applying the
index. This is a synthetic reproduction, not evidence of affected live data.

Verification: all 76 upstream migration scripts applied to empty in-memory
SQLite; the four new registrations and both slug fixtures were checked.
All 13 unchanged `booking_window` tests passed in an isolated harness with
cached dependencies and upstream's unchanged vendored timezone data.
`git diff --check` passed. Full upstream compilation stopped before compiling
the app: `cargo test --offline --locked --no-run` could not find the newly
required `totp-rs` package in the local cache. No dependencies were downloaded
or installed. The manifest adds `totp-rs`; the lockfile also adds its QR/image
and cryptographic dependency graph and updates `zeroize`. MFA, HTTP/browser,
email, provider and fork-integration tests were not run. Disposable source
and test files were removed after the review.

Disposition: preserve the customized fork and recorded `1.20.6-cascade.1`
production baseline. Carry forward the October 26/31 port constraints,
including read-only Microsoft/published-feed handling, shifted migrations,
branding, styled errors and value-free OIDC diagnostics. Reviewed means
assessed for maintenance, not verified for deployment. No application code,
dependencies, services, credentials or production configuration changed.

## October 31, 2026 — calendar discovery and background sync reviewed

Reviewed all five commits and six changed files from
`62521c2b6f6a7e945a82e783b94a190dcdc08652` through
[`0e2bfced8440560fa30826286d535f253d979cbf`](https://github.com/olivierlambert/calrs/commit/0e2bfced8440560fa30826286d535f253d979cbf).

- [#312](https://github.com/olivierlambert/calrs/pull/312) fixes Kerio Connect
  calendar discovery by splitting response elements with attributes and mixed
  namespace prefixes. Tests cover calendar discovery and separating each
  response's properties. This changes the shared CalDAV XML parser, so a later
  port should also validate existing providers; no live provider was contacted.
- [#317](https://github.com/olivierlambert/calrs/pull/317) adds the optional
  `CALRS_SYNC_MIN_AGE` setting to the background loop. Empty/unset or invalid
  values retain the existing zero minimum; positive values are capped at one
  day. Selection counts the latest successful or failed attempt and ignores
  disabled sources. Healthy sources due a daily full resync bypass the minimum
  age; recently failing sources still wait. On-demand five-minute freshness is
  unchanged. Longer configured intervals also delay failure notifications.

There are no dependency, migration, provider-module, template, vendor or
Dockerfile changes in this range. The fork's provider-aware sync and read-only
Microsoft/published-feed exclusions must survive any later integration. Keep
the existing branding, 12-hour display, Sunday-first calendars, shifted
migrations, India timezone and value-free OIDC diagnostics, plus the October 26
port constraints. This review does not change configuration or sync cadence.

Verification: an unmodified archive of the exact upstream revision compiled
with cached dependencies using `cargo test --offline --locked --no-run`.
All 72 focused tests passed: CalDAV 55, sync 14, settings 2 and notification
sync-setting resolution 1. Upstream diff whitespace checks passed. Full-suite,
live-provider, browser and fork-integration behavior were not tested.
The disposable source archive was removed after verification.

Disposition: preserve the customized fork and its recorded
`1.20.6-cascade.1` production baseline. These changes are reviewed, not ported.
No dependency installation, source integration, service restart or deployment
occurred; a production upgrade still requires separate authorization.

## October 26, 2026 — upstream through 1.21.0 reviewed; fork preserved

Reviewed the 41-commit, 43-file upstream delta from
`ac34551880b40b33277f52f6b925d4380c05d38d` through
[`62521c2b6f6a7e945a82e783b94a190dcdc08652`](https://github.com/olivierlambert/calrs/commit/62521c2b6f6a7e945a82e783b94a190dcdc08652).
Runtime code, tests, templates, release notes and translation wiring were
inspected; locale coverage was checked structurally, not linguistically.
The existing fork head `e0a59ed530ae9de6b6a306a918fbebff99c3a663` already
contains upstream 1.20.5/1.20.6: iCloud HEAD-400 fallback, resource-level
PROPFIND status handling, broader propstat stripping and escaped Google
callback errors. The deployment repository's October 25 production record
confirms `1.20.6-cascade.1`; this review did not repeat live verification.
The older port-in-progress section below is historical.

New changes beyond that fork baseline:

- [#302](https://github.com/olivierlambert/calrs/pull/302) keeps a booking
  claimant's calendar copy aligned with reschedules, approvals and deletion.
  A guarded update accepts only confirmed, unclaimed bookings; a fresh push
  checks status again and deletes copies if cancellation won. Claimant
  copies omit the guest phone, never replace the host's stored calendar
  location, skip host-shared collections and leave the Meet owner's event
  alone. Failures of claimant writes are logged without host retry tracking.
  Copies in a formerly selected calendar remain a documented limitation.
- [#295](https://github.com/olivierlambert/calrs/pull/295),
  [#303](https://github.com/olivierlambert/calrs/pull/303) and
  [#306](https://github.com/olivierlambert/calrs/pull/306) add admin favicon
  upload/deletion, reserve both favicon routes from embedding, report upload
  refusals, align browser/server size limits and sandbox legacy SVG logos.
  Uploads require admin authentication and CSRF, use fixed filenames and
  accept raster magic bytes. The upstream fallback is the crab: a Cascade
  port must retain the Cascade mark and matching help text.
- [#260](https://github.com/olivierlambert/calrs/pull/260) and its follow-ups
  localize embed controls, host rescheduling, admin notices, auth/source
  errors and remaining form text. Dynamic HTML arguments are escaped and
  script strings use JSON encoding. Preserve Cascade titles, styled error
  cards, 12-hour time, Sunday-first weeks and exact palettes during a port.

No new migrations, provider-module changes or dependency-version changes
occur in this upstream range; Cargo changes only the application version.
The vendor tree and Dockerfile are unchanged. Preserve the fork's shifted
migration numbering, Microsoft/published-feed read-only guards, canonical
India timezone and value-free OIDC diagnostics. The claimant deletion added
to sync must remain behind the fork's read-only exclusion.

Verification used a disposable archive of the exact upstream revision,
cached dependencies and `cargo test --offline --locked --no-run`.
Focused tests: CalDAV 53/53, branding/uploads 27/27, hosts 9/9, security
46/46, i18n 32/32 and the claimant orphan-deletion check 1/1 passed.
Writeback tests passed 27/28. The remaining upstream test selects local
today plus 12 days, a Saturday on this run, against a Monday-Friday fixture;
the handler correctly rejects the unavailable slot. Changing only that
test date to the existing `far_future_monday()` helper in the disposable
archive made it pass. Carry that fixture correction with any future port.
No production source was changed by the probe. Full suite, browser behavior,
live providers and real claim/cancellation races were not exercised.

Disposition: preserve the current customized fork and production baseline;
reviewed does not mean ported or deployed. No install, restart or deployment
occurred. A separately authorized upgrade must integrate the branding,
localized error-card and sync differences and validate the resulting fork.

## October 25, 2026 — 1.20.6 ported on branch `port-1.20.4`, not deployed

Two merges on branch `port-1.20.4`, the same way `f9c60b5` merged 1.20.0:
`f3e2641b8eb8bca0824c4aa36b43d6cc50616209` merges upstream v1.20.4
(`ac34551880b40b33277f52f6b925d4380c05d38d`) into fork head `f37d45b`, and
`05dbb395ecf52657b2c8b02c8718f6b44eebcf29` merges v1.20.6
(`95017cc171ca84f4fc34a0ec557f6cc349ed65cc`). Upstream main's later claims
work (#302, after 1.20.6) is excluded. Target release `1.20.6-cascade.1`
(coordinator decision; Arthur approved the production upgrade from
`1.20.0-cascade.2`). As before, `Cargo.toml` carries the upstream version
(`1.20.6`) and the `-cascade.N` suffix lives only in the image tag. The
branch is unbuilt, unmerged into `cascade-main` and undeployed.

1.20.5–1.20.6 merged without textual conflicts: CalDAV write-back
verification falls back to PROPFIND on HEAD 400 and reads the 207 status
(#293), propstat parsing accepts any namespace prefix (#296), German
"Powered by" wording, and the Google OAuth callback escapes echoed values
(#299). `src/caldav/mod.rs` equals upstream; the provider trait,
write-back target selection and sync cancellation are unchanged, so the
read-only boundary below still holds. Cascade addition: the callback's
four remaining bare-text failures (provider error, session change, token
exchange, account email) render the styled, auto-escaping error card with
400/502 statuses; a test sends `<script>` as the error parameter and finds
it escaped on that card.

1.20.4 port details follow.

Conflicts and resolutions:

- `src/commands/sync.rs`: the fork's generic provider sync (Graph delta,
  published feeds) keeps its shape and adopts upstream #291's verified,
  source/host/write-calendar-scoped `cancel_orphaned_booking` with
  inconclusive checks retaining the cached row. The fork's delta-tombstone
  path, which still used the removed unscoped `cancel_orphaned_booking_simple`,
  now uses the same check. Read-only sources (`supports_write_back` false:
  Microsoft 365, published feeds, or an unknown type) never look up, verify
  or cancel a booking; their sweeps only update the event cache. A new test
  drives a Graph source with a stale matching write calendar through both
  the tombstone and snapshot paths: booking stays confirmed, zero lookups.
- `src/utils.rs`: `canonical_ical_tzid` removed; upstream's `normalize_tzid`
  via `tzid::resolve` and the CLDR table replace it. `src/windows_zones.rs`
  maps India Standard Time to `Asia/Kolkata` (CLDR says `Asia/Calcutta`).
  Quote removal happens in the parameter parser before mapping; the fork
  test now covers quoted Windows names and India.
- `src/web/availability.rs`: fork's per-member troubleshoot loop kept, with
  upstream's timezone-aware `extract_exdates`.
- `templates/dashboard_sources.html`: Cascade markup, copy and the read-only
  write-calendar guard kept; #281's layout ported as page CSS (wrapping
  details, boxed sync error, two-column 44px action grid and full-width
  1rem picker at 600px and below).
- `src/web/tests/booking.rs`, `src/web/tests/emails.rs`: fork's
  `far_future_monday()` kept over upstream's next-Monday loop.

Excluded: #278's `token_error_excerpt` (raw short non-200 body text in the
error log). The parse-failure line now logs status, a redacted media type
and the value-free body summary; status recording, `client_secret_post` and
the duplicate-`openid` fix are ported. A test captures the real tracing
output for a 401 body containing `client_secret=...` and asserts no body
text appears. Fork follow-through: the published-feed provider uses the
shared TZID resolver, DURATION ends and the new EXDATE signature.

Unchanged and confirmed: vendor tree and Dockerfile identical to v1.20.4
and v1.20.6;
`cloudbuild.yaml` builds the repository root and nothing ignores `vendor/`;
migrations and `src/db.rs` identical to `cascade-main`.

Verification at the 1.20.6 merge commit (RUSTFLAGS `-D warnings`):
fmt and clippy clean; `cargo test` **1306 passed, 0 failed, 1 ignored**;
template balance 44/44; `tools/shots.sh` 68/68; scratch database 73 rows,
second run applied none; binary reports 1.20.6.

Verification at the 1.20.4 merge commit (RUSTFLAGS `-D warnings`, as CI):
`cargo fmt --check` clean; `cargo clippy --profile=test` clean; `cargo test`
**1294 passed, 0 failed, 1 ignored** (`ews_smoke`, needs a live Exchange
server), including all 20 `web::tests::cascade` tests and the 12-hour,
Sunday-first and palette tests. CI's template balance check: 44 templates,
none unbalanced. `tools/shots.sh`: 68/68 captured cleanly; sources page
inspected at mobile and desktop. Scratch-database migration: 73 rows
(`064_microsoft_graph`, `066`-`073` shifted), second run applied none.
Not run: Docker or Cloud Build image build, production-backup migration
rehearsal, live Exchange/Graph/Google/OIDC checks, deployment. A later full
sync is needed to repair cached events that lacked DTEND.

## October 25, 2026 — 1.20.2–1.20.4 reviewed, not ported

Reviewed all 33 commits and the complete 22-file delta from
`95e151a5bcdaf117c9d2d2e50cc3ef68ea1c9bb2` through
`ac34551880b40b33277f52f6b925d4380c05d38d`. The latest published release is
[1.20.4](https://github.com/olivierlambert/calrs/releases/tag/v1.20.4),
published October 25 at 10:21 UTC. Sources are the fetched immutable Git
objects, release metadata and checks on that revision.

- [#284](https://github.com/olivierlambert/calrs/pull/284) replaces property
  splitting with a quote-aware parser, handles explicit `VALUE=DATE-TIME`,
  resolves Windows/vendor/display/custom VTIMEZONE names, and converts UTC
  or differently zoned recurrence exceptions into the event's timezone.
  Per-resource memoization avoids repeating custom-zone matching. The global
  match cache clears at 256 entries. Unknown zones still degrade to floating;
  fixed-offset display-name fallback supports only whole hours and cannot
  reproduce DST. VTIMEZONE matching samples the event's start year, rather
  than implementing arbitrary custom timezone rules indefinitely.
- [#282](https://github.com/olivierlambert/calrs/pull/282) derives missing
  DTEND from DURATION for calendar sources and shared feeds. Calendar days
  preserve wall time, elapsed hours cross DST, a UTC start ignores adjacent
  TZID for duration arithmetic, and all-day events without an end last one
  day. A later upgrade needs a full sync to repair already cached events.
- [#291](https://github.com/olivierlambert/calrs/pull/291) refuses incomplete
  EWS snapshots, recursively splits truncated/find-limit windows, deduplicates
  overlapping results, and errors at the minimum window instead of treating
  missing rows as deletions. UID searches cover the full sync horizon.
  Orphan cancellation checks source, host and write-calendar ownership and
  confirms absence with the provider; inconclusive checks retain the cached
  event for retry. Confirmed cancellations use the existing email path.
  Meetings with known UTC ends in the past stay confirmed; legacy wall-clock
  rows retain the previous behavior. No live Exchange behavior was tested.
- [#278](https://github.com/olivierlambert/calrs/pull/278) records token
  endpoint status, honors providers offering only `client_secret_post`, and
  removes duplicate `openid` scope. Its new `token_error_excerpt` also logs
  any short, non-JSON, non-control-character body with a known non-200 status.
  A disposable test of that exact function proved a synthetic 401 body
  containing `client_secret=SYNTHETIC_REVIEW_SENTINEL` is returned verbatim.
  **Do not port the raw refusal-body logging.** Status and redacted shape
  diagnostics can be retained; an error HTTP status does not prove a body
  contains no credentials. No real credential or production log was used.
- [#281](https://github.com/olivierlambert/calrs/pull/281) wraps source-page
  details/actions on narrow screens. Preserve Cascade branding and the
  Microsoft read-only write-calendar guard when porting this template.
  [#288](https://github.com/olivierlambert/calrs/pull/288) changes French
  email subject nouns and assertions. Two weekday-sensitive booking tests
  now select the next Monday; Cascade already carries that test correction.

The 142-entry upstream Windows mapping covers all 25 existing Cascade
entries; the sole spelling change is India from `Asia/Kolkata` to
`Asia/Calcutta`. Preserve the existing canonical spelling when reconciling
that helper. No migrations, migration registrations, provider permission
changes, dependency-version changes (apart from the application version),
Dockerfile or vendor-data changes occur in this delta. The previously
reviewed vendored IANA 2026b correction is now in release 1.20.2.

Verification: **103 disposable offline Rust tests passed** against the exact
upstream utils, timezone, Windows-map and recurrence modules with its vendored
chrono-tz, plus the synthetic refusal-logging probe. Scratch files were removed.
Upstream Format, Templates, Coverage, and Clippy + Tests were successful;
two image-build checks were still running when inspected. Diff whitespace
checks passed. No integrated Cascade build, database/provider test, browser
check, live sync or deployment ran in this review.

Disposition: preserve documented production `1.20.0-cascade.2` and every
Cascade customization. Carry the reviewed fixes into a separately authorized
upgrade, excluding raw refusal-body logging and retaining the canonical
Windows mapping, 12-hour display, Sunday-first weeks, palettes, branding,
read-only Microsoft behavior, and fork-only booking features. No source was
ported, dependency installed, service restarted or production state changed.

## October 24, 2026 — quoted TZID and tzdata fixes reviewed, not ported

Reviewed the complete four-commit upstream range after
`9bb1e86c6a345a5dbd75f7fb780c3fd59f62d062` through
`95e151a5bcdaf117c9d2d2e50cc3ef68ea1c9bb2`, covering
[PR #280](https://github.com/olivierlambert/calrs/pull/280) and
[PR #286](https://github.com/olivierlambert/calrs/pull/286).
Latest published release remains 1.20.1; these fixes are unreleased.

The ICS reader strips surrounding quotes from a TZID parameter before using
the timezone. During a later port, retain Cascade's `canonical_ical_tzid`
Windows-to-IANA mapping and apply the quote removal before that mapping;
upstream's unchanged return path does not contain this fork customization.

The timezone fix vendors chrono-tz 0.8.6 with IANA 2026b data in rearguard
form, selects it through Cargo's local patch, and copies the vendor directory
before Docker's dependency build. The crate version and API stay unchanged.
The vendor build script adds a data-change rebuild trigger; its library adds
an allowance for deprecated chrono calls. No migrations, migration registration,
application-version bump or runtime configuration changes occur in this range.

Independent comparison found all 13 non-data vendor files identical to the
locally cached crates.io 0.8.6 package except those two documented changes.
All 12 timezone files exactly match the official
[IANA 2026b archive](https://data.iana.org/time-zones/releases/tzdata2026b.tar.gz),
with the nine zone files regenerated by that archive's own rearguard script.
Rearguard avoids literal `%z` abbreviations in the older parser. The vendored
`tz/version` says 2026b; its NEWS-derived library constant reports 2026a.

Four disposable offline Rust checks using the exact upstream parsing functions
and vendored crate passed: quoted/unquoted and UTC/floating/all-day/exact-field
parsing, folded quoted TZID, Vancouver offsets across the 2026 change with a
Los Angeles control, and Dubai's numeric abbreviation. Vancouver remains -07
in November 2026 and January 2027; the stock 2024a data would fall back to -08.
This validates the isolated changes, not the integrated Cascade application.
Upstream Format, Templates, Clippy + Tests and Coverage checks were successful
when inspected. No full Rust suite, Docker build, browser/provider check,
production timezone inventory or live verification ran in this review.

Disposition: preserve production `1.20.0-cascade.2` and every Cascade
customization. Carry these fixes and the previously reviewed 1.20.1 fixes
into a separately authorized upgrade; include the timezone correction before
November 1 if Vancouver scheduling is used. Keep the vendored-data refresh
and eventual patch-removal instructions with that port. No source was ported,
dependency installed, service restarted, migration applied or deployment made.

## October 22, 2026 — 1.20.0-cascade.2 deployed (event type duplication)

Production runs `1.20.0-cascade.2`, built from `cascade-main` at
`6848f9538b1d2e04b226e5222f0b04db3dda838d` (fork-only feature on top of the
1.20.0 baseline; upstream 1.20.1 still reviewed, not ported) and pinned to
digest `sha256:50cb4fa2d22b2294bc4391eef3dae425d369b3a0e4b25cbf99d605b7201ffa4b`.
Cloud Build `47c8336e-5c40-4c80-9dcf-5848cb5c4fd5` succeeded; its source
archive matched the commit (only `.gitignore` and two empty untracked
directories differ, as before). Fork CI passed on the release commit.

The release adds **Duplicate** to each event type's dashboard menu (upstream
issue #235 has no implementation). It uses the edit routes' permissions and
CSRF, copies every `event_types` column and settings table, leaves bookings
and invite links, and starts the copy disabled with a `-copy` slug. It also
moves two guest-phone tests off weekend dates. No migration (still 73 rows).

Authorization: Arthur's Discord request of October 22, 2026 ("add a copy
event type feature so i can do this going forward"), relayed by the
coordinating session, following the August 26 fork-patch precedent. The
deploy tooling requires no Workflow Runtime approval and none was created.
Pre-deploy backup:
`gs://cascade-calendar-backups-cascade-calendar-prod/cascade-calendar-20261022T205203Z.tar.gz`
(checksums and integrity verified). Live proof is in the deployment
repository's `memory/topics/calrs-upstream-review.md`.

## October 21, 2026 — 1.20.1 reviewed, not ported

Reviewed the complete five-commit range after
`5cb4fac26c1bcaf7fa447f965d848188b22c882e` through
`9bb1e86c6a345a5dbd75f7fb780c3fd59f62d062`, including
[PR #276](https://github.com/olivierlambert/calrs/pull/276) and
[the 1.20.1 release](https://github.com/olivierlambert/calrs/releases/tag/v1.20.1).
The release metadata dates publication to October 20, 2026.

The booking form's Back to times link now preserves an invitation token,
including when embed parameters precede it. Existing public-page handlers
supply that token; this changes navigation, not invitation validation.
Reset to my default now returns the authenticated user's profile timezone
with their availability. The form selects it, adding an option for a retained
alias when necessary, and emits a change event. An empty profile schedule
still leaves the form unchanged.

The complete delta changes eight files. Cargo changes only the application
version; no dependency, migration, migration registration or configuration
changes are present. Upstream adds route tests for the timezone response and
both embedded and ordinary invitation back links. Those tests were reviewed,
not run. A disposable Node check of the actual added timezone-selection code
passed five cases: existing zone, missing alias option, unchanged zone,
missing timezone and absent selector. No Rust build, browser test, provider
check or production check was performed.

Disposition: retain the documented `1.20.0-cascade.1` production baseline and
all fork customizations. Include these two fixes in the next separately
authorized upgrade, preserving the customized booking template and event-type
form. This source review authorizes no port, build, migration or deployment.
The assistant maintenance record pins the exact reviewed revision above.

## October 18, 2026 — 1.20.0 ported and deployed

`cascade-main` merged upstream v1.20.0 at `1f8229d` and production runs
`1.20.0-cascade.1` (digest `sha256:5647c24d...2ea573`) from that revision,
approved by Arthur (approval `66ea467f05dc46808e048ec7843b9db2`). Upstream
065-072 are registered as 066-073. Dropped as absorbed: `618cd30`
(async-trait) and the duplicate part of `9c07eba`. Fork web/email work lives in
upstream's split modules; fork-only web tests are in `src/web/tests/cascade.rs`.
Upstream's refusal pages use the styled error card with real status codes.
Eight machine-written email-footer translations are unreviewed. Full proof and
live verification are in the deployment repository's
`memory/topics/calrs-upstream-review.md`. Next upstream review starts after
`5cb4fac`.


### Archived deployment verification receipt (saved October 22, 2026)

The supplied archive corroborates the completed 1.20.0 upgrade above. The
port's tests reportedly passed. Rehearsal against a production-backup copy
applied exactly eight new migrations, preserved all bookings, passed database
integrity checks, and made a second run a no-op. No pending bookings existed
in that copy, so the reviewed old-pending-reschedule backfill risk was absent
from this dataset. A fresh pre-deployment backup was verified against the
rehearsal copy before approval was bound to the exact built image.

The deployment report says all three services were healthy and production
matched the image built from the reviewed source. All nine bookings remained
unchanged after the eight migrations, with a clean database check. Live checks
preserved Sunday-first weeks, forced 12-hour display without a 24-hour option,
and the exact pre-upgrade Cascade colors. A bad link returned the styled error
page; Google and login callback routes responded; a real Teams meeting was
created and cleaned up. Service logs showed no errors. Invite titles and UTC
webhook times were also reported retained during the port.

Source: supplied historical archive, saved October 22. These are reported
results, not checks rerun by this memory job. This receipt supplements the
October 18 deployment; the later 1.20.1 review remains reviewed/not ported.

## October 18, 2026 — 1.20.0 reviewed, not ported

Reviewed `c3ac84a4ab36dd0db6fa01c4c9eb86fa38a96663` through
`5cb4fac26c1bcaf7fa447f965d848188b22c882e`, the exact head of
[upstream 1.20.0](https://github.com/olivierlambert/calrs/releases/tag/v1.20.0),
including PRs [#268](https://github.com/olivierlambert/calrs/pull/268),
[#270](https://github.com/olivierlambert/calrs/pull/270),
[#271](https://github.com/olivierlambert/calrs/pull/271) and
[#272](https://github.com/olivierlambert/calrs/pull/272).

The booking changes centralize guest input for write-back retries, Meet and
pending notices. Additional attendees receive reschedule updates and
cancellations after a booking was first confirmed. Approval distinguishes a
reschedule from a new request, sends matching email/SMS wording, and avoids a
second watcher offer. Calendar invites carry an increasing sequence, escape
backslashes and fold at 75 octets; readers unfold calendar data. Guest email
headlines now escape host-supplied text. Host-only phone/resource information
and cancellation reasons stay out of attendee email bodies.

All timezone pickers share grouped IANA choices, retain saved/detected aliases,
and preserve an unchanged stored zone. Editing an event type that follows its
owner keeps that inheritance. Slot views add a localized clock-change note.
The template change touches the fork's customized slot page: preserve forced
12-hour rendering, Sunday-first weeks and exact themes during any later port.

Migration 071 adds first-confirmation timestamps and insert/update triggers.
Its backfill recognizes confirmed rows and pending rows with prior-confirmation
evidence. An old pending reschedule without that evidence remains unmarked:
approval may resend the original attendee invitation, and decline/expiry/cancel
may omit withdrawal of an old invitation. Migration 072 adds sequence zero to
existing bookings; reschedules and confirmed cancellations advance it.
Both migrations are registered in `src/db.rs`. Cargo changes only the application
version; dependency declarations and dependency lock entries do not change.

OIDC parse diagnostics add bounded reason masking and response-shape summaries.
Source review found deliberate exceptions: short literals remain readable and
selected JOSE header values are logged. Treat this as diagnostic behavior to
review against the actual identity provider during an upgrade, not proof that
every possible personal value is redacted. The EWS orphan-cancellation helper
still only updates status/sequence and sends no cancellation; do not infer that
the new attendee notification coverage includes that path.

Disposition: retain production `1.18.0-cascade.2` (Oct 15; `82cff5e2`) and all custom work. Target 1.20.0 at the
next separately authorized upgrade, carrying forward October 11–13 constraints.
Renumber upstream migrations 065–072 after Cascade's existing 065, registering
the resulting 066–073 entries together. Rehearse the backfill and restore path
using a database backup; rollback requires restoring that backup with the old
binary. Preserve the Microsoft read-only boundary and implement its required
`event_exists`; retain explicit UTC Teams payloads, invitation titles and branding.

Evidence: reviewed the release/changelog, source inventory, booking notification
call sites, calendar serializers/readers, timezone handlers/templates, OIDC
diagnostics and added regression assertions. A disposable in-memory SQLite
check passed the eight-row backfill fixture, confirmation insert/update triggers,
nine sequence defaults and registration checks. No Rust compilation, upstream
test-suite run, browser/provider delivery, port, image build, production database
migration or deployment was performed. The September 28 deployment remains the
last verified production baseline in this record. Correction: the
October 15 `1.18.0-cascade.2` deployment is the current baseline (deployment
repository record). The October 18 weekly review found the upgrade warranted
and opened pending approval `66ea467f05dc46808e048ec7843b9db2`.

## October 13, 2026 — post-1.19.0 guest-detail fixes reviewed

Reviewed `e75b8d1cceca28a1baf57c2b32ed9481c6e75e26` through
`c3ac84a4ab36dd0db6fa01c4c9eb86fa38a96663`, the five-commit range merged
in [upstream PR #262](https://github.com/olivierlambert/calrs/pull/262)
for [issue #261](https://github.com/olivierlambert/calrs/issues/261).

Approval through the dashboard or emailed token, confirmed rescheduling,
claims and reminders now reload guest notes and collected phone numbers
from the booking. Host confirmation/reminder emails include those details.
Approval and confirmed rescheduling also retain additional attendees.
Google Meet's booking-details query carries the collected phone and host
language into the host calendar copy.

The calendar-copy boundary is explicit: the guest phone appears only in
the host's CalDAV copy, not email ICS attachments or the claimant's copy.
Shared resource calendars omit both guest notes and phone numbers.
Phone display follows the event type's current phone-collection mode;
stored numbers are hidden if collection has since been switched off.

Disposition: retain the production-aligned `1.18.0-cascade.1` custom fork.
Carry these fixes into the next separately authorized upgrade with the
October 12 module-split and migration constraints. This range changes
only ten Rust source/test files; it changes no version, dependency,
migration, template, or Cascade customization. No code was ported or
deployed, and no upstream compile/runtime test or clean-apply result is
claimed. Review covered the complete delta and its email, ICS, approval
and attendee regression tests. The added tests do not exercise live
Google Meet, claimant, resource-calendar or reminder delivery.

## October 12, 2026 — 1.19.0 reviewed, not ported

Reviewed `c7d627c2c45ada6f1521db236b0928cc6cd61a71` through
`e75b8d1cceca28a1baf57c2b32ed9481c6e75e26` (PRs #254–#259).
[Upstream 1.19.0](https://github.com/olivierlambert/calrs/releases/tag/v1.19.0)
was published October 11. The release gathers the previously reviewed
pending-slot holds, guest language/sender changes, calendar sync/write-back
tracking and stable organizers, plus the changes below.

The new delta splits `src/web/mod.rs` and `src/email.rs` into area modules
and moves their tests into matching directories. The architecture map now
names the owners. Log targets follow those module names; prefix filters
still match, but exact-target consumers need review during an upgrade.

Three new fixes affect the fork's existing behavior:

- Booking POST and guest reschedule recompute offered slots, rejecting
  blocked dates, out-of-hours times, off-grid times and violations of
  first-slot-only. Personal, legacy, team and dynamic-group routes share
  the slot-page computation. Added tests cover those routes, overrides,
  guest timezones and rescheduling.
- Demote, disable and delete atomically retain an enabled administrator.
  Disabled administrators do not satisfy the guard; CLI and web paths
  share it. Added coverage includes concurrent changes against SQLite WAL.
- Personal/team event-type create/edit validates titles, durations,
  nonnegative numeric fields and slugs on the server, preserving submitted
  values on rejection. Nine locales carry the new messages. The email
  source guard also checks every sender call, including attendee copies.

Disposition: keep the production-aligned custom fork at
`1.18.0-cascade.1`; do not force-sync it or deploy from this hygiene review.
The next separately authorized upgrade should target 1.19.0 and include
these fixes. Carry the October 11 constraints forward: renumber upstream
migrations 065–070 after Cascade's `065_booking_time_version`, implement
Microsoft `event_exists` while retaining read-only write-back, rehearse
the organizer/failure migrations, and preserve UTC Teams payloads,
Sunday-first slots and exact themes. The module split adds a porting step:
place each fork-only web/email change in its new owning module, including
forced 12-hour formatting and branding; do not lose it with the old files.

Source review covered the commit inventory, release metadata/changelog,
module map, booking validation helpers and call sites, atomic admin SQL,
event-type validation and added regression coverage. `src/db.rs` and
`migrations/` have no changes in this new range; Cargo's only delta is the
application version. No port, compile, runtime test, image build, migration
rehearsal or production approval is claimed. The September 28 production
baseline remains the last verified deployment.

## October 11, 2026 — unreleased upstream reviewed

Reviewed `89662d949ebb74b46db64edca6009d89616b6cb3` through
`c7d627c2c45ada6f1521db236b0928cc6cd61a71`, covering contributor merges and
PRs #247–#253. Upstream Cargo version remains 1.18.0; these changes appear
under Unreleased, not in a new production release. No code was ported,
compiled, deployed, or production-approved in this review. Production remains
the September 28 baseline below.

The delta adds CalDAV CDATA/entity parsing fixes, EWS UID fallback/window
splitting, authenticated booking prefill, guest sender/Reply-To identity,
source-sync and write-back failure tracking/retries, stable collective booking
organizers, captcha configuration fixes, and translations. Source review
covered the change inventory, changelog, migration registrations, provider
contract, retry path and fork constraints; it does not prove runtime
compatibility or cherry-pick cleanliness.

Next-release porting constraints:

- Renumber upstream migrations 065–070 after Cascade's existing
  `065_booking_time_version`. Register every renamed migration in `src/db.rs`.
- New `CalendarProvider::event_exists` requires a Cascade Microsoft-provider
  implementation while retaining the read-only write-back boundary.
- Keep Sunday-first slot/week calculations, forced 12-hour display, exact
  themes and explicit UTC Teams payloads.
- Rehearse the new write-back/source failure columns and organizer migration.
  Upstream migration 070 deliberately does not backfill existing bookings;
  new collective bookings freeze organizer identity and older ones retain
  roster-derived behavior.
- Retain the prior pending-hold/public-language migration review and drop the
  fork's async-trait lockfile bump once upstream absorbs that dependency.

The assistant hygiene policy records this reviewed head. Later upstream
movement is another review request, not permission to force-sync production.

## September 28, 2026 — 1.18.0 production baseline

Production now runs `1.18.0-cascade.1`, built from exact fork revision
`d4c55994eec7df187d69132398937cc1ae8bdf3c` (the port merged into `cascade-main`
by fast-forward and pushed), pinned to immutable Artifact Registry digest
`sha256:2d9e45364e0ce4fec937231d87c83153d2aeae7b797676f005fff1a723485b07`.
Cloud Build `fc8ba077-9836-4309-91c7-7f327fb4e8b6` succeeded, and its
generation-pinned source archive matched all 296 tracked files exactly (the
only differences were gcloud's documented default exclusion of `.git`/`.gitignore`
and two pre-existing empty untracked local directories with no files).

Migration rehearsal against a copy of the live database confirmed the
64→65 sequence — `064_microsoft_graph` (the legacy upstream `062_microsoft_graph`
adopted under that name, no ALTER replay) and `065_booking_time_version` — with
no `062_microsoft_graph` row, the three `microsoft_oauth2_*` columns present
exactly once, existing bookings' `start_at`/`end_at` unchanged (hash-verified),
all existing bookings staying at `time_version=0`, a clean `PRAGMA
integrity_check`, and an idempotent second run.

Production approval `288310edb3cb49fa9da2a2f4aa9f5dcd` was approved, bound to
the digest above, source `d4c55994`, and pre-deploy backup
`gs://cascade-calendar-backups-cascade-calendar-prod/cascade-calendar-20260928T035755Z.tar.gz`.
Deployed via the documented `ops/install-host.sh` restart path. Live
verification passed: migrations table at 65 with both new rows on the live
database, booking count and integrity unchanged, no errors in any container
log since restart, public slots pages render Sunday-first calendars, 12-hour
slot formatting, and the exact Cascade Ocean/Coral tokens in both light and
dark media queries, a bad URL returns the styled Cascade error page, the OIDC
and Google calendar-source callback routes are reachable, the Teams bridge
health check returns ok, and `ops/smoke-test-teams.py` run inside the live
`teams-bridge` container reported "Teams meeting creation and cleanup
succeeded."

## September 27, 2026 — weekly review

[Full review and all 43 fork-only commit dispositions](../recent/2026-09-27-upstream-review.md). Upstream remains at the reviewed 1.18.0 revision. An update is warranted for UTC booking correctness, but needs conflict resolution, migration rehearsal, artifact verification and human production approval. The pinned 1.17.1 artifact and all 285 packaged source files were reverified. Production was unchanged.

## September 25, 2026 — upstream 1.18.0 reviewed, not ported

Upstream `main` reached `fd9c2593502b4288934ddcab55279e4134b169f6`
with the 1.18.0 release. Since the prior reviewed revision `d1b458e02b`,
the release added UTC storage for new bookings, Google Meet auto-links,
settings fixes, and a personal-booking trailing-slash redirect. The UTC change
touches booking creation, rescheduling, reminders, cancellation, email/ICS,
frequency limits, and the dashboard. Existing booking timestamps remain in
their legacy form. Upstream's release notes require a pre-upgrade database
backup: after a new UTC booking is created, rolling back also requires
restoring the old database.

Upstream registers `064_booking_time_version`. Cascade already registers
`064_microsoft_graph`, including adoption of the older upstream migration
name, so the release cannot be ported as an unchanged migration sequence.
The booking-time change also needs compatibility testing against Cascade's
Microsoft read-only behavior and its 12-hour and Sunday-first presentation.
No code was ported, built, deployed, or approved during this hygiene review.
`cascade-main` and production remain on the pinned 1.17.1 line. A separate
upgrade must resolve the migration sequence, test the changed booking paths,
rehearse backup and rollback, and pass the existing production-approval gate.

## Archived follow-up saved September 12, 2026

The read-only review reported upstream `olivierlambert/calrs` main at
`d1b458e02b5dff7de231c0971e448984a6bf0f69`, compared with the September 6
watermark `70f25ac0b1cdecb7169f6d20cd507cea33e18a8d`.

The reported **12-commit range** is Google Meet auto-links, **PR #182 / issue
#45 phase 3**, including its feature branch, review fixes, and merge commit:

- A feature commit adds `src/google_meet.rs` (reported about 2,100 lines) and wiring.
- Four review/bugfix commits cover times/persistence/authentication, write-back
  href, reschedule PATCH retry with host-email fallback, and a workaround for
  sqlx's 16-column tuple limit introduced by the feature.
- OAuth hardening adds a **10-second reqwest timeout** to the Google token endpoint.
- Two i18n commits begin the next item in the visible report; the remainder is
  truncated, so the full 12-commit inventory cannot be reconstructed here.

This supersedes the old statement that PR #182 remained open **upstream**; it
is not evidence that Cascade has ported or deployed the feature. The visible
slice supplies no final compatibility verdict, new cherry-pick/compile/test
proof, new release status, deployment, or production approval. Do not transfer
the September 6 three-settings-fix validation to this Google Meet range. The
last confirmed production baseline is still `1.17.1-cascade.1`; the existing
release/production-approval gate remains. The original research was explicitly
read-only. This memory entry does not advance a review watermark in runtime
configuration or perform any code change.

## Sep 6, 2026

Upstream review watermark moved to `70f25ac0b1cdecb7169f6d20cd507cea33e18a8d`
(`upstream/main`). Since the previously reviewed `0f0a0d31`, upstream added
three unreleased post-1.17.1 fixes, all confined to `src/web/mod.rs` settings
handling: PR #205 confirms a dashboard language change in the newly saved
language (#204), and PR #207 keeps submitted values on a rejected settings
field (#206) and makes the avatar preview follow the edited name.

Not ported. `cascade-main` tracks the pinned production release, and these
commits are unreleased upstream `main`; they arrive with the next upstream
release under the normal production-approval gate. They were verified to apply
cleanly: all three cherry-pick onto `cascade-main` with no conflict, and
`cargo fmt --check` plus `cargo check --all-targets` pass with them applied.
The scratch branch used for that check was deleted.

None of the three touches a Cascade customization. Forced 12-hour display,
Sunday-first weeks, the exact light/dark palettes, branding, and the Microsoft
read-only guard live in other regions of `src/web/mod.rs` and in templates;
the fork has no changes in `settings_page`, `settings_render`, or
`settings_save`. Production remains `1.17.1-cascade.1`.

## Aug 30, 2026

Production runs `1.17.1-cascade.1`, built from exact Cascade fork revision
`d7f9e1a9f4a213825341b199613972ea92d9fd38` and pinned to immutable Artifact
Registry digest
`sha256:b26907b66609f11bb0ceeb1dafd4a244f191d40b030037b4b7835af70ab5ab19`.
Cloud Build `207b20c1-76ff-4c45-acdb-6abb8f18f2ca` succeeded, and its source
archive matched all 285 files in the reviewed checkout. The fork later advanced
to `1ed7169` for upstream translation-documentation corrections only; that
revision is not the built production source.

Upstream 1.17.1 was released during the work. It localizes booking error pages
and fixes five unstyled guest errors without database migrations or
configuration changes. The post-tag upstream change at review watermark
`0f0a0d3159928319747b8a5553bdd757124b4181` only removes stale Weblate
documentation and was ported to the fork.

The final suite reported 943 passed and 1 ignored; lint and format checks
passed; and all 68 visual captures passed. Live verification covered French
error localization, exact Cascade light/dark palettes, Sunday-first month/week
views, forced 12-hour display, OIDC and Google route reachability, service
health, migration metadata, and Teams meeting create/delete. The legacy
`062_microsoft_graph` adoption as `064_microsoft_graph` remains verified by the
production-backup rehearsal.

Exact 1.17.1 production approval `3833b88e239d4813822068618df1bedc` was
approved. The prior 1.17.0 approvals remain audit history, not the current
production baseline. The latest pre-deploy backup is
`gs://cascade-calendar-backups-cascade-calendar-prod/cascade-calendar-20260830T134757Z.tar.gz`.
Issue #121 and PR #143 are fixed. Issues #161, #162, and #194 and PR #182
remain open.

## October 12, 2026 — archived maintenance closeout receipt

The daily-hygiene final report says the **1.19.0 source review and maintenance records were committed and pushed**. It explicitly left production unchanged. This corroborates the reviewed/not-ported disposition at the top of this topic; it supplies no additional compile, runtime, image-build, migration-rehearsal or deployment proof. Fleet audit totals and Drawbridge's 79 tests belong to the hygiene report, not Cal.rs test coverage.

Source: supplied October 11–12 historical archive, saved October 12, 2026. This memory save did not repeat the operational work or verify live product, mailbox, runtime or deployment state.

## October 18, 2026 — archived daily-hygiene closeout

The hygiene closeout corroborates the **1.20.0 reviewed/not-ported** disposition above: booking-email fixes, timezone picker changes and two migrations reviewed; in-memory migration checks passed, including the old pending-booking case with no prior-confirmation evidence. Review and maintenance records were reportedly committed/pushed. **No upgrade was deployed.** This adds no Rust compile, upstream suite, provider delivery, backup-rehearsal or production-migration proof beyond the owning review's explicitly recorded evidence. Preserve `1.18.0-cascade.1` and the separate production-upgrade authorization requirement.

Source: supplied October 17–18 historical archive. This records reported work; the memory save did not repeat the audit, alter runtime settings, or verify deployment.
