## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = メッセージをフォーク
# Our node's one fork target. Keep short.
fork-in-new-session = 新しいセッションに分岐
# Heading above a fork that never held a conversation.
fork-empty-heading = 分岐を開始できませんでした
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = エージェントが選択した位置から分岐しませんでした。このセッションは続行できません。削除して再試行してください。
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = このエージェントは会話を分岐できません。このセッションは続行できません。
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = 削除
# First line of a fork; title is the origin's session title.
fork-from-title = 「{ $title }」から分岐
# First line when the source's title is unknown or blank.
fork-from-other = 別のセッションから分岐

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = 選択した位置からは分岐できません。別のターンを選んで再試行してください。

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = このデバイスには、この会話を分岐する権限がありません。

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = 分岐する前に、このデバイスとマシンの Vessel を更新してください。

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = この会話は利用できなくなりました。

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = 現在、この会話を分岐できません。開き直してから再試行してください。

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = このエージェントは会話を分岐できません。

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = この会話のエージェントがマシンにインストールされていません。

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = 分岐に必要なエージェントを起動できませんでした。もう一度お試しください。

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = 現在、マシンはこの会話を分岐できません。しばらくしてから再試行してください。

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = 分岐を確認できませんでした。セッション一覧を確認してから再試行してください。

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = 分岐元の会話は削除されています。

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = このデバイスには分岐元の会話を読む権限がありません。

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = 分岐元の会話を読むには、このデバイスとマシンの Vessel を更新してください。

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = マシンが利用できません。セッションを開き直すと、分岐元の会話を再度読み込みます。

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = 分岐元の会話を読み込めませんでした。セッションを開き直して再試行してください。

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = エージェントが分岐を開始できませんでした。このセッションは続行できません。削除して再試行してください。
