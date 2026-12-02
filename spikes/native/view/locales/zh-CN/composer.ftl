## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] 代理暂时无法应用此更改。
    [not-offered] 代理已不再提供此选项。请选择其他选项。
    [read-only] 此设备只能查看机器，无法更改会话。
    [gone] 此会话已不在其机器上运行。
    [unsupported] 此代理无法在会话运行时更改选项。
    [unavailable] 暂时无法发送更改。请稍后重试。
   *[other] 更改未生效。请重试。
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = 无法刷新此列表，显示的信息可能已过时。

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = 没有找到 commands

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = 此代理的一次会话运行后，其命令将显示在这里。

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = 添加附件
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = 添加图片
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = 上传文件
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = 文件
# A pill's second line: the session's agent takes no images.
composer-file-no-images = 此代理不接受图片
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = 此代理不接受音频
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = 文件太大，无法发送
# A pill's second line: an empty file.
composer-file-empty = 文件为空
# A pill's second line: more files than one message may carry.
composer-file-too-many = 单条消息中的文件过多
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = 单条消息中的图片过多
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = 图片格式与文件名扩展名不符
# A pill's second line: the file changed while it was sent.
composer-file-changed = 文件在发送期间发生了更改
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = 无法读取文件
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = 上传失败。点击重试

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = 正在加载图片…
# Image viewer action or status; a complete label.
composer-image-failed = 无法加载图片
# Image viewer action or status; a complete label.
composer-image-close = 关闭图片
# Image viewer action or status; a complete label.
composer-image-zoom-in = 放大
# Image viewer action or status; a complete label.
composer-image-zoom-out = 缩小
# Image viewer action or status; a complete label.
composer-image-reset = 重置缩放

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = 无法打开文件选择器

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = 无法恢复会话。附件仍然保留。

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = 正在加载文件...

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = 未找到文件

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = 无法加载文件。请编辑提及内容后重试。

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = 浏览器元素

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = 审查评论

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = 聊天记录

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = 拉取请求上下文

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = 议题

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = 插件资源

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = 无法读取代理支持的附件类型。点击重试。

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = 粘贴图片

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = 剪贴板中没有图片

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = 暂不支持粘贴此图片格式。请选择 PNG、JPEG、GIF 或 WebP 图片。


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = 已有待发送的附件


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = 上下文附件过多


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = 此上下文附件无效或太大


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = 此附件属于另一个工作区


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = 暂时无法添加上下文附件


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = 无法在此设备上保存附件。源文件保持原样。


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = 这些保留的附件可能属于重启前发送的消息。确认送达状态前无法发送。


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = 消息未发送。已准备好的附件仍然保留。


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = 正在准备附件…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = 由于无法确认送达，已保留带附件的消息。系统不会自动重发。


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = 重试发送此消息


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = 正在发送保留的带附件消息…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = 文本

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = 以前的对话

# A sent message's review pill, its first line.
composer-sent-review = 审查

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = 打开 review 附件

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = 打开浏览器元素附件

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = 打开上下文附件

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = 打开聊天记录附件

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = { NUMBER($count) } 条评论

# Retry the captured sent image after its download failed.
composer-image-retry = 重新加载图片

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = 无法准备附件。消息尚未发送。

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = 编辑草稿

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = 未发送的消息和当前草稿合并后会超出长度限制。
