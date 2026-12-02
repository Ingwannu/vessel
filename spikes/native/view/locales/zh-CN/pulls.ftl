## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = 创建 PR
# The entry while the request runs. Keep short.
pulls-creating = 正在创建 PR...
# Toast after the pull request was made. Keep short.
pulls-created = PR 已创建
# Toast when one was already open for the branch. Keep short.
pulls-existing = 此分支已有打开的拉取请求
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = 查看 PR
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = 拉取请求
# Toast title when making it failed. Keep short.
pulls-failed = 创建 PR 失败

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = 无法创建 PR，因为此分支还没有新的 commit
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = 未选择分支，无法创建拉取请求
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = 此分支没有 GitHub 远程仓库，无法创建拉取请求
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = { $host } 未连接，暂时无法创建拉取请求
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = 此机器尚未登录 { $host }，无法创建拉取请求。请在机器上运行 gh auth login。
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = { $host } 拒绝了此机器的登录，无法创建拉取请求
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = { $host } 限制了请求，暂时无法创建拉取请求。请稍后重试。
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = 无法连接 { $host }，暂时无法创建拉取请求
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = 此机器跟踪的拉取请求数量已达到上限
# Why Create PR is unavailable: the session ended.
pulls-ended = 此会话已结束，无法创建拉取请求
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = 暂时无法创建拉取请求

# The form's title. Keep short.
pulls-form-title = 创建拉取请求
# Title field label. Keep short.
pulls-field-title = 标题
# Description field label. Keep short.
pulls-field-body = 描述
# Base branch field label. Keep short.
pulls-field-base = 目标分支
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = 默认分支
# Draft check box label. Keep short.
pulls-field-draft = 创建为草稿
# Close the form without sending. Keep short.
pulls-cancel = 取消
# The title is empty.
pulls-title-blank = 请输入标题
# The title is too long.
pulls-title-long = 标题不能超过 256 个字符
# The description is too long.
pulls-body-long = 描述必须小于 64 KB
# The wire refused the title or description for another rule.
pulls-not-accepted = 无法发送此标题或描述

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = 请先推送此分支，再创建拉取请求
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = 分支推送被拒绝
# Refused by the forge; its own message is shown under this.
pulls-rejected = 拉取请求被拒绝
# Refused for a reason this app does not know.
pulls-refused-unknown = 拉取请求未创建

# A pull request's state, beside its icon. Keep short.
pulls-state-open = 已打开
# A draft's state. Keep short.
pulls-state-draft = 草稿
# A merged one's state. Keep short.
pulls-state-merged = 已合并
# A closed one's state. Keep short.
pulls-state-closed = 已关闭
# A state this app does not know. Keep short.
pulls-state-unknown = 未知

# Section title. Keep short.
pulls-checks = 检查
# Section title. Keep short.
pulls-activity = 动态
# Checks headline: one failed.
pulls-checks-failure = 部分检查未通过
# Checks headline: some still run.
pulls-checks-pending = 部分检查尚未完成
# Checks headline: all passed.
pulls-checks-success = 所有检查均已通过
# Checks headline: none reported.
pulls-checks-none = 没有检查
# Checks headline: not read yet.
pulls-checks-unknown = 尚未读取检查结果
# A count of failing checks. $count is a number.
pulls-count-failing = { NUMBER($count) } 项失败
# A count of running checks. $count is a number.
pulls-count-pending = { NUMBER($count) } 项进行中
# A count of passed checks. $count is a number.
pulls-count-passed = { NUMBER($count) } 项通过
# More failing checks than listed.
pulls-checks-more = 还有未列出的失败检查

# Review verdict. Keep short.
pulls-approved = 已批准
# Review verdict. Keep short.
pulls-changes-requested = 已请求更改
# Review verdict. Keep short.
pulls-review-required = 需要审查
# Unresolved review threads. $count is a number.
pulls-unresolved = { NUMBER($count) } 条未解决的讨论

# Mergeability. Keep short.
pulls-merge-ready = 可以合并
# Mergeability. Keep short.
pulls-merge-conflicts = 与目标分支冲突
# Mergeability. Keep short.
pulls-merge-blocked = 被规则阻止
# Mergeability. Keep short.
pulls-merge-unstable = 有未通过的检查
# Mergeability. Keep short.
pulls-merge-behind = 落后于目标分支
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = 尚不明确

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = 在 { $host } 中打开
# Read it from the forge now. Keep short.
pulls-refresh = 刷新
# Empty view title.
pulls-empty-title = 尚无拉取请求
# Empty view description.
pulls-empty-description = 为此检出创建拉取请求后，可在此处查看其详情。

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = 已通过
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = 失败
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = 进行中

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = 压缩提交并合并
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = 创建合并提交
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = 变基并合并
# A merge entry while the merge runs. Keep short.
pulls-merging = 正在 merge PR...
# Toast after the merge. Keep short.
pulls-merged = PR 已 merge
# Toast title when the merge failed. Keep short.
pulls-merge-failed = Merge PR 失败
# Merge refused: the session has no pull request.
pulls-merge-missing = 无法 merge PR，因为还没有 pull request
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = 此会话的拉取请求已变为 #{ $number }，无法合并
# Merge refused: already merged.
pulls-merge-already = 无法 merge PR，因为 pull request 已 merge
# Merge refused: closed.
pulls-merge-closed = 无法 merge PR，因为 pull request 已关闭
# Merge refused: a draft.
pulls-merge-draft = 无法 merge PR，因为 pull request 仍是 draft
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = 上次查看后分支出现了新提交。请先刷新，再重试合并。
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = GitHub 确认拉取请求可以合并后，才能执行合并
# Merge refused: the repository does not allow the method.
pulls-merge-method = 此仓库不允许使用该合并方式
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = 此处无法 merge PR，因为此 repository 使用 merge queue
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = GitHub 无法用此方式准确合并你已查看的提交
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = 当前无法 merge PR，因为 GitHub 未连接
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = 合并被拒绝
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = 拉取请求未合并
# Switch label in the pull request view. Keep it one line.
pulls-feedback = 将失败的检查和审查意见发送到会话
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = 查看
# The pane's words when the pull request could not be read.
pulls-pane-failed = 刷新 git 状态失败。
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = 重试
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = { NUMBER($count) } 项已跳过
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = 检查：{ $parts }（共 { NUMBER($total) } 项）
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = { $count } 项失败的检查
# A group of checks still running. $count is a number.
pulls-group-pending = { $count } 项进行中的检查
# A group of passed checks. $count is a number.
pulls-group-passed = { $count } 项通过的检查
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = { $count } 项已跳过的检查
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = 已运行 { $duration }
# The pane's Activity when the pull request has none.
pulls-no-activity = 暂无动态
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = 已评论
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = 已批准
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = 请求修改
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = 已审查
# A review thread with no file, in its header.
pulls-thread-discussion = 讨论主题
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = 已解决
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = 已过时
# An activity card's age: under a minute.
pulls-age-now = 刚刚
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = { NUMBER($count) } 分钟前
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = { NUMBER($count) } 小时前
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = { NUMBER($count) } 天前
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = { NUMBER($count) } 个月前
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = { NUMBER($count) } 年前
# A card whose author the forge did not name.
pulls-unknown-author = 未知
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = 添加到聊天
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = 正在添加…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = 全部添加到聊天
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = 刷新 Git 和 { $forge } 的状态
# The refresh icon's name while it reads.
pulls-refreshing = 正在刷新
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = 复制
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = 评论操作
# The name of the button that opens a review thread's menu.
pulls-thread-actions = 讨论串操作
