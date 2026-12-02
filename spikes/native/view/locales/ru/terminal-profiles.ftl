## Settings › Terminals: a machine's terminal profiles (ADR 0117), after
## Paseo's settings.host.terminalProfiles strings, "machine" where Paseo says
## "host". Short labels are buttons.

# The section's title (Paseo's sectionTitle).
terminal-profiles-title = Профили терминала

# The one card while the machine is not connected (Paseo's unavailable).
terminal-profiles-unavailable = Подключитесь к этой машине, чтобы управлять профилями терминала

# The one card while the machine's node predates terminal profiles; Paseo shows nothing then.
terminal-profiles-too-old = Узел этой машины слишком старый и не поддерживает профили терминала. Обновите узел.

# The card when the list has no rows (Paseo's emptyState).
terminal-profiles-empty = Профилей пока нет. Добавьте профиль, чтобы запускать терминалы с заданной командой.

# The section heading's plus button, its accessible name (Paseo's addProfileTitle). Keep short.
terminal-profiles-add = Добавить профиль терминала

# A row's Move up button, its accessible name (Paseo's moveUp). Keep short.
terminal-profiles-move-up = Переместить вверх

# A row's Move down button, its accessible name (Paseo's moveDown). Keep short.
terminal-profiles-move-down = Переместить вниз

# A row's Edit button, its accessible name (Paseo's editProfile). Keep short.
terminal-profiles-edit = Изменить профиль

# A row's Remove button, its accessible name, and the remove confirmation's destructive button (Paseo's remove). Keep short.
terminal-profiles-remove = Удалить

# The edit dialog's title when it adds a row (Paseo's addProfileTitle).
terminal-profiles-add-title = Добавить профиль терминала

# The edit dialog's title when it changes a row (Paseo's editProfileTitle).
terminal-profiles-edit-title = Изменить профиль терминала

# The edit dialog's Name field label (Paseo's nameLabel). Keep short.
terminal-profiles-name-label = Название

# The edit dialog's Command field label (Paseo's commandLabel). Keep short.
terminal-profiles-command-label = Команда

# The edit dialog's Arguments field label (Paseo's argsLabel). Keep short.
terminal-profiles-args-label = Аргументы

# The Name field's placeholder (Paseo's namePlaceholder): a product name, not translated.
terminal-profiles-name-placeholder = Claude Code

# The Command field's placeholder (Paseo's commandPlaceholder): a program's name, not translated.
terminal-profiles-command-placeholder = claude

# The Arguments field's placeholder (Paseo's argsPlaceholder): a program's option, not translated.
terminal-profiles-args-placeholder = --dangerously-skip-permissions

# Under the Arguments field (Paseo's argsHint).
terminal-profiles-args-hint = Аргументы, разделённые пробелами и передаваемые команде

# Under an empty Name field after Save (Paseo's nameRequired).
terminal-profiles-name-required = Введите название

# Under an empty Command field after Save (Paseo's commandRequired).
terminal-profiles-command-required = Требуется команда

# The edit dialog's Save button (Paseo's save). Keep short.
terminal-profiles-save = Сохранить

# The Save button's words while the save waits for the machine (Paseo's saving). Keep short.
terminal-profiles-saving = Сохранение...

# The dialogs' Cancel button (Paseo's common.actions.cancel). Keep short.
terminal-profiles-cancel = Отмена

# The remove confirmation's title (Paseo's removeConfirmTitle).
terminal-profiles-remove-title = Удалить профиль?

# The remove confirmation's message (Paseo's removeConfirmMessage); $name is the profile's name.
terminal-profiles-remove-message = Удалить «{ $name }»?

# Over the list when a move or removal was not kept (Paseo's common.errors.unableToSave).
terminal-profiles-unable-to-save = Не удалось сохранить

# Why a change was not kept: this device may read the machine's settings but not change them.
terminal-profiles-forbidden = Это устройство не может менять настройки машины.

# Why a change was not kept: the machine refused it or did not answer.
terminal-profiles-refused = Машина не приняла изменение. Попробуйте снова.

# Why a draft cannot be kept: a field, or the command with its arguments, is longer than a profile may be.
terminal-profiles-too-long = Профиль слишком длинный для сохранения.

# Why a draft cannot be kept: a field holds a character a profile may not have (a control character).
terminal-profiles-character = В профиле есть недопустимый символ.

# Why a draft cannot be kept: the machine already keeps the most profiles it may.
terminal-profiles-too-many = На машине уже сохранено максимальное число профилей.

# Title and assistive label of the selected machine's hook policy switch.
terminal-profiles-hooks-title = Включить скрипты событий агентов терминала

# Explains the notifications and that enabling the switch edits agent config files.
terminal-profiles-hooks-hint = Получайте состояния и уведомления агентов терминала. Скрипты событий будут добавлены в файлы конфигурации агентов.

# Failure shown after the machine cannot read or save the hook policy.
terminal-profiles-hooks-refused = Не удалось прочитать или изменить скрипты событий агентов терминала.

# Retry button after the hook policy could not be read.
terminal-profiles-hooks-retry = Повторить
