# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Firm
book-firm-placeholder = Acme & Co.
event-types-duplicate-failed-title = Could not duplicate
troubleshoot-empty-team-only = No personal or collective event types found. Round-robin event types are not listed yet.
error-title-not-found = Not found
error-title-too-many-attempts = Too many attempts
email-footer-note = Automated scheduling notification. Manage your bookings from your Cascade dashboard.
email-detail-firm = Firm:
admin-favicon-help = Shown in browser tabs and bookmarks. Recommended: a square PNG of at least 32×32 pixels, max 512 KB. Without one, the Cascade mark is shown.
source-form-subtitle-add = Connect a calendar so Cascade can check your availability when guests book meetings.
source-form-backend-published = Published calendar (ICS)
source-form-help-published = <strong>Published calendar or free/busy feed</strong>: paste a direct HTTPS ICS URL, a <code>webcal://</code> URL, or an Outlook "Add subscription" link.<br> Cascade encrypts the URL, uses it only to check availability, and never writes to the calendar. Anyone with the original URL can read the feed, so treat it like a password.
source-form-help-published-keep = Leave empty to keep current feed
source-form-url-published = Published ICS URL
sources-read-only-notice = Read-only. Cascade uses this calendar to check availability and never writes bookings to it.
microsoft-calendar-help = Connect your work, school or personal Microsoft account. Cascade only reads your calendars to check availability and never writes to them. The account can differ from the one you sign in to Cascade with.
conflict-calendars-intro = Choose which of your calendars decide when you are available for { $event } ({ $team }).
conflict-calendars-hint = Only your own choices change here. With none selected, all of your calendars marked busy are checked.
conflict-calendars-saved = Your conflict calendars were saved.
conflict-calendars-empty = You have no synced calendars. Add or update a calendar source first.
etf-conflict-calendars-team-help = These choices apply only to your availability. Every team member chooses their own conflict calendars.
troubleshoot-legend-working-hours = Member working hours
troubleshoot-member-outside-hours = { $name } outside working hours
troubleshoot-no-active-members = This event type has no active team members.
form-error-published-fields = Enter a display name and the published calendar URL.
form-error-published-check = The feed could not be read: { $error }. Check that this is the ICS subscription link.
microsoft-admin-help = Register a Web application with this exact redirect URI. Request delegated Calendars.Read, User.Read and offline_access permissions (not application permissions). Each user connects their own account. No implicit grant or public-client flow is needed.
microsoft-error-consent = Microsoft authorization was not completed. Start again and consent to calendar read, profile and offline access.
troubleshoot-member-unavailable = { $name } unavailable
error-title-not-allowed = Not allowed
event-types-duplicate-failed = The event type could not be copied. Nothing was changed. Try again.
google-error-heading = Google calendar not connected
form-error-published-name = Display name is required.
source-published-private-link = Private published feed
overview-avail-banner-body = Your default working hours have been set to Mon–Fri, 9:00 AM – 5:00 PM. These are used when others include you in dynamic group meetings.
