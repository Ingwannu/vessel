## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = Diagnóstico

# The report row and its dialog title. Keep short.
diagnostics-report-title = Diagnóstico de la aplicación

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = Recopila datos de la conexión, los equipos, los agentes y los registros

# Collect the report and open its dialog. Keep short.
diagnostics-run = Ejecutar

# Copy the collected report. Keep short.
diagnostics-copy = Copiar

# Collect the report again. Keep short.
diagnostics-refresh = Actualizar

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = diagnóstico

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = Ejecutando diagnóstico…

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = Aplicación

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label }: en curso

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label }: completado

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label }: falló

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = Copiar diagnóstico

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = Actualizar diagnóstico

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = Actualizando diagnóstico…

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = Diagnóstico

# The dialog's body when nothing was collected.
diagnostics-agent-none = No hay diagnóstico disponible

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = El equipo no está conectado.

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = El nodo rechazó la operación ({ $code }).

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = El equipo no respondió a tiempo.

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = Nodo


# The Overview row's title. Keep short.
diagnostics-log-title = Archivo de registro

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = Ruta de registro no disponible

# Copy the log's path. Keep short.
diagnostics-log-copy-path = Copiar ruta

# Open the log's dialog. Keep short.
diagnostics-log-open = Abrir registros

# The log dialog's title.
diagnostics-log-dialog = Registros del nodo

# The dialog's contents when the file has no lines.
diagnostics-log-empty = (El archivo de registro está vacío)

# The toast after the path was copied.
diagnostics-log-copied = Ruta de registro copiada.

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = Cargando registros del nodo…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = Este nodo escribe su registro en la terminal desde la que se inició.

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = Este nodo no conserva el registro como archivo propio. Puede estar, por ejemplo, en el diario del gestor de servicios.
