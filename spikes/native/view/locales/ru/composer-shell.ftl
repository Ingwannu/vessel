## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = Полноэкранный режим
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = Выйти из полноэкранного режима
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = Написать агенту...
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = Ввод в терминал
# Built-in /exit description in autocomplete.
composer-shell-client-exit = Архивировать текущего агента
# Built-in /clear description in autocomplete.
composer-shell-client-clear = Архивировать этого агента и создать новый черновик
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = Выберите проект, чтобы увидеть команды
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = Выберите модель, чтобы увидеть команды
# Pending provider command discovery.
composer-shell-commands-loading = Загрузка команд...
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = Не удалось загрузить команды
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = Отправка…
# Editor retained in a view-only context.
composer-shell-read-only = Эта беседа доступна только для чтения.
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = В этом рабочем пространстве нет подходящего файла.
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = Файл находится вне доступных папок рабочего пространства.
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] Этот провайдер не предоставляет список команд.
    [version] Обновите Vessel на этом устройстве и на машине, чтобы загрузить команды.
    [access] У этого устройства нет доступа к командам.
    [disconnected] Подключитесь к машине, чтобы посмотреть команды.
    [invalid] Не удалось применить настройки черновика для загрузки команд.
   *[unavailable] Не удалось загрузить команды. Попробуйте снова.
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = Над чем хотите поработать?

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = Исправь падающий тест в этом проекте

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = Объясни, как устроен этот проект

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = Запланируй следующий шаг для этой функции

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = Найди и исправь ошибку в этом проекте

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = Домашняя папка

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = Что должен сделать агент? ({ $key } — запустить)

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = Напишите агенту… ({ $key } — отправить)
