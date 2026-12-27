# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Empresa
book-firm-placeholder = Pérez y Asociados
event-types-duplicate-failed-title = No se pudo duplicar
troubleshoot-empty-team-only = No se encontraron tipos de evento personales o colectivos. Los tipos de evento de equipo por turnos no son compatibles aquí.
error-title-not-found = No encontrado
error-title-too-many-attempts = Demasiados intentos
email-footer-note = Notificación automática de citas. Gestiona tus reservas desde tu panel de Cascade.
email-detail-firm = Empresa:
admin-favicon-help = Se muestra en las pestañas del navegador y en los marcadores. Recomendado: un PNG cuadrado de al menos 32×32 píxeles, máx. 512 KB. Si no hay ninguno, se muestra el logotipo de Cascade.
source-form-subtitle-add = Conecta un calendario para que Cascade pueda comprobar tu disponibilidad cuando alguien reserve.
source-form-backend-published = Calendario publicado (ICS)
source-form-help-published = <strong>Calendario publicado o feed de disponibilidad</strong>: pega una URL ICS HTTPS directa, una URL <code>webcal://</code> o un enlace de suscripción de Outlook.<br> Cascade cifra la URL, la usa solo para comprobar la disponibilidad y nunca escribe en el calendario. Cualquiera que tenga la URL original puede leer el feed: trátala como una contraseña.
source-form-help-published-keep = Déjalo vacío para conservar el feed actual
source-form-url-published = URL ICS publicada
sources-read-only-notice = Solo lectura. Cascade usa este calendario para comprobar la disponibilidad y nunca escribe reservas en él.
microsoft-calendar-help = Conecta tu cuenta Microsoft profesional, educativa o personal. Cascade solo lee tus calendarios para comprobar la disponibilidad y nunca escribe en ellos. La cuenta puede ser distinta de la que usas para entrar en Cascade.
conflict-calendars-intro = Elige cuáles de tus calendarios determinan cuándo estás disponible para { $event } ({ $team }).
conflict-calendars-hint = Aquí solo cambian tus propias opciones. Si no eliges ninguno, se consultan todos tus calendarios marcados como ocupados.
conflict-calendars-saved = Se guardaron tus calendarios para conflictos.
conflict-calendars-empty = No tienes calendarios sincronizados. Añade o actualiza primero una fuente de calendario.
etf-conflict-calendars-team-help = Esta selección solo afecta a tu disponibilidad. Cada miembro del equipo elige sus propios calendarios.
troubleshoot-legend-working-hours = Horario de los miembros
troubleshoot-member-outside-hours = { $name } está fuera de su horario
troubleshoot-no-active-members = Este tipo de evento no tiene miembros activos.
form-error-published-fields = Introduce un nombre visible y la URL del calendario publicado.
form-error-published-check = No se pudo leer el feed: { $error }. Comprueba que sea el enlace de suscripción ICS.
microsoft-admin-help = Registra una aplicación Web con esta URI de redirección exacta. Solicita permisos delegados Calendars.Read, User.Read y offline_access, no permisos de aplicación. Cada usuario conecta su propia cuenta. No se necesitan flujos implícitos ni de cliente público.
microsoft-error-consent = La autorización de Microsoft no se completó. Empieza de nuevo y permite la lectura del calendario, el perfil y el acceso sin conexión.
troubleshoot-member-unavailable = { $name } no está disponible
error-title-not-allowed = No permitido
event-types-duplicate-failed = No se pudo duplicar el tipo de evento. No se cambió nada. Inténtalo de nuevo.
google-error-heading = Calendario de Google no conectado
form-error-published-name = El nombre visible es obligatorio.
source-published-private-link = Feed publicado privado
overview-avail-banner-body = Tu horario laboral por defecto se ha fijado de lunes a viernes, de 9:00 AM a 5:00 PM. Se usa cuando otras personas te incluyen en reuniones de grupo dinámicas.
