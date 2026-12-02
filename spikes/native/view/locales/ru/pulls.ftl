## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = Создать PR
# The entry while the request runs. Keep short.
pulls-creating = Создание PR...
# Toast after the pull request was made. Keep short.
pulls-created = PR создан
# Toast when one was already open for the branch. Keep short.
pulls-existing = Для этой ветки уже открыт запрос на слияние
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = Посмотреть PR
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = Запрос на слияние
# Toast title when making it failed. Keep short.
pulls-failed = Не удалось создать PR.

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = Создание PR недоступно: в этой ветке пока нет новых коммитов.
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = Нельзя создать запрос на слияние, поскольку ветка не выбрана
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = Нельзя создать запрос на слияние, поскольку у ветки нет удалённого репозитория GitHub
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = Сейчас нельзя создать запрос, поскольку нет подключения к { $host }
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = Нельзя создать запрос, поскольку на машине не выполнен вход в { $host }. Выполните gh auth login на машине.
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = Нельзя создать запрос: { $host } отклонил вход этой машины
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = Сейчас нельзя создать запрос: { $host } ограничивает частоту обращений. Попробуйте позже.
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = Сейчас нельзя создать запрос, поскольку { $host } недоступен
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = Нельзя создать запрос: машина уже отслеживает максимально допустимое количество запросов на слияние
# Why Create PR is unavailable: the session ended.
pulls-ended = Нельзя создать запрос, поскольку сессия завершилась
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = Сейчас нельзя создать запрос на слияние

# The form's title. Keep short.
pulls-form-title = Создать запрос на слияние
# Title field label. Keep short.
pulls-field-title = Заголовок
# Description field label. Keep short.
pulls-field-body = Описание
# Base branch field label. Keep short.
pulls-field-base = Целевая ветка
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = Ветка по умолчанию
# Draft check box label. Keep short.
pulls-field-draft = Создать как черновик
# Close the form without sending. Keep short.
pulls-cancel = Отмена
# The title is empty.
pulls-title-blank = Введите название
# The title is too long.
pulls-title-long = Название должно быть не длиннее 256 символов
# The description is too long.
pulls-body-long = Описание должно быть меньше 64 КБ
# The wire refused the title or description for another rule.
pulls-not-accepted = Это название или описание нельзя отправить

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = Отправьте ветку перед созданием запроса
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = Отправка ветки отклонена
# Refused by the forge; its own message is shown under this.
pulls-rejected = Запрос на слияние отклонён
# Refused for a reason this app does not know.
pulls-refused-unknown = Запрос на слияние не создан

# A pull request's state, beside its icon. Keep short.
pulls-state-open = Открыт
# A draft's state. Keep short.
pulls-state-draft = Черновик
# A merged one's state. Keep short.
pulls-state-merged = Слит
# A closed one's state. Keep short.
pulls-state-closed = Закрыт
# A state this app does not know. Keep short.
pulls-state-unknown = Неизвестно

# Section title. Keep short.
pulls-checks = Проверки
# Section title. Keep short.
pulls-activity = Активность
# Checks headline: one failed.
pulls-checks-failure = Некоторые проверки не пройдены
# Checks headline: some still run.
pulls-checks-pending = Некоторые проверки ещё не завершены
# Checks headline: all passed.
pulls-checks-success = Все проверки пройдены
# Checks headline: none reported.
pulls-checks-none = Нет проверок
# Checks headline: not read yet.
pulls-checks-unknown = Результаты проверок ещё не получены
# A count of failing checks. $count is a number.
pulls-count-failing = Неудачных: { NUMBER($count) }
# A count of running checks. $count is a number.
pulls-count-pending = Выполняется: { NUMBER($count) }
# A count of passed checks. $count is a number.
pulls-count-passed = Успешных: { NUMBER($count) }
# More failing checks than listed.
pulls-checks-more = Показаны не все неудачные проверки

# Review verdict. Keep short.
pulls-approved = Одобрено
# Review verdict. Keep short.
pulls-changes-requested = Запрошены изменения
# Review verdict. Keep short.
pulls-review-required = Требуется проверка
# Unresolved review threads. $count is a number.
pulls-unresolved = { NUMBER($count) ->
    [one] { $count } нерешённое обсуждение
    [few] { $count } нерешённых обсуждения
    [many] { $count } нерешённых обсуждений
   *[other] { $count } нерешённого обсуждения
    }

# Mergeability. Keep short.
pulls-merge-ready = Готов к слиянию
# Mergeability. Keep short.
pulls-merge-conflicts = Есть конфликты с целевой веткой
# Mergeability. Keep short.
pulls-merge-blocked = Заблокирован правилом
# Mergeability. Keep short.
pulls-merge-unstable = Не все проверки пройдены
# Mergeability. Keep short.
pulls-merge-behind = Отстаёт от целевой ветки
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = Состояние пока неизвестно

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = Открыть в { $host }
# Read it from the forge now. Keep short.
pulls-refresh = Обновить
# Empty view title.
pulls-empty-title = PR пока нет
# Empty view description.
pulls-empty-description = Создайте PR для этой рабочей копии, чтобы увидеть здесь сведения о нём.

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = пройдена
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = не пройдена
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = выполняется

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = Выполнить слияние PR (squash)
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = Выполнить слияние PR (merge)
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = Выполнить слияние PR (rebase)
# A merge entry while the merge runs. Keep short.
pulls-merging = Слияние PR...
# Toast after the merge. Keep short.
pulls-merged = Слияние PR выполнено
# Toast title when the merge failed. Keep short.
pulls-merge-failed = Не удалось выполнить слияние PR
# Merge refused: the session has no pull request.
pulls-merge-missing = Слияние PR недоступно: PR ещё не создан.
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = Нельзя выполнить слияние: у запроса этой сессии теперь номер { $number }
# Merge refused: already merged.
pulls-merge-already = Слияние PR недоступно: PR уже объединён.
# Merge refused: closed.
pulls-merge-closed = Слияние PR недоступно: PR закрыт.
# Merge refused: a draft.
pulls-merge-draft = Слияние PR недоступно: PR всё ещё является черновиком.
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = У ветки появились новые коммиты. Обновите данные перед повторной попыткой слияния.
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = Слияние недоступно, пока GitHub не подтвердит готовность запроса
# Merge refused: the repository does not allow the method.
pulls-merge-method = Этот репозиторий не разрешает такой способ слияния
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = Слияние PR недоступно: в этом репозитории используется очередь слияния.
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = GitHub не может слить именно просмотренные коммиты этим способом
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = Слияние PR сейчас недоступно: GitHub не подключён.
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = Слияние отклонено
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = Запрос на слияние не слит
# Switch label in the pull request view. Keep it one line.
pulls-feedback = Отправить неудачные проверки и отзывы в сессию
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = Просмотр
# The pane's words when the pull request could not be read.
pulls-pane-failed = Не удалось обновить состояние Git.
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = Повторить
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = Пропущено: { NUMBER($count) }
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = Проверки: { $parts } (всего { NUMBER($total) })
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = Неудачных проверок: { $count }
# A group of checks still running. $count is a number.
pulls-group-pending = Проверок в работе: { $count }
# A group of passed checks. $count is a number.
pulls-group-passed = Успешных проверок: { $count }
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = Пропущенных проверок: { $count }
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = Выполняется { $duration }
# The pane's Activity when the pull request has none.
pulls-no-activity = Активности пока нет
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = Оставлен комментарий
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = Одобрено
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = Запрошены изменения
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = Проведено ревью
# A review thread with no file, in its header.
pulls-thread-discussion = Ветка обсуждения
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = Решено
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = Устарело
# An activity card's age: under a minute.
pulls-age-now = только что
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = { NUMBER($count) } мин назад
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = { NUMBER($count) } ч назад
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = { NUMBER($count) } дн. назад
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = { NUMBER($count) } мес. назад
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = { NUMBER($count) } г. назад
# A card whose author the forge did not name.
pulls-unknown-author = неизвестен
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = Добавить в чат
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = Добавление…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = Добавить всё в чат
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = Обновить состояние Git и { $forge }
# The refresh icon's name while it reads.
pulls-refreshing = Обновление
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = Копировать
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = Действия с комментарием
# The name of the button that opens a review thread's menu.
pulls-thread-actions = Действия с обсуждением
