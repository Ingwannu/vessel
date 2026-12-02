## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = 診断

# The report row and its dialog title. Keep short.
diagnostics-report-title = アプリの診断

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = 接続、マシン、エージェント、ログの情報を収集します

# Collect the report and open its dialog. Keep short.
diagnostics-run = 実行

# Copy the collected report. Keep short.
diagnostics-copy = コピー

# Collect the report again. Keep short.
diagnostics-refresh = 更新

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = 診断

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = 診断を実行中...

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = アプリ

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label }：実行中

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label }：完了

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label }：失敗

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = 診断をコピー

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = 診断を更新

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = 診断を更新中

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = 診断

# The dialog's body when nothing was collected.
diagnostics-agent-none = 利用可能な診断がありません

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = マシンに接続されていません。

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = ノードが操作を拒否しました（{ $code }）。

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = マシンから時間内に応答がありませんでした。

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = ノード


# The Overview row's title. Keep short.
diagnostics-log-title = ログファイル

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = ログパスが利用できません

# Copy the log's path. Keep short.
diagnostics-log-copy-path = パスをコピー

# Open the log's dialog. Keep short.
diagnostics-log-open = ログを開く

# The log dialog's title.
diagnostics-log-dialog = ノードのログ

# The dialog's contents when the file has no lines.
diagnostics-log-empty = （ログファイルは空です）

# The toast after the path was copied.
diagnostics-log-copied = ログパスをコピーしました。

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = ノードのログを読み込み中…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = このノードのログは、ノードを起動したターミナルに出力されます。

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = このノードはログを独自のファイルに保存していません。サービスマネージャーのジャーナルなどを確認してください。
