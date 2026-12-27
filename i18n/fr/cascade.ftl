# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Cabinet
book-firm-placeholder = Cabinet Dupont
event-types-duplicate-failed-title = Duplication impossible
troubleshoot-empty-team-only = Aucun type d'événement personnel ou collectif trouvé. Les types d'événement d'équipe en rotation ne sont pas pris en charge ici.
error-title-not-found = Introuvable
error-title-too-many-attempts = Trop de tentatives
email-footer-note = Notification automatique de planification. Gérez vos réservations depuis votre tableau de bord Cascade.
email-detail-firm = Cabinet :
admin-favicon-help = Affiché dans les onglets du navigateur et les favoris. Recommandé : un PNG carré d'au moins 32×32 pixels, 512 Ko maximum. Sans favicon, le logo Cascade est affiché.
source-form-subtitle-add = Connectez un agenda pour que Cascade puisse vérifier vos disponibilités lors des réservations.
source-form-backend-published = Agenda publié (ICS)
source-form-help-published = <strong>Agenda publié ou flux de disponibilités</strong> : collez une URL ICS HTTPS directe, une URL <code>webcal://</code> ou un lien d'abonnement Outlook.<br> Cascade chiffre l'URL, l'utilise uniquement pour vérifier vos disponibilités et n'écrit jamais dans l'agenda. Toute personne ayant l'URL d'origine peut lire le flux : traitez-la comme un mot de passe.
source-form-help-published-keep = Laissez vide pour conserver le flux actuel
source-form-url-published = URL ICS publiée
sources-read-only-notice = Lecture seule. Cascade utilise cet agenda pour vérifier vos disponibilités et n'y écrit jamais de réservations.
microsoft-calendar-help = Connectez votre compte Microsoft professionnel, scolaire ou personnel. Cascade lit seulement vos agendas pour vérifier vos disponibilités et n'y écrit jamais. Ce compte peut différer de celui avec lequel vous vous connectez à Cascade.
conflict-calendars-intro = Choisissez lesquels de vos agendas déterminent quand vous êtes disponible pour { $event } ({ $team }).
conflict-calendars-hint = Seuls vos propres choix changent ici. Si aucun n'est sélectionné, tous vos agendas marqués occupés sont consultés.
conflict-calendars-saved = Vos agendas de conflits ont été enregistrés.
conflict-calendars-empty = Vous n'avez aucun agenda synchronisé. Ajoutez ou modifiez d'abord une source d'agenda.
etf-conflict-calendars-team-help = Ces choix ne concernent que vos disponibilités. Chaque membre de l'équipe choisit ses propres agendas.
troubleshoot-legend-working-hours = Horaires des membres
troubleshoot-member-outside-hours = { $name } est hors de ses horaires
troubleshoot-no-active-members = Ce type d'événement n'a aucun membre actif.
form-error-published-fields = Indiquez un nom affiché et l'URL de l'agenda publié.
form-error-published-check = Impossible de lire le flux : { $error }. Vérifiez qu'il s'agit du lien d'abonnement ICS.
microsoft-admin-help = Enregistrez une application Web avec cette URI de redirection exacte. Demandez les autorisations déléguées Calendars.Read, User.Read et offline_access, pas des autorisations d'application. Chaque utilisateur connecte son propre compte. Aucun flux implicite ni client public n'est nécessaire.
microsoft-error-consent = L'autorisation Microsoft n'a pas abouti. Recommencez et autorisez la lecture du calendrier, le profil et l'accès hors ligne.
troubleshoot-member-unavailable = { $name } indisponible
error-title-not-allowed = Non autorisé
event-types-duplicate-failed = Le type d'événement n'a pas pu être dupliqué. Rien n'a été modifié. Réessayez.
google-error-heading = Agenda Google non connecté
form-error-published-name = Le nom affiché est obligatoire.
source-published-private-link = Flux publié privé
overview-avail-banner-body = Vos horaires de travail par défaut ont été fixés du lundi au vendredi, de 9:00 AM à 5:00 PM. Ils sont utilisés lorsque d'autres personnes vous incluent dans une réunion de groupe dynamique.
