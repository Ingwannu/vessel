## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = Проверка прав этого подключения

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = Проверить права

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = Это подключение не может управлять сопряжёнными устройствами. Используйте подключение с правами администратора.


# Authority read failed because the selected admission was replaced.
device-authority-changed = Не удалось проверить права: подключение к машине изменилось. Выполните проверку снова.

# Authority read failed because its original transport closed.
device-authority-offline = Не удалось проверить права: машина отключилась. Подключитесь снова и повторите проверку.

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = Не удалось безопасно проверить права. Откройте приложение снова и повторите попытку.

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = Машина вернула неверный ответ, поэтому проверить права не удалось. Попробуйте снова.

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = Права управления для подключения не подтверждены. Проверьте права перед повторной попыткой.

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = Машина не может сообщить права подключения. Обновите на ней Vessel и подключитесь снова.

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = Не удалось проверить права подключения. Подключитесь к машине снова и повторите попытку.

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = Сейчас не удалось проверить права подключения. Попробуйте снова.

# Short settings row title above the known non-admin explanation.
device-authority-management = Управление устройствами

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = Результат не подтверждён
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = Не удалось подтвердить создание ссылки для сопряжения. Показывать её небезопасно. При необходимости создайте новую.
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = Не удалось подтвердить отзыв доступа. Проверьте сопряжённые устройства перед повторной попыткой. При необходимости сначала подключитесь снова.
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = Не удалось подтвердить создание ссылки или отзыв доступа. Проверьте сопряжённые устройства перед повторной попыткой. При необходимости подключитесь снова и создайте новую ссылку.
