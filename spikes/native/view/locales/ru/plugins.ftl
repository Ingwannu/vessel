## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = Расширения

# Warning title at the top of the page. No values.
plugins-trusted-title = Используйте только доверенные расширения

# Warning text under its title. No values.
plugins-trusted-description = Они выполняются на машине без изоляции. Устанавливайте только код, которому доверяете.

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = Включить расширения

# Hint under the machine-wide switch. No values.
plugins-global-hint = Переключатель для всех настроенных расширений

# Label above the install field; keep short. No values.
plugins-source-label = Источник расширения

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = Папка на этой машине, ~/… или /…

# Button that installs the field's source; keep short. No values.
plugins-install = Установить расширение

# The install button while it installs; keep short. No values.
plugins-installing = Установка...

# Status badge of a running plugin; keep short. No values.
plugins-status-running = работает

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = Отключён

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = ошибка

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = Действия: { $id }

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }: включить

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }: отключить

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = Перезагрузить

# The reload row while it reloads; keep short. No values.
plugins-reloading = Перезагрузка…

# Status and reload action for an open plugin settings document.
plugins-document-loading = Загрузка настроек...

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = Сохранение настроек…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = Не удалось прочитать документ настроек.

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = Перезагрузить настройки

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = Удалить

# The remove row while it removes; keep short. No values.
plugins-removing = Удаление...

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = Журналы

# Note after an install. $id is the installation made.
plugins-installed = Установлено: { $id }

# Note after a reload.
plugins-reloaded = Перезагружено: { $id }

# Note after a plugin's switch was turned on.
plugins-enabled = Включено: { $id }

# Note after a plugin's switch was turned off.
plugins-disabled = Отключено: { $id }

# Note after a removal.
plugins-removed = Удалено из настроек: { $id }

# Note after a removal was cancelled.
plugins-kept = Сохранено: { $id }

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = Расширения включены

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = Расширения отключены

# Title of the removal question.
plugins-remove-title = Удалить { $id } из настроек?

# Text of the removal question. No values.
plugins-remove-message = Настройки будут удалены. Исходная папка сохранится.

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = Отмена

# Warning title while the machine is not connected. No values.
plugins-offline-title = Хост расширений отключён

# Warning text under it. No values.
plugins-offline-description = Для управления расширениями подключитесь к машине снова.

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = Обновите эту машину для управления расширениями

# Shown while the list is first read. No values.
plugins-loading = Загрузка расширений…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = Не удалось загрузить расширения

# Button that reads the list again; keep short. No values.
plugins-retry = Повторить

# Shown when nothing is installed. No values.
plugins-empty = Нет настроенных расширений

# A row's source line. $path is the directory on the machine.
plugins-directory = Папка: { $path }

# Title of a plugin's logs dialog.
plugins-logs-title = Журналы: { $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = Загрузка журналов…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = Обновить

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = Обновление…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = Не удалось загрузить журналы расширения

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = У расширения пока нет вывода

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = Машина не подключена. Убедитесь, что она включена и на ней запущен Vessel.

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = Соединение прервалось до ответа. Операция могла завершиться.

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = Машина не ответила вовремя. Операция могла завершиться.

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = На этой машине установлена старая версия Vessel. Обновите её для использования функции.

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = Машина отклонила операцию ({ $code }).

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = Машина расширения отключена.

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = Этот экран расширения недоступен.

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = Закрыть расширение

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = Закрыть

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = Чтобы изменить настройку, нужны права администратора на { $machine }.

plugins-paseo-installations-failed = Не удалось загрузить настроенные плагины

plugins-paseo-catalog-failed = Не удалось загрузить каталог расширений демона

plugins-paseo-empty = На этом хосте не найдено плагинов

plugins-paseo-client-bundle = Клиентский пакет доступен в Electron

plugins-paseo-daemon-only = Плагин только для демона

plugins-paseo-catalog-entry = Опубликовано демоном

plugins-paseo-back = К списку плагинов

plugins-paseo-stdout = Стандартный вывод

plugins-paseo-stderr = Стандартный поток ошибок

plugins-paseo-enable-action = Включить

plugins-paseo-disable-action = Выключить

plugins-paseo-changing = Изменение плагина…

plugins-paseo-change-refused = Демон отклонил изменение плагина.

plugins-paseo-change-unconfirmed = Не удалось подтвердить изменение. Проверьте текущее состояние плагина.

plugins-paseo-native-host-agents = Агенты хоста

plugins-paseo-native-workspace-sidebar = Примеры рабочих пространств

plugins-paseo-native-counter = Счётчик расширения

plugins-paseo-native-list-agents = Показать агентов выбранного хоста

plugins-paseo-native-agent-count = Агентов в ответе хоста: { $count }

plugins-paseo-native-page-count = Агентов на первой странице: { $count }

plugins-paseo-native-increment = Счётчик RPC: { $value }

plugins-paseo-native-choose-workspace = Откройте рабочее пространство, чтобы использовать эту панель расширения.

plugins-paseo-native-request-pending = Ожидание ответа демона…

plugins-paseo-native-read-failed = Не удалось выполнить запрос расширения.

plugins-paseo-native-projects = Проекты

plugins-paseo-native-workspaces = Рабочие пространства

plugins-paseo-native-choose-project = Выберите проект.

plugins-paseo-native-no-projects = На этом хосте нет проектов.

plugins-paseo-native-no-workspaces = В этом проекте нет активных рабочих пространств.

plugins-paseo-native-more = Загрузить ещё рабочие пространства

plugins-paseo-market-absolute-path = Укажите абсолютный путь к каталогу на хосте.

plugins-paseo-market-activated = Расширения включены на этом хосте.

plugins-paseo-market-confirm-host = Доверять и включить расширения

plugins-paseo-market-confirm-install = Доверять и установить

plugins-paseo-market-conflict = Настройки изменились на хосте. Загрузите их заново перед сохранением.

plugins-paseo-market-directory = Установить из каталога

plugins-paseo-market-display = Настройки отображения

plugins-paseo-market-display-title = Заголовок

plugins-paseo-market-electron = Откройте экраны и настройки этого расширения в Electron.

plugins-paseo-market-empty = В галерее этого хоста нет расширений.

plugins-paseo-market-failed = Не удалось выполнить запрос расширения.

plugins-paseo-market-gallery = Галерея расширений

plugins-paseo-market-group = Группировать по

plugins-paseo-market-group-none = Без группировки

plugins-paseo-market-hide-metadata = Скрыть метаданные

plugins-paseo-market-host-off = Расширения выключены на этом хосте.

plugins-paseo-market-host-trust = После включения все активированные расширения смогут выполнять доверенный код на этом хосте.

plugins-paseo-market-inspect = Проверить каталог

plugins-paseo-market-installed = Хост подтвердил установку.

plugins-paseo-market-invalid-display = Введите заголовок длиной от 1 до 40 символов и проверьте настройки отображения.

plugins-paseo-market-open = Открыть

plugins-paseo-market-path = Абсолютный путь к каталогу на хосте

plugins-paseo-market-pending = Ожидание ответа хоста…

plugins-paseo-market-permission = Хост отказал в доступе. Используйте разрешённое подключение администратора.

plugins-paseo-market-reload-failed = Расширение не запустилось. Проверьте журналы.

plugins-paseo-market-reloaded = Хост перезагрузил расширение.

plugins-paseo-market-reviewed = Дата проверки в реестре

plugins-paseo-market-save = Сохранить настройки

plugins-paseo-market-saved = Настройки сохранены.

plugins-paseo-market-show-metadata = Показать метаданные

plugins-paseo-market-unavailable = Хост не сообщает о поддержке этой функции расширений.

plugins-paseo-market-uncertain = Хост не подтвердил изменение. При необходимости подключитесь заново и обновите список установленных расширений перед повторной попыткой.
