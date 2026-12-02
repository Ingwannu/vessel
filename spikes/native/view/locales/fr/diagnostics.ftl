## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = Diagnostic

# The report row and its dialog title. Keep short.
diagnostics-report-title = Diagnostic de l’app

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = Recueillir les informations de connexion, de machine, d’agent et de journal

# Collect the report and open its dialog. Keep short.
diagnostics-run = Lancer

# Copy the collected report. Keep short.
diagnostics-copy = Copier

# Collect the report again. Keep short.
diagnostics-refresh = Actualiser

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = diagnostic

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = Exécution du diagnostic…

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = Application

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label } : en cours

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label } : terminé

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label } : échec

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = Copier le diagnostic

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = Actualiser le diagnostic

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = Actualisation du diagnostic

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = Diagnostic

# The dialog's body when nothing was collected.
diagnostics-agent-none = Aucun diagnostic disponible

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = La machine est déconnectée.

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = Le nœud a refusé l’opération ({ $code }).

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = La machine n’a pas répondu à temps.

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = Nœud


# The Overview row's title. Keep short.
diagnostics-log-title = Fichier journal

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = Chemin du journal indisponible

# Copy the log's path. Keep short.
diagnostics-log-copy-path = Copier le chemin

# Open the log's dialog. Keep short.
diagnostics-log-open = Ouvrir les journaux

# The log dialog's title.
diagnostics-log-dialog = Journaux du nœud

# The dialog's contents when the file has no lines.
diagnostics-log-empty = (le fichier journal est vide)

# The toast after the path was copied.
diagnostics-log-copied = Chemin du journal copié.

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = Chargement des journaux du nœud…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = Ce nœud écrit son journal dans le terminal depuis lequel il a démarré.

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = Ce nœud ne conserve pas son journal dans un fichier propre. Le journal peut se trouver, par exemple, dans celui du gestionnaire de services.
