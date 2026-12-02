## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = 全画面表示
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = 全画面表示を終了
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = エージェントにメッセージ...
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = ターミナルへの入力
# Built-in /exit description in autocomplete.
composer-shell-client-exit = 現在のエージェントをアーカイブ
# Built-in /clear description in autocomplete.
composer-shell-client-clear = このエージェントをアーカイブして新しい下書きを開始
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = コマンドを表示するにはプロジェクトを選択してください
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = コマンドを表示するにはモデルを選択してください
# Pending provider command discovery.
composer-shell-commands-loading = コマンドを読み込み中...
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = コマンドを読み込めませんでした
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = 送信中…
# Editor retained in a view-only context.
composer-shell-read-only = この会話は読み取り専用です。
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = このワークスペースに一致するファイルがありません。
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = このファイルはアクセスできるワークスペースフォルダーの外にあります。
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] このプロバイダーはコマンド一覧を提供していません。
    [version] コマンドを読み込むには、このデバイスとマシンの Vessel を更新してください。
    [access] このデバイスにはコマンドを読み込む権限がありません。
    [disconnected] コマンドを表示するには、このマシンに接続してください。
    [invalid] 下書きの設定を使用してコマンドを読み込めませんでした。
   *[unavailable] コマンドを読み込めませんでした。もう一度お試しください。
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = 何に取り組みますか？

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = このプロジェクトで失敗しているテストを修正して

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = このプロジェクトの構成を説明して

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = この機能の次の作業を計画して

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = このプロジェクトの不具合を見つけて修正して

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = ホームフォルダー

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = エージェントに何をさせますか？（開始：{ $key }）

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = エージェントに依頼…（送信：{ $key }）
