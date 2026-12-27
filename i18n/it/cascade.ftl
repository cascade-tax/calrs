# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Società
book-firm-placeholder = Rossi & Associati
event-types-duplicate-failed-title = Impossibile duplicare
troubleshoot-empty-team-only = Nessun tipo di evento personale o collettivo trovato. I tipi di evento del team a rotazione non sono supportati qui.
error-title-not-found = Non trovato
error-title-too-many-attempts = Troppi tentativi
email-footer-note = Notifica automatica di pianificazione. Gestisci le tue prenotazioni dalla tua dashboard di Cascade.
email-detail-firm = Società:
admin-favicon-help = Compare nelle schede del browser e nei segnalibri. Consigliato: un PNG quadrato di almeno 32×32 pixel, max 512 KB. Senza, viene mostrato il logo di Cascade.
source-form-subtitle-add = Collega un calendario così Cascade può controllare la tua disponibilità quando gli ospiti prenotano.
source-form-backend-published = Calendario pubblicato (ICS)
source-form-help-published = <strong>Calendario pubblicato o feed di disponibilità</strong>: incolla un URL ICS HTTPS diretto, un URL <code>webcal://</code> o un link di abbonamento di Outlook.<br> Cascade cifra l'URL, lo usa solo per controllare la disponibilità e non scrive mai nel calendario. Chiunque abbia l'URL originale può leggere il feed: trattalo come una password.
source-form-help-published-keep = Lascia vuoto per mantenere il feed attuale
source-form-url-published = URL ICS pubblicato
sources-read-only-notice = Sola lettura. Cascade usa questo calendario per controllare la disponibilità e non vi scrive mai le prenotazioni.
microsoft-calendar-help = Collega il tuo account Microsoft aziendale, scolastico o personale. Cascade legge i tuoi calendari solo per controllare la disponibilità e non vi scrive mai. L'account può essere diverso da quello con cui accedi a Cascade.
conflict-calendars-intro = Scegli quali dei tuoi calendari determinano quando sei disponibile per { $event } ({ $team }).
conflict-calendars-hint = Qui cambiano solo le tue scelte. Se non ne selezioni nessuno, vengono controllati tutti i tuoi calendari contrassegnati come occupati.
conflict-calendars-saved = I tuoi calendari per i conflitti sono stati salvati.
conflict-calendars-empty = Non hai calendari sincronizzati. Aggiungi o aggiorna prima una fonte di calendario.
etf-conflict-calendars-team-help = Queste scelte valgono solo per la tua disponibilità. Ogni membro del team sceglie i propri calendari.
troubleshoot-legend-working-hours = Orari dei membri
troubleshoot-member-outside-hours = { $name } è fuori orario
troubleshoot-no-active-members = Questo tipo di evento non ha membri attivi.
form-error-published-fields = Inserisci un nome visualizzato e l'URL del calendario pubblicato.
form-error-published-check = Impossibile leggere il feed: { $error }. Verifica che sia il link di abbonamento ICS.
microsoft-admin-help = Registra un'applicazione Web con questo esatto URI di reindirizzamento. Richiedi autorizzazioni delegate Calendars.Read, User.Read e offline_access, non autorizzazioni applicative. Ogni utente collega il proprio account. Non servono flussi impliciti o client pubblici.
microsoft-error-consent = L'autorizzazione Microsoft non è stata completata. Riprova e consenti lettura del calendario, accesso al profilo e accesso offline.
troubleshoot-member-unavailable = { $name } non disponibile
error-title-not-allowed = Non consentito
event-types-duplicate-failed = Impossibile duplicare il tipo di evento. Non è stato modificato nulla. Riprova.
google-error-heading = Calendario Google non collegato
form-error-published-name = Il nome visualizzato è obbligatorio.
source-published-private-link = Feed pubblicato privato
overview-avail-banner-body = Il tuo orario di lavoro predefinito è stato impostato da lunedì a venerdì, 9:00 AM – 5:00 PM. Viene usato quando altri ti includono in incontri di gruppo dinamici.
