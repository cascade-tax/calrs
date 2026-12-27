# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Компания
book-firm-placeholder = Иванов и партнёры
event-types-duplicate-failed-title = Не удалось создать копию
troubleshoot-empty-team-only = Личные и коллективные типы встреч не найдены. Командные типы встреч с распределением по очереди здесь не поддерживаются.
error-title-not-found = Не найдено
error-title-too-many-attempts = Слишком много попыток
email-footer-note = Автоматическое уведомление о встречах. Управляйте бронированиями в панели Cascade.
email-detail-firm = Компания:
admin-favicon-help = Показывается во вкладках браузера и в закладках. Рекомендуется квадратный PNG размером от 32×32 пикселей и не более 512 КБ. Если значка нет, показывается знак Cascade.
source-form-subtitle-add = Подключите календарь, чтобы Cascade учитывал вашу занятость, когда гости записываются на встречи.
source-form-backend-published = Опубликованный календарь (ICS)
source-form-help-published = <strong>Опубликованный календарь или лента занятости</strong>: вставьте прямой HTTPS-адрес ICS, адрес <code>webcal://</code> или ссылку подписки из Outlook.<br> Cascade шифрует адрес, использует его только для проверки занятости и никогда не пишет в календарь. Любой, у кого есть исходный адрес, может прочитать ленту, поэтому храните его как пароль.
source-form-help-published-keep = Оставьте пустым, чтобы сохранить текущую ленту
source-form-url-published = Опубликованный адрес ICS
sources-read-only-notice = Только чтение. Cascade проверяет по этому календарю занятость и никогда не добавляет в него записи.
microsoft-calendar-help = Подключите рабочий, учебный или личный аккаунт Microsoft. Cascade только читает ваши календари, чтобы проверять занятость, и никогда не вносит в них изменений. Аккаунт может отличаться от того, с которым вы входите в Cascade.
conflict-calendars-intro = Выберите, какие из ваших календарей определяют, когда вы доступны для { $event } ({ $team }).
conflict-calendars-hint = Здесь меняется только ваш выбор. Если ничего не выбрано, проверяются все ваши календари, отмеченные как занятые.
conflict-calendars-saved = Календари для проверки занятости сохранены.
conflict-calendars-empty = У вас нет синхронизированных календарей. Сначала добавьте или обновите источник календаря.
etf-conflict-calendars-team-help = Этот выбор влияет только на вашу доступность. Каждый участник команды сам выбирает свои календари.
troubleshoot-legend-working-hours = Рабочие часы участников
troubleshoot-member-outside-hours = { $name }: нерабочее время
troubleshoot-no-active-members = У этого типа встречи нет активных участников.
form-error-published-fields = Укажите отображаемое название и адрес опубликованного календаря.
form-error-published-check = Не удалось прочитать ленту: { $error }. Проверьте, что это ссылка подписки ICS.
microsoft-admin-help = Зарегистрируйте веб-приложение именно с этим URI перенаправления. Запросите делегированные разрешения Calendars.Read, User.Read и offline_access (не разрешения приложения). Каждый пользователь подключает свой аккаунт. Неявное предоставление (implicit grant) и потоки общедоступных клиентов включать не нужно.
microsoft-error-consent = Авторизация в Microsoft не завершена. Начните заново и разрешите чтение календаря, доступ к профилю и автономный доступ.
troubleshoot-member-unavailable = { $name }: время занято
error-title-not-allowed = Нет доступа
event-types-duplicate-failed = Не удалось скопировать тип встречи. Ничего не изменилось. Попробуйте ещё раз.
google-error-heading = Календарь Google не подключён
form-error-published-name = Укажите отображаемое название.
source-published-private-link = Закрытая опубликованная лента
overview-avail-banner-body = Для вас установлены рабочие часы по умолчанию: пн–пт, 9:00 AM – 5:00 PM. Они учитываются, когда другие добавляют вас во встречи по групповой ссылке.
