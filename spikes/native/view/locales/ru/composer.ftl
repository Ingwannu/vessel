## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] Агент сейчас не может применить изменение.
    [not-offered] Агент больше не предлагает этот вариант. Выберите другой.
    [read-only] Устройство может только просматривать эту машину и не может изменить сессию.
    [gone] Эта сессия больше не выполняется на своей машине.
    [unsupported] Агент не может менять настройки во время работы сессии.
    [unavailable] Сейчас не удалось отправить изменение. Попробуйте чуть позже.
   *[other] Изменение не применилось. Попробуйте снова.
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = Не удалось обновить список. Он может быть устаревшим.

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = Команды не найдены

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = Команды агента появятся здесь после выполнения одной из его сессий.

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = Добавить вложение
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = Добавить изображение
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = Загрузить файл
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = Файл
# A pill's second line: the session's agent takes no images.
composer-file-no-images = Агент не принимает изображения
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = Агент не принимает аудио
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = Файл слишком велик для отправки
# A pill's second line: an empty file.
composer-file-empty = Файл пуст
# A pill's second line: more files than one message may carry.
composer-file-too-many = Слишком много файлов в одном сообщении
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = Слишком много изображений в одном сообщении
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = Формат изображения не соответствует расширению файла
# A pill's second line: the file changed while it was sent.
composer-file-changed = Файл изменился во время отправки
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = Не удалось прочитать файл
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = Не удалось отправить файл. Нажмите, чтобы повторить

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = Загрузка изображения…
# Image viewer action or status; a complete label.
composer-image-failed = Не удалось загрузить изображение
# Image viewer action or status; a complete label.
composer-image-close = Закрыть изображение
# Image viewer action or status; a complete label.
composer-image-zoom-in = Увеличить масштаб
# Image viewer action or status; a complete label.
composer-image-zoom-out = Уменьшить масштаб
# Image viewer action or status; a complete label.
composer-image-reset = Сбросить масштаб

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = Не удалось открыть окно выбора файла

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = Не удалось возобновить сессию. Вложения сохранены.

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = Загрузка файлов...

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = Файлы не найдены

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = Не удалось загрузить файлы. Измените упоминание и попробуйте снова.

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = Элемент браузера

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = Комментарии к проверке

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = История чата

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = Контекст запроса на слияние

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = Задача

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = Ресурс расширения

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = Не удалось определить, какие вложения принимает агент. Нажмите, чтобы повторить.

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = Вставить изображение

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = В буфере обмена нет изображения

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = Этот формат пока нельзя вставить. Выберите изображение PNG, JPEG, GIF или WebP.


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = Отправка вложений уже ожидает выполнения


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = Слишком много вложений контекста


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = Вложение контекста недопустимо или слишком велико


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = Вложение относится к другому рабочему пространству


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = Вложения контекста сейчас недоступны


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = Не удалось сохранить вложение на устройстве. Исходный файл не изменился.


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = Сохранённые вложения могут относиться к сообщению, отправленному до перезапуска. Отправка недоступна, пока не выяснен результат доставки.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = Сообщение не отправлено. Подготовленные вложения сохранены.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = Подготовка вложений…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = Сообщение с вложениями сохранено, поскольку доставка не подтверждена. Оно не будет отправлено повторно автоматически.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = Повторить отправку сообщения


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = Отправка сохранённого сообщения с вложениями…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = Текст

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = Предыдущая беседа

# A sent message's review pill, its first line.
composer-sent-review = Ревью

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = Открыть вложение проверки

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = Открыть вложение с элементом браузера

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = Открыть вложение контекста

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = Открыть вложенную историю чата

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = { NUMBER($count) ->
    [one] { $count } комментарий
    [few] { $count } комментария
    [many] { $count } комментариев
   *[other] { $count } комментария
    }

# Retry the captured sent image after its download failed.
composer-image-retry = Загрузить изображение заново

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = Не удалось подготовить вложение. Сообщение не отправлено.

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = Редактировать черновик

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = Неотправленное сообщение и текущий черновик слишком длинные, чтобы их объединить.
