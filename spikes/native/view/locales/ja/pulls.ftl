## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = PRを作成
# The entry while the request runs. Keep short.
pulls-creating = PRを作成中...
# Toast after the pull request was made. Keep short.
pulls-created = PRが作成されました
# Toast when one was already open for the branch. Keep short.
pulls-existing = このブランチにはすでに開いているプルリクエストがありました
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = PRを表示
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = プルリクエスト
# Toast title when making it failed. Keep short.
pulls-failed = PRの作成に失敗しました

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = このブランチにまだ新しいコミットがないため、PRの作成は利用できません
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = ブランチが選択されていないため、プルリクエストを作成できません
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = このブランチに GitHub のリモートがないため、プルリクエストを作成できません
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = { $host } に接続されていないため、現在プルリクエストを作成できません
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = このマシンは { $host } にログインしていません。マシンで gh auth login を実行してください。
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = { $host } がマシンのログインを拒否したため、プルリクエストを作成できません
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = { $host } がリクエストを制限しているため、現在プルリクエストを作成できません。しばらくしてから再試行してください。
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = { $host } に接続できないため、現在プルリクエストを作成できません
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = このマシンが追跡できるプルリクエストの上限に達しています
# Why Create PR is unavailable: the session ended.
pulls-ended = このセッションは終了しているため、プルリクエストを作成できません
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = 現在プルリクエストを作成できません

# The form's title. Keep short.
pulls-form-title = プルリクエストを作成
# Title field label. Keep short.
pulls-field-title = タイトル
# Description field label. Keep short.
pulls-field-body = 説明
# Base branch field label. Keep short.
pulls-field-base = ベースブランチ
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = 既定のブランチ
# Draft check box label. Keep short.
pulls-field-draft = 下書きとして作成
# Close the form without sending. Keep short.
pulls-cancel = キャンセル
# The title is empty.
pulls-title-blank = タイトルを入力してください
# The title is too long.
pulls-title-long = タイトルは 256 文字以内にしてください
# The description is too long.
pulls-body-long = 説明は 64 KB 未満にしてください
# The wire refused the title or description for another rule.
pulls-not-accepted = このタイトルまたは説明は送信できません

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = プルリクエストを作成する前にブランチをプッシュしてください
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = ブランチのプッシュが拒否されました
# Refused by the forge; its own message is shown under this.
pulls-rejected = プルリクエストが拒否されました
# Refused for a reason this app does not know.
pulls-refused-unknown = プルリクエストは作成されませんでした

# A pull request's state, beside its icon. Keep short.
pulls-state-open = オープン
# A draft's state. Keep short.
pulls-state-draft = ドラフト
# A merged one's state. Keep short.
pulls-state-merged = マージ済み
# A closed one's state. Keep short.
pulls-state-closed = クローズ済み
# A state this app does not know. Keep short.
pulls-state-unknown = 不明

# Section title. Keep short.
pulls-checks = チェック
# Section title. Keep short.
pulls-activity = アクティビティ
# Checks headline: one failed.
pulls-checks-failure = 失敗したチェックがあります
# Checks headline: some still run.
pulls-checks-pending = 完了していないチェックがあります
# Checks headline: all passed.
pulls-checks-success = すべてのチェックに合格しました
# Checks headline: none reported.
pulls-checks-none = チェックなし
# Checks headline: not read yet.
pulls-checks-unknown = チェック結果はまだ読み込まれていません
# A count of failing checks. $count is a number.
pulls-count-failing = 失敗 { NUMBER($count) } 件
# A count of running checks. $count is a number.
pulls-count-pending = 実行中 { NUMBER($count) } 件
# A count of passed checks. $count is a number.
pulls-count-passed = 成功 { NUMBER($count) } 件
# More failing checks than listed.
pulls-checks-more = 表示されていない失敗したチェックがあります

# Review verdict. Keep short.
pulls-approved = 承認済み
# Review verdict. Keep short.
pulls-changes-requested = 変更が要求されました
# Review verdict. Keep short.
pulls-review-required = レビューが必要です
# Unresolved review threads. $count is a number.
pulls-unresolved = 未解決のスレッド { NUMBER($count) } 件

# Mergeability. Keep short.
pulls-merge-ready = マージできます
# Mergeability. Keep short.
pulls-merge-conflicts = ベースブランチと競合しています
# Mergeability. Keep short.
pulls-merge-blocked = ルールでブロックされています
# Mergeability. Keep short.
pulls-merge-unstable = 成功していないチェックがあります
# Mergeability. Keep short.
pulls-merge-behind = ベースブランチより遅れています
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = 未確認

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = { $host } で開く
# Read it from the forge now. Keep short.
pulls-refresh = 更新
# Empty view title.
pulls-empty-title = プルリクエストはまだありません
# Empty view description.
pulls-empty-description = このチェックアウトのプルリクエストを作成すると、ここに詳細が表示されます。

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = 成功
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = 失敗
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = 実行中

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = PRをマージ（スカッシュ）
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = PRをマージ（マージ）
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = PRをマージ（リベース）
# A merge entry while the merge runs. Keep short.
pulls-merging = PRをマージ中...
# Toast after the merge. Keep short.
pulls-merged = PRがマージされました
# Toast title when the merge failed. Keep short.
pulls-merge-failed = PRのマージに失敗しました
# Merge refused: the session has no pull request.
pulls-merge-missing = プルリクエストがまだないため、PRのマージは利用できません
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = このセッションのプルリクエストが #{ $number } に変わったため、マージできません
# Merge refused: already merged.
pulls-merge-already = プルリクエストはすでにマージされているため、PRのマージは利用できません
# Merge refused: closed.
pulls-merge-closed = プルリクエストがクローズされているため、PRのマージは利用できません
# Merge refused: a draft.
pulls-merge-draft = プルリクエストがまだドラフトのため、PRのマージは利用できません
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = 確認後に新しいコミットが追加されました。更新してからマージを再試行してください。
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = GitHub がマージ可能と報告するまでマージできません
# Merge refused: the repository does not allow the method.
pulls-merge-method = このリポジトリでは、この方法でマージできません
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = このリポジトリはマージキューを使用しているため、PRのマージはここでは利用できません
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = GitHub では、この方法で確認済みのコミットだけを正確にマージできません
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = GitHubが接続されていないため、PRのマージは現在利用できません
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = マージが拒否されました
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = プルリクエストはマージされませんでした
# Switch label in the pull request view. Keep it one line.
pulls-feedback = 失敗したチェックとレビューをセッションに送信
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = 表示
# The pane's words when the pull request could not be read.
pulls-pane-failed = gitの状態の更新に失敗しました。
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = 再試行
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = スキップ { NUMBER($count) } 件
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = チェック：{ $parts }（全 { NUMBER($total) } 件）
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = 失敗したチェック { $count } 件
# A group of checks still running. $count is a number.
pulls-group-pending = 実行中のチェック { $count } 件
# A group of passed checks. $count is a number.
pulls-group-passed = 成功したチェック { $count } 件
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = スキップしたチェック { $count } 件
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = 実行中（{ $duration } 経過）
# The pane's Activity when the pull request has none.
pulls-no-activity = まだアクティビティはありません
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = コメント済み
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = 承認済み
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = 変更をリクエスト
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = レビュー済み
# A review thread with no file, in its header.
pulls-thread-discussion = ディスカッションスレッド
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = 解決済み
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = 古い
# An activity card's age: under a minute.
pulls-age-now = たった今
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = { NUMBER($count) } 分前
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = { NUMBER($count) } 時間前
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = { NUMBER($count) } 日前
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = { NUMBER($count) } か月前
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = { NUMBER($count) } 年前
# A card whose author the forge did not name.
pulls-unknown-author = 不明
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = チャットに追加
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = 追加中…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = すべてチャットに追加
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = Git と { $forge } の状態を更新
# The refresh icon's name while it reads.
pulls-refreshing = 更新中
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = コピー
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = コメントの操作
# The name of the button that opens a review thread's menu.
pulls-thread-actions = スレッドの操作
