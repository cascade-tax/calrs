# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Firma
book-firm-placeholder = Muster & Partner
event-types-duplicate-failed-title = Duplizieren nicht möglich
troubleshoot-empty-team-only = Keine persönlichen oder kollektiven Terminarten gefunden. Round-Robin-Team-Terminarten werden hier nicht unterstützt.
error-title-not-found = Nicht gefunden
error-title-too-many-attempts = Zu viele Versuche
email-footer-note = Automatische Terminbenachrichtigung. Verwalte deine Buchungen in deinem Cascade-Dashboard.
email-detail-firm = Firma:
admin-favicon-help = Erscheint im Browser-Tab und in Lesezeichen. Empfohlen: ein quadratisches PNG ab 32×32 Pixel, max. 512 KB. Ohne eigenes Favicon erscheint das Cascade-Zeichen.
source-form-subtitle-add = Verbinde einen Kalender, damit Cascade bei Buchungen deine Verfügbarkeit prüfen kann.
source-form-backend-published = Veröffentlichter Kalender (ICS)
source-form-help-published = <strong>Veröffentlichter Kalender oder Frei/Gebucht-Feed</strong>: Füge eine direkte HTTPS-ICS-URL, eine <code>webcal://</code>-URL oder einen Outlook-Abonnementlink ein.<br> Cascade verschlüsselt die URL, nutzt sie nur zur Prüfung der Verfügbarkeit und schreibt nie in den Kalender. Wer die ursprüngliche URL kennt, kann den Feed lesen: Behandle sie wie ein Passwort.
source-form-help-published-keep = Leer lassen, um den aktuellen Feed zu behalten
source-form-url-published = Veröffentlichte ICS-URL
sources-read-only-notice = Schreibgeschützt. Cascade nutzt diesen Kalender zur Prüfung der Verfügbarkeit und schreibt nie Buchungen hinein.
microsoft-calendar-help = Verbinde dein geschäftliches, schulisches oder privates Microsoft-Konto. Cascade liest deine Kalender nur, um die Verfügbarkeit zu prüfen, und schreibt nie hinein. Das Konto kann vom Cascade-Anmeldekonto abweichen.
conflict-calendars-intro = Wähle, welche deiner Kalender bestimmen, wann du für { $event } ({ $team }) verfügbar bist.
conflict-calendars-hint = Hier änderst du nur deine eigene Auswahl. Ohne Auswahl werden alle deine als belegt markierten Kalender geprüft.
conflict-calendars-saved = Deine Kalender für die Konfliktprüfung wurden gespeichert.
conflict-calendars-empty = Du hast keine synchronisierten Kalender. Füge zuerst eine Kalenderquelle hinzu oder aktualisiere eine.
etf-conflict-calendars-team-help = Diese Auswahl gilt nur für deine Verfügbarkeit. Jedes Teammitglied wählt seine eigenen Kalender.
troubleshoot-legend-working-hours = Arbeitszeiten der Mitglieder
troubleshoot-member-outside-hours = { $name } ist außerhalb der Arbeitszeiten
troubleshoot-no-active-members = Diese Terminart hat keine aktiven Teammitglieder.
form-error-published-fields = Gib einen Anzeigenamen und die URL des veröffentlichten Kalenders ein.
form-error-published-check = Der Feed konnte nicht gelesen werden: { $error }. Prüfe, ob dies der ICS-Abonnementlink ist.
microsoft-admin-help = Registriere eine Webanwendung mit genau dieser Umleitungs-URI. Fordere delegierte Berechtigungen Calendars.Read, User.Read und offline_access an, keine Anwendungsberechtigungen. Jeder Benutzer verbindet sein eigenes Konto. Implizite Freigabe und öffentliche Clientflows sind nicht erforderlich.
microsoft-error-consent = Die Microsoft-Autorisierung wurde nicht abgeschlossen. Starte erneut und erlaube Lesezugriff auf den Kalender, Profilzugriff und Offlinezugriff.
troubleshoot-member-unavailable = { $name } nicht verfügbar
error-title-not-allowed = Nicht erlaubt
event-types-duplicate-failed = Die Terminart konnte nicht dupliziert werden. Es wurde nichts geändert. Versuche es erneut.
google-error-heading = Google-Kalender nicht verbunden
form-error-published-name = Der Anzeigename ist erforderlich.
source-published-private-link = Privater veröffentlichter Feed
overview-avail-banner-body = Deine Standardarbeitszeiten wurden auf Mo–Fr, 9:00 AM – 5:00 PM gesetzt. Sie gelten, wenn andere dich in dynamische Gruppentermine einbeziehen.
