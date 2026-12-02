## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = Импортировать сессию
# The sheet's first page when no machine is in context: choose one.
history-choose-host = Импорт с хоста
# Placeholder of the first page's search over machines.
history-search-hosts = Поиск хостов...
# The first page when no machine matches its search.
history-no-hosts = Нет подходящих хостов
# Shown when no machine is connected.
history-connect-host = Подключитесь к хосту, чтобы импортировать сессии
# Placeholder of the sheet's search over the listed sessions.
history-search = Поиск сессий...
# The line under the title when the list covers the whole machine.
history-scope-host = Сессии на { $host }
# The line under the title when the list covers the current folder only.
history-scope-workspace = Это рабочее пространство
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = Показать все
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = Все
# Title of the provider filter's list on a phone.
history-filter-title = Фильтр по провайдеру
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = Фильтр: { $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = Обновить список сессий
# Shown while the first sessions are read.
history-loading = Загрузка недавних сессий...
# The machine has no agent that can list its sessions.
history-no-providers = Нет включённых провайдеров с поддержкой импорта.
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = Не удалось загрузить сессии { $provider }
# The button that reads one failed agent again. Keep short.
history-retry = Повторить
# The pressed session could not be imported.
history-failed-import = Не удалось импортировать выбранную сессию.
# The button after the list that shows more sessions. Keep short.
history-more = Загрузить ещё
# A listed session without a title.
history-untitled = Сессия без названия
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = Нет промпта для предварительного просмотра
# The pressed row while its session is imported. Keep short.
history-importing = Импортируется...
# Empty list: nothing on the machine to import.
history-empty-recent = Нет недавних сессий для импорта.
# Empty list: the search matches nothing.
history-empty-matches = Нет сессий, соответствующих запросу.
# Empty list: every listed session is already in the app.
history-empty-imported = Все недавние сессии уже импортированы.
# Empty list: the filtered agent has no sessions.
history-empty-provider = Сессии { $provider } не найдены.

# Import failure: the machine is not connected.
history-offline = Подключитесь к машине, чтобы прочитать её историю.
# Import failure: the request could not be sent.
history-unsent = Запрос не отправлен. Попробуйте снова.
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = Обновите хост, чтобы импортировать сессии.
# Import failure: no answer in time.
history-timeout = Время чтения истории истекло. Обновите и попробуйте снова.
# Import failure: the import may have happened.
history-uncertain = Импорт мог завершиться. Обновите историю перед повторной попыткой.
# Import failure: the machine refused.
history-refused = Машина отклонила запрос. Обновите и попробуйте снова.
# Import failure: not allowed on this connection.
history-forbidden = У подключения нет прав на импорт бесед.
# Import failure: already open elsewhere.
history-conflict = Беседа уже открыта в другом месте. Обновите историю, чтобы её найти.
# Import failure: the machine answered nonsense.
history-invalid-reply = Машина вернула неверный ответ. Обновите перед повторной попыткой.
# Import failure: the app ran out of request numbers.
history-exhausted = Идентификаторы запросов исчерпаны. Откройте приложение снова.
# Import guard when a saved machine name points to a different node.
history-identity-changed = Идентификатор машины изменился. Обновите историю перед импортом.
# A finite retained-history or batch admission limit.
history-capacity = Выберите более конкретную папку или импортируйте меньше бесед за раз.
