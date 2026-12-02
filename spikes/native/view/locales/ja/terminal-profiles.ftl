## Settings › Terminals: a machine's terminal profiles (ADR 0117), after
## Paseo's settings.host.terminalProfiles strings, "machine" where Paseo says
## "host". Short labels are buttons.

# The section's title (Paseo's sectionTitle).
terminal-profiles-title = ターミナルプロファイル

# The one card while the machine is not connected (Paseo's unavailable).
terminal-profiles-unavailable = ターミナルプロファイルを管理するには、このマシンに接続してください

# The one card while the machine's node predates terminal profiles; Paseo shows nothing then.
terminal-profiles-too-old = このマシンのノードはターミナルプロファイルに対応していません。ここで管理するにはノードを更新してください。

# The card when the list has no rows (Paseo's emptyState).
terminal-profiles-empty = プロファイルがまだありません。特定のコマンドでターミナルを起動するために追加してください。

# The section heading's plus button, its accessible name (Paseo's addProfileTitle). Keep short.
terminal-profiles-add = ターミナルプロファイルを追加

# A row's Move up button, its accessible name (Paseo's moveUp). Keep short.
terminal-profiles-move-up = 上に移動

# A row's Move down button, its accessible name (Paseo's moveDown). Keep short.
terminal-profiles-move-down = 下に移動

# A row's Edit button, its accessible name (Paseo's editProfile). Keep short.
terminal-profiles-edit = プロファイルを編集

# A row's Remove button, its accessible name, and the remove confirmation's destructive button (Paseo's remove). Keep short.
terminal-profiles-remove = 削除

# The edit dialog's title when it adds a row (Paseo's addProfileTitle).
terminal-profiles-add-title = ターミナルプロファイルを追加

# The edit dialog's title when it changes a row (Paseo's editProfileTitle).
terminal-profiles-edit-title = ターミナルプロファイルを編集

# The edit dialog's Name field label (Paseo's nameLabel). Keep short.
terminal-profiles-name-label = 名前

# The edit dialog's Command field label (Paseo's commandLabel). Keep short.
terminal-profiles-command-label = コマンド

# The edit dialog's Arguments field label (Paseo's argsLabel). Keep short.
terminal-profiles-args-label = 引数

# The Name field's placeholder (Paseo's namePlaceholder): a product name, not translated.
terminal-profiles-name-placeholder = Claude Code

# The Command field's placeholder (Paseo's commandPlaceholder): a program's name, not translated.
terminal-profiles-command-placeholder = claude

# The Arguments field's placeholder (Paseo's argsPlaceholder): a program's option, not translated.
terminal-profiles-args-placeholder = --dangerously-skip-permissions

# Under the Arguments field (Paseo's argsHint).
terminal-profiles-args-hint = コマンドに渡すスペース区切りの引数

# Under an empty Name field after Save (Paseo's nameRequired).
terminal-profiles-name-required = 名前は必須です

# Under an empty Command field after Save (Paseo's commandRequired).
terminal-profiles-command-required = コマンドは必須です

# The edit dialog's Save button (Paseo's save). Keep short.
terminal-profiles-save = 保存

# The Save button's words while the save waits for the machine (Paseo's saving). Keep short.
terminal-profiles-saving = 保存中...

# The dialogs' Cancel button (Paseo's common.actions.cancel). Keep short.
terminal-profiles-cancel = キャンセル

# The remove confirmation's title (Paseo's removeConfirmTitle).
terminal-profiles-remove-title = プロファイルを削除しますか？

# The remove confirmation's message (Paseo's removeConfirmMessage); $name is the profile's name.
terminal-profiles-remove-message = 「{ $name }」を取り除きますか？

# Over the list when a move or removal was not kept (Paseo's common.errors.unableToSave).
terminal-profiles-unable-to-save = 保存できません

# Why a change was not kept: this device may read the machine's settings but not change them.
terminal-profiles-forbidden = このデバイスには、マシンの設定を変更する権限がありません。

# Why a change was not kept: the machine refused it or did not answer.
terminal-profiles-refused = マシンは変更を受け付けませんでした。もう一度お試しください。

# Why a draft cannot be kept: a field, or the command with its arguments, is longer than a profile may be.
terminal-profiles-too-long = このプロファイルは長すぎるため保存できません。

# Why a draft cannot be kept: a field holds a character a profile may not have (a control character).
terminal-profiles-character = このプロファイルに使用できない文字が含まれています。

# Why a draft cannot be kept: the machine already keeps the most profiles it may.
terminal-profiles-too-many = このマシンで保存できるプロファイルの上限に達しています。

# Title and assistive label of the selected machine's hook policy switch.
terminal-profiles-hooks-title = ターミナルエージェントのフックを有効にする

# Explains the notifications and that enabling the switch edits agent config files.
terminal-profiles-hooks-hint = ターミナルエージェントの状態と通知を受け取ります。エージェントの設定ファイルにフックが追加されます。

# Failure shown after the machine cannot read or save the hook policy.
terminal-profiles-hooks-refused = ターミナルエージェントのフックを読み取るか変更できませんでした。

# Retry button after the hook policy could not be read.
terminal-profiles-hooks-retry = 再試行
