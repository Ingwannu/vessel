## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = 诊断

# The report row and its dialog title. Keep short.
diagnostics-report-title = 应用诊断

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = 收集连接、机器、代理和日志详情

# Collect the report and open its dialog. Keep short.
diagnostics-run = 运行

# Copy the collected report. Keep short.
diagnostics-copy = 复制

# Collect the report again. Keep short.
diagnostics-refresh = 刷新

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = 诊断

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = 正在运行诊断...

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = 应用

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label }：正在运行

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label }：已完成

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label }：失败

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = 复制诊断

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = 刷新诊断

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = 正在刷新诊断

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = 诊断

# The dialog's body when nothing was collected.
diagnostics-agent-none = 没有可用诊断

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = 机器未连接。

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = 节点拒绝了操作（{ $code }）。

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = 机器未在规定时间内响应。

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = 节点


# The Overview row's title. Keep short.
diagnostics-log-title = 日志文件

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = 日志路径不可用

# Copy the log's path. Keep short.
diagnostics-log-copy-path = 复制路径

# Open the log's dialog. Keep short.
diagnostics-log-open = 打开日志

# The log dialog's title.
diagnostics-log-dialog = 节点日志

# The dialog's contents when the file has no lines.
diagnostics-log-empty = （日志文件为空）

# The toast after the path was copied.
diagnostics-log-copied = 日志路径已复制。

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = 正在加载节点日志…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = 此节点将日志写入启动时所用的终端。

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = 此节点未将日志保存在独立文件中。日志可能位于服务管理器的日志记录中。
