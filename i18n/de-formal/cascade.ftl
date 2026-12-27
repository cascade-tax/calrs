# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

email-footer-note = Automatische Terminbenachrichtigung. Verwalten Sie Ihre Buchungen in Ihrem Cascade-Dashboard.
source-form-subtitle-add = Verbinden Sie einen Kalender, damit Cascade bei Buchungen Ihre Verfügbarkeit prüfen kann.
source-form-help-published = <strong>Veröffentlichter Kalender oder Frei/Gebucht-Feed</strong>: Fügen Sie eine direkte HTTPS-ICS-URL, eine <code>webcal://</code>-URL oder einen Outlook-Abonnementlink ein.<br> Cascade verschlüsselt die URL, nutzt sie nur zur Prüfung der Verfügbarkeit und schreibt nie in den Kalender. Wer die ursprüngliche URL kennt, kann den Feed lesen: Behandeln Sie sie wie ein Passwort.
microsoft-calendar-help = Verbinden Sie Ihr geschäftliches, schulisches oder privates Microsoft-Konto. Cascade liest Ihre Kalender nur, um die Verfügbarkeit zu prüfen, und schreibt nie hinein. Das Konto kann vom Cascade-Anmeldekonto abweichen.
conflict-calendars-intro = Wählen Sie, welche Ihrer Kalender bestimmen, wann Sie für { $event } ({ $team }) verfügbar sind.
conflict-calendars-hint = Hier ändern Sie nur Ihre eigene Auswahl. Ohne Auswahl werden alle Ihre als belegt markierten Kalender geprüft.
conflict-calendars-saved = Ihre Kalender für die Konfliktprüfung wurden gespeichert.
conflict-calendars-empty = Sie haben keine synchronisierten Kalender. Fügen Sie zuerst eine Kalenderquelle hinzu oder aktualisieren Sie eine.
etf-conflict-calendars-team-help = Diese Auswahl gilt nur für Ihre Verfügbarkeit. Jedes Teammitglied wählt seine eigenen Kalender.
form-error-published-fields = Geben Sie einen Anzeigenamen und die URL des veröffentlichten Kalenders ein.
form-error-published-check = Der Feed konnte nicht gelesen werden: { $error }. Prüfen Sie, ob dies der ICS-Abonnementlink ist.
microsoft-admin-help = Registrieren Sie eine Webanwendung mit genau dieser Umleitungs-URI. Fordern Sie delegierte Berechtigungen Calendars.Read, User.Read und offline_access an, keine Anwendungsberechtigungen. Jeder Benutzer verbindet sein eigenes Konto. Implizite Freigabe und öffentliche Clientflows sind nicht erforderlich.
microsoft-error-consent = Die Microsoft-Autorisierung wurde nicht abgeschlossen. Starten Sie erneut und erlauben Sie Lesezugriff auf den Kalender, Profilzugriff und Offlinezugriff.
event-types-duplicate-failed = Die Terminart konnte nicht dupliziert werden. Es wurde nichts geändert. Versuchen Sie es erneut.
overview-avail-banner-body = Ihre Standardarbeitszeiten wurden auf Mo–Fr, 9:00 AM – 5:00 PM gesetzt. Sie gelten, wenn andere Sie in dynamische Gruppentermine einbeziehen.
