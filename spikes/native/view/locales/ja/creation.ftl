## New session/workspace creation, shown inline while the draft is pending.
# Provisioning progress. Keep the whole sentence together.
creation-preparing-workspace = ワークスペースを準備中…
# Agent or shell registration progress.
creation-creating-resource = セッションを開始中…
# Registration succeeded; first-message delivery is a separate stage.
creation-sending-first-message = 最初のメッセージを送信中…
# No command was sent; retry is safe.
creation-queue-full = まだ送信できません。アプリの準備ができてから再試行してください。
# The node has no required creation capability.
creation-unsupported = このマシンでは、まだこの方法でセッションを作成できません。
# No side effect was sent to an offline node.
creation-offline = 選択したマシンに接続してから再試行してください。
# An explicit node refusal; raw diagnostics are not interpolated here.
creation-refused = この手順はマシンに拒否されました。下書きは保持されています。
# Side effect may have committed; never invite blind resubmission.
creation-outcome-unknown = 結果を確認する前に接続が切れました。新しく開始する前に、既存のセッションを確認してください。

# Registration is retained after a known first-message refusal.
creation-registered-retry = セッションは作成されました。そのセッションで最初のメッセージを再送信してください。
# Retries delivery to the already-created session.
creation-retry-first-message = 最初のメッセージを再送信

# Workspace launch and primary action; empty Chat creates only a workspace.
creation-create-workspace = ワークスペースを作成

# Launch target: a chat, or only a workspace when there is no payload.
creation-launch-chat = チャット

# Launch target: the node configured shell, distinct from a stored profile.
creation-launch-shell = 空のターミナル
