## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = Диагностика

# The report row and its dialog title. Keep short.
diagnostics-report-title = Диагностика приложения

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = Сбор сведений о подключении, машинах, агентах и журналах

# Collect the report and open its dialog. Keep short.
diagnostics-run = Запустить

# Copy the collected report. Keep short.
diagnostics-copy = Копировать

# Collect the report again. Keep short.
diagnostics-refresh = Обновить

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = диагностика

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = Выполняется диагностика...

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = Приложение

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label }: выполняется

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label }: готово

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label }: ошибка

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = Скопировать результаты диагностики

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = Обновить диагностику

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = Диагностика обновляется

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = Диагностика

# The dialog's body when nothing was collected.
diagnostics-agent-none = Диагностика недоступна

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = Машина не подключена.

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = Узел отклонил операцию ({ $code }).

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = Машина не ответила вовремя.

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = Узел


# The Overview row's title. Keep short.
diagnostics-log-title = Файл журнала

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = Путь к журналу недоступен

# Copy the log's path. Keep short.
diagnostics-log-copy-path = Копировать путь

# Open the log's dialog. Keep short.
diagnostics-log-open = Открыть журналы

# The log dialog's title.
diagnostics-log-dialog = Журналы узла

# The dialog's contents when the file has no lines.
diagnostics-log-empty = (файл журнала пуст)

# The toast after the path was copied.
diagnostics-log-copied = Путь к журналу скопирован.

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = Загрузка журналов узла…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = Этот узел пишет журнал в терминал, из которого был запущен.

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = Узел не хранит журнал в отдельном файле. Он может быть в журнале диспетчера служб.
