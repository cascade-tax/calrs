# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Empresa
book-firm-placeholder = Silva & Associados
event-types-duplicate-failed-title = Não foi possível duplicar
troubleshoot-empty-team-only = Nenhum tipo de evento pessoal ou coletivo encontrado. Tipos de evento de equipe em rodízio não são compatíveis aqui.
error-title-not-found = Não encontrado
error-title-too-many-attempts = Muitas tentativas
email-footer-note = Notificação automática de agendamento. Gerencie seus agendamentos no seu painel do Cascade.
email-detail-firm = Empresa:
admin-favicon-help = Aparece nas abas do navegador e nos favoritos. Recomendado: um PNG quadrado de pelo menos 32×32 pixels, no máximo 512 KB. Sem um, aparece a marca da Cascade.
source-form-subtitle-add = Conecte uma agenda para que o Cascade possa verificar a sua disponibilidade quando alguém agendar.
source-form-backend-published = Agenda publicada (ICS)
source-form-help-published = <strong>Agenda publicada ou feed de disponibilidade</strong>: cole uma URL ICS HTTPS direta, uma URL <code>webcal://</code> ou um link de assinatura do Outlook.<br> O Cascade criptografa a URL, usa-a apenas para verificar a disponibilidade e nunca grava na agenda. Qualquer pessoa com a URL original pode ler o feed: trate-a como uma senha.
source-form-help-published-keep = Deixe em branco para manter o feed atual
source-form-url-published = URL ICS publicada
sources-read-only-notice = Somente leitura. O Cascade usa esta agenda para verificar a disponibilidade e nunca grava agendamentos nela.
microsoft-calendar-help = Conecte sua conta Microsoft corporativa, de estudante ou pessoal. O Cascade apenas lê suas agendas para verificar a disponibilidade e nunca grava nelas. A conta pode ser diferente daquela com que você entra no Cascade.
conflict-calendars-intro = Escolha quais das suas agendas determinam quando você está disponível para { $event } ({ $team }).
conflict-calendars-hint = Aqui mudam apenas as suas escolhas. Se nenhuma for escolhida, são verificadas todas as suas agendas marcadas como ocupadas.
conflict-calendars-saved = Suas agendas para conflitos foram salvas.
conflict-calendars-empty = Você não tem agendas sincronizadas. Primeiro adicione ou atualize uma fonte de agenda.
etf-conflict-calendars-team-help = Estas escolhas valem apenas para a sua disponibilidade. Cada membro da equipe escolhe as próprias agendas.
troubleshoot-legend-working-hours = Horário dos membros
troubleshoot-member-outside-hours = { $name } está fora do horário
troubleshoot-no-active-members = Este tipo de evento não tem membros ativos.
form-error-published-fields = Informe um nome de exibição e a URL da agenda publicada.
form-error-published-check = Não foi possível ler o feed: { $error }. Confira se este é o link de assinatura ICS.
microsoft-admin-help = Registre um aplicativo Web com este URI de redirecionamento exato. Solicite permissões delegadas Calendars.Read, User.Read e offline_access, não permissões de aplicativo. Cada usuário conecta sua própria conta. Não são necessários fluxos implícitos ou de cliente público.
microsoft-error-consent = A autorização Microsoft não foi concluída. Comece novamente e permita leitura do calendário, acesso ao perfil e acesso offline.
troubleshoot-member-unavailable = { $name } indisponível
error-title-not-allowed = Não permitido
event-types-duplicate-failed = Não foi possível duplicar o tipo de evento. Nada foi alterado. Tente novamente.
google-error-heading = Agenda do Google não conectada
form-error-published-name = O nome de exibição é obrigatório.
source-published-private-link = Feed publicado privado
overview-avail-banner-body = Seu horário de trabalho padrão foi definido de segunda a sexta, das 9:00 AM às 5:00 PM. Ele é usado quando outras pessoas incluem você em reuniões de grupo dinâmicas.
