## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = 分叉消息
# Our node's one fork target. Keep short.
fork-in-new-session = 在新会话中分支
# Heading above a fork that never held a conversation.
fork-empty-heading = 分支未启动
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = 代理没有从所选位置创建分支。此会话无法继续。请移除它后重试。
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = 此代理无法创建对话分支。此会话无法继续。
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = 移除
# First line of a fork; title is the origin's session title.
fork-from-title = 分支自“{ $title }”
# First line when the source's title is unknown or blank.
fork-from-other = 分支自另一会话

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = 无法从所选位置创建分支。请选择另一轮后重试。

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = 此设备无权为此对话创建分支。

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = 请先更新此设备和机器上的 Vessel，再创建分支。

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = 此对话已不可用。

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = 暂时无法为此对话创建分支。请重新打开后重试。

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = 此代理无法创建对话分支。

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = 机器上未安装此对话所用的代理。

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = 无法启动代理以创建对话分支。请重试。

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = 机器暂时无法为此对话创建分支。请稍后重试。

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = 无法确认分支已创建。请先检查会话列表，再重试。

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = 创建分支所用的源对话已移除。

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = 此设备无权读取源对话。

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = 请更新此设备和机器上的 Vessel，以读取源对话。

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = 机器不可用。请重新打开会话，以重试读取源对话。

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = 无法读取源对话。请重新打开会话后重试。

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = 代理未能启动分支。此会话无法继续。请移除它后重试。
