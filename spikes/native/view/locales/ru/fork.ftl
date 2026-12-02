## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = Форкнуть чат отсюда
# Our node's one fork target. Keep short.
fork-in-new-session = Создать ответвление в новой сессии
# Heading above a fork that never held a conversation.
fork-empty-heading = Ответвление не запустилось
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = Агент не создал ответвление в выбранной точке. Продолжить эту сессию нельзя. Удалите её и попробуйте снова.
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = Этот агент не умеет создавать ответвления беседы. Продолжить эту сессию нельзя.
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = Удалить
# First line of a fork; title is the origin's session title.
fork-from-title = Ответвление от «{ $title }»
# First line when the source's title is unknown or blank.
fork-from-other = Ответвление от другой сессии

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = Из выбранной точки нельзя создать ответвление. Выберите другой ход и попробуйте снова.

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = Устройство не может создать ответвление этой беседы.

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = Перед созданием ответвления обновите Vessel на устройстве и машине.

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = Эта беседа больше недоступна.

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = Сейчас нельзя создать ответвление этой беседы. Откройте её снова и повторите попытку.

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = Этот агент не поддерживает ответвления бесед.

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = Агент беседы не установлен на машине.

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = Не удалось запустить агента для создания ответвления. Попробуйте снова.

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = Машина сейчас не может создать ответвление беседы. Попробуйте позже.

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = Не удалось подтвердить создание ответвления. Проверьте список сессий перед повторной попыткой.

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = Исходная беседа удалена.

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = Устройство не может читать исходную беседу.

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = Обновите Vessel на устройстве и машине, чтобы прочитать исходную беседу.

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = Машина недоступна. Откройте сессию снова, чтобы повторить чтение исходной беседы.

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = Не удалось прочитать исходную беседу. Откройте сессию снова и повторите попытку.

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = Агент не смог запустить ответвление. Продолжить эту сессию нельзя. Удалите её и попробуйте снова.
