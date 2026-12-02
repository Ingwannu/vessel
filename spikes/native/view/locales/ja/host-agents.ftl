## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = Vessel ツールを有効にする
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = エージェントがワークツリー、エージェント、スケジュールを管理できるようになります
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = エージェントに Vessel ツールを追加
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = Vessel ツールの設定を更新できませんでした。
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = システムプロンプト
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = Codex エージェントにシステムプロンプトを追加します
# Button that opens the system prompt editor.
host-agents-prompt-edit = 編集
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = システムプロンプトを追加
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = システムプロンプトを読み込み中…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = 常に返答を簡潔にしてください。
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = リセット
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = 保存
# Status label while the selected machine processes the save.
host-agents-prompt-saving = 保存中...
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = テキストは 16 KiB 以下にしてください。タブと改行以外の制御文字は使えません。
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = システムプロンプトを読み込めませんでした。
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = システムプロンプトを保存できませんでした。
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = この設定を読み取り、または変更するには、このデバイスに管理者権限が必要です。

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = エージェントを管理するにはこのマシンに接続してください

# Title of the idle agent cleanup switch.
host-agents-idle-title = アイドル状態のエージェントを解放

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = 会話を保持したままエージェントのプロセスを停止します。メッセージを送信すると再開します。

    実行中の作業、保留中の通知、プロバイダーの安全性チェックがある場合は解放しません。

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = 1 時間のアイドル状態の後にメモリを解放します。

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { $minutes } 分間操作がなければ、メモリを解放します。

# Node is too old to change this preference.
host-agents-idle-too-old = このマシンのノードが古いため、アプリからこの設定を変更できません。ここで変更するにはノードを更新してください。

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = このデバイスには、このマシンの設定を変更する権限がありません。

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = マシンが変更を受け付けませんでした。もう一度お試しください。
