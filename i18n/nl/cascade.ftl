# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Kantoor
book-firm-placeholder = De Vries & Partners
event-types-duplicate-failed-title = Dupliceren mislukt
troubleshoot-empty-team-only = Geen persoonlijke of collectieve afspraaktypes gevonden. Round-robin-teamafspraaktypes worden hier niet ondersteund.
error-title-not-found = Niet gevonden
error-title-too-many-attempts = Te veel pogingen
email-footer-note = Automatische planningsmelding. Beheer je boekingen vanuit je Cascade-dashboard.
email-detail-firm = Kantoor:
admin-favicon-help = Verschijnt in browsertabbladen en bladwijzers. Aanbevolen: een vierkante PNG van minstens 32×32 pixels, max. 512 KB. Zonder eigen favicon wordt het Cascade-logo getoond.
source-form-subtitle-add = Koppel een agenda zodat Cascade je beschikbaarheid kan controleren wanneer gasten een afspraak boeken.
source-form-backend-published = Gepubliceerde agenda (ICS)
source-form-help-published = <strong>Gepubliceerde agenda of vrij/bezet-feed</strong>: plak een directe HTTPS-ICS-URL, een <code>webcal://</code>-URL of een Outlook-abonnementslink.<br> Cascade versleutelt de URL, gebruikt die alleen om je beschikbaarheid te controleren en schrijft nooit in de agenda. Iedereen met de oorspronkelijke URL kan de feed lezen: behandel die als een wachtwoord.
source-form-help-published-keep = Laat leeg om de huidige feed te behouden
source-form-url-published = Gepubliceerde ICS-URL
sources-read-only-notice = Alleen-lezen. Cascade gebruikt deze agenda om je beschikbaarheid te controleren en schrijft er nooit boekingen in.
microsoft-calendar-help = Verbind je zakelijke, school- of persoonlijke Microsoft-account. Cascade leest je agenda's alleen om je beschikbaarheid te controleren en schrijft er nooit in. Het account mag verschillen van het account waarmee je bij Cascade inlogt.
conflict-calendars-intro = Kies welke van je agenda's bepalen wanneer je beschikbaar bent voor { $event } ({ $team }).
conflict-calendars-hint = Hier wijzig je alleen je eigen keuzes. Als je niets selecteert, worden al je agenda's gecontroleerd die als bezet zijn gemarkeerd.
conflict-calendars-saved = Je agenda's voor conflicten zijn opgeslagen.
conflict-calendars-empty = Je hebt geen gesynchroniseerde agenda's. Voeg eerst een agendabron toe of werk er een bij.
etf-conflict-calendars-team-help = Deze keuzes gelden alleen voor jouw beschikbaarheid. Elk teamlid kiest zijn eigen agenda's.
troubleshoot-legend-working-hours = Werktijden van leden
troubleshoot-member-outside-hours = { $name } is buiten werktijd
troubleshoot-no-active-members = Dit afspraaktype heeft geen actieve teamleden.
form-error-published-fields = Vul een weergavenaam en de URL van de gepubliceerde agenda in.
form-error-published-check = De feed kon niet worden gelezen: { $error }. Controleer of dit de ICS-abonnementslink is.
microsoft-admin-help = Registreer een webtoepassing met precies deze omleidings-URI. Vraag gedelegeerde machtigingen Calendars.Read, User.Read en offline_access, geen toepassingsmachtigingen. Elke gebruiker verbindt zijn eigen account. Impliciete verlening en openbare-clientstromen zijn niet nodig.
microsoft-error-consent = De Microsoft-autorisatie is niet voltooid. Begin opnieuw en geef toestemming voor het lezen van de agenda, profieltoegang en offlinetoegang.
troubleshoot-member-unavailable = { $name } niet beschikbaar
error-title-not-allowed = Niet toegestaan
event-types-duplicate-failed = Het afspraaktype kon niet worden gedupliceerd. Er is niets gewijzigd. Probeer het opnieuw.
google-error-heading = Google-agenda niet gekoppeld
form-error-published-name = De weergavenaam is verplicht.
source-published-private-link = Privé gepubliceerde feed
overview-avail-banner-body = Je standaardwerktijden zijn ingesteld op ma–vr, 9:00 AM – 5:00 PM. Deze worden gebruikt wanneer anderen je toevoegen aan dynamische groepsafspraken.
