## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = Diagnósticos

# The report row and its dialog title. Keep short.
diagnostics-report-title = Diagnóstico do aplicativo

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = Coleta informações de conexões, máquinas, agentes e registros

# Collect the report and open its dialog. Keep short.
diagnostics-run = Executar

# Copy the collected report. Keep short.
diagnostics-copy = Copiar

# Collect the report again. Keep short.
diagnostics-refresh = Atualizar

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = diagnóstico

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = Executando diagnóstico...

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = Aplicativo

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label }: em andamento

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label }: concluído

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label }: falhou

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = Copiar diagnóstico

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = Atualizar diagnóstico

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = Atualizando diagnóstico

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = Diagnóstico

# The dialog's body when nothing was collected.
diagnostics-agent-none = Nenhum diagnóstico disponível

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = A máquina não está conectada.

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = O nó recusou a operação ({ $code }).

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = A máquina não respondeu a tempo.

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = Nó


# The Overview row's title. Keep short.
diagnostics-log-title = Arquivo de log

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = Caminho do log indisponível

# Copy the log's path. Keep short.
diagnostics-log-copy-path = Copiar caminho

# Open the log's dialog. Keep short.
diagnostics-log-open = Abrir logs

# The log dialog's title.
diagnostics-log-dialog = Registros do nó

# The dialog's contents when the file has no lines.
diagnostics-log-empty = (arquivo de log vazio)

# The toast after the path was copied.
diagnostics-log-copied = Caminho do log copiado.

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = Carregando os registros do nó…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = Este nó grava seu registro no terminal em que foi iniciado.

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = Este nó não mantém um arquivo de registro próprio. O registro pode estar no diário do gerenciador de serviços, por exemplo.
