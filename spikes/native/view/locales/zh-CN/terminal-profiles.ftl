## Settings › Terminals: a machine's terminal profiles (ADR 0117), after
## Paseo's settings.host.terminalProfiles strings, "machine" where Paseo says
## "host". Short labels are buttons.

# The section's title (Paseo's sectionTitle).
terminal-profiles-title = 终端配置

# The one card while the machine is not connected (Paseo's unavailable).
terminal-profiles-unavailable = 请连接此机器以管理终端配置

# The one card while the machine's node predates terminal profiles; Paseo shows nothing then.
terminal-profiles-too-old = 此机器上的节点版本过旧，不支持终端配置。请更新节点后在此管理。

# The card when the list has no rows (Paseo's emptyState).
terminal-profiles-empty = 还没有终端配置。添加配置后，可以使用指定命令启动终端。

# The section heading's plus button, its accessible name (Paseo's addProfileTitle). Keep short.
terminal-profiles-add = 添加终端配置

# A row's Move up button, its accessible name (Paseo's moveUp). Keep short.
terminal-profiles-move-up = 上移

# A row's Move down button, its accessible name (Paseo's moveDown). Keep short.
terminal-profiles-move-down = 下移

# A row's Edit button, its accessible name (Paseo's editProfile). Keep short.
terminal-profiles-edit = 编辑配置

# A row's Remove button, its accessible name, and the remove confirmation's destructive button (Paseo's remove). Keep short.
terminal-profiles-remove = 移除

# The edit dialog's title when it adds a row (Paseo's addProfileTitle).
terminal-profiles-add-title = 添加终端配置

# The edit dialog's title when it changes a row (Paseo's editProfileTitle).
terminal-profiles-edit-title = 编辑终端配置

# The edit dialog's Name field label (Paseo's nameLabel). Keep short.
terminal-profiles-name-label = 名称

# The edit dialog's Command field label (Paseo's commandLabel). Keep short.
terminal-profiles-command-label = 命令

# The edit dialog's Arguments field label (Paseo's argsLabel). Keep short.
terminal-profiles-args-label = 参数

# The Name field's placeholder (Paseo's namePlaceholder): a product name, not translated.
terminal-profiles-name-placeholder = Claude Code

# The Command field's placeholder (Paseo's commandPlaceholder): a program's name, not translated.
terminal-profiles-command-placeholder = claude

# The Arguments field's placeholder (Paseo's argsPlaceholder): a program's option, not translated.
terminal-profiles-args-placeholder = --dangerously-skip-permissions

# Under the Arguments field (Paseo's argsHint).
terminal-profiles-args-hint = 传递给命令的参数，以空格分隔

# Under an empty Name field after Save (Paseo's nameRequired).
terminal-profiles-name-required = 名称必填

# Under an empty Command field after Save (Paseo's commandRequired).
terminal-profiles-command-required = 命令必填

# The edit dialog's Save button (Paseo's save). Keep short.
terminal-profiles-save = 保存

# The Save button's words while the save waits for the machine (Paseo's saving). Keep short.
terminal-profiles-saving = 正在保存…

# The dialogs' Cancel button (Paseo's common.actions.cancel). Keep short.
terminal-profiles-cancel = 取消

# The remove confirmation's title (Paseo's removeConfirmTitle).
terminal-profiles-remove-title = 移除配置？

# The remove confirmation's message (Paseo's removeConfirmMessage); $name is the profile's name.
terminal-profiles-remove-message = 移除“{ $name }”？

# Over the list when a move or removal was not kept (Paseo's common.errors.unableToSave).
terminal-profiles-unable-to-save = 无法保存

# Why a change was not kept: this device may read the machine's settings but not change them.
terminal-profiles-forbidden = 此设备无权更改此机器的设置。

# Why a change was not kept: the machine refused it or did not answer.
terminal-profiles-refused = 机器未接受此更改。请重试。

# Why a draft cannot be kept: a field, or the command with its arguments, is longer than a profile may be.
terminal-profiles-too-long = 此配置太长，无法保存。

# Why a draft cannot be kept: a field holds a character a profile may not have (a control character).
terminal-profiles-character = 此配置包含不允许使用的字符。

# Why a draft cannot be kept: the machine already keeps the most profiles it may.
terminal-profiles-too-many = 此机器保存的配置数量已达到上限。

# Title and assistive label of the selected machine's hook policy switch.
terminal-profiles-hooks-title = 启用终端代理钩子

# Explains the notifications and that enabling the switch edits agent config files.
terminal-profiles-hooks-hint = 获取终端代理的状态和通知。此操作会在代理配置文件中安装钩子。

# Failure shown after the machine cannot read or save the hook policy.
terminal-profiles-hooks-refused = 无法读取或更改终端代理钩子。

# Retry button after the hook policy could not be read.
terminal-profiles-hooks-retry = 重试
