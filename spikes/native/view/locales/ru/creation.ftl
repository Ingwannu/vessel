## New session/workspace creation, shown inline while the draft is pending.
# Provisioning progress. Keep the whole sentence together.
creation-preparing-workspace = Подготовка рабочего пространства…
# Agent or shell registration progress.
creation-creating-resource = Запуск сессии…
# Registration succeeded; first-message delivery is a separate stage.
creation-sending-first-message = Отправка первого сообщения…
# No command was sent; retry is safe.
creation-queue-full = Пока отправить не удалось. Попробуйте, когда приложение будет готово.
# The node has no required creation capability.
creation-unsupported = Эта машина пока не поддерживает такой способ создания сессии.
# No side effect was sent to an offline node.
creation-offline = Подключитесь к выбранной машине и попробуйте снова.
# An explicit node refusal; raw diagnostics are not interpolated here.
creation-refused = Машина отклонила действие. Черновик сохранён.
# Side effect may have committed; never invite blind resubmission.
creation-outcome-unknown = Соединение прервалось до подтверждения результата. Проверьте существующую сессию, прежде чем запускать новую.

# Registration is retained after a known first-message refusal.
creation-registered-retry = Сессия создана. Повторите отправку первого сообщения в этой сессии.
# Retries delivery to the already-created session.
creation-retry-first-message = Повторить отправку первого сообщения

# Workspace launch and primary action; empty Chat creates only a workspace.
creation-create-workspace = Создать рабочее пространство

# Launch target: a chat, or only a workspace when there is no payload.
creation-launch-chat = Чат

# Launch target: the node configured shell, distinct from a stored profile.
creation-launch-shell = Пустой терминал
