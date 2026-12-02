## A shell terminal's tab in a workspace pane (TRACKER 481/482), after Paseo's
## workspace.terminal and workspace.tabs strings. Short labels are buttons.

# Tab label of a terminal without a title (Paseo's workspace.tabs.fallback.terminal). Keep short.
terminal-tabs-fallback = Terminal

# The pane's centre when the terminal's machine is not connected (Paseo's workspace.terminal.hostDisconnected).
terminal-tabs-host-disconnected = El equipo anfitrión no está conectado

# The red line under the terminal when its program ended (Paseo's terminal stream "Terminal exited").
terminal-tabs-exited = La terminal terminó

# The red line under the terminal when its machine no longer has it (Paseo's "Terminal not found").
terminal-tabs-not-found = No se encontró la terminal

# The red line under the terminal when following it failed (Paseo's workspace.terminal.unableToSubscribe).
terminal-tabs-unable-to-subscribe = No se pudo recibir la salida de esta terminal

# Toast when a new terminal could not be opened; the machine's own words are not shown.
terminal-tabs-create-failed = No se pudo crear la terminal

# Close confirmation's title (Paseo's workspace.tabs.confirmations.closeTerminalTitle).
terminal-tabs-close-title = ¿Cerrar terminal?

# Close confirmation's message (Paseo's workspace.tabs.confirmations.closeTerminalMessage).
terminal-tabs-close-message = Cualquier proceso en ejecución en esta terminal se detendrá inmediatamente.

# Close confirmation's destructive button (Paseo's workspace.tabs.confirmations.close). Keep short.
terminal-tabs-close = Cerrar

# Close confirmation's dismiss button (Paseo's workspace.tabs.confirmations.cancel). Keep short.
terminal-tabs-cancel = Cancelar

# Find bar's field placeholder and its accessible name (Paseo's paneFind.placeholder).
terminal-tabs-find-placeholder = Buscar en el panel

# Find bar's previous match button (Paseo's paneFind.previous). Keep short.
terminal-tabs-find-previous = Coincidencia anterior

# Find bar's next match button (Paseo's paneFind.next). Keep short.
terminal-tabs-find-next = Siguiente coincidencia

# Find bar's close button (Paseo's paneFind.close). Keep short.
terminal-tabs-find-close = Cerrar búsqueda

# Find bar's counter when nothing matches (Paseo's paneFind.noMatches).
terminal-tabs-find-none = Sin coincidencias

# Find bar's counter with matches and none current (Paseo's paneFind.matches); total may end in "+".
terminal-tabs-find-total = Coincidencias: { $total }

# Find bar's counter: the current match of all (Paseo's paneFind.position); total may end in "+".
terminal-tabs-find-position = { $current } de { $total }

# Accessible name of the find bar's counter (Paseo's paneFind.results).
terminal-tabs-find-matches = Coincidencias

# Accessible name of the terminal's keyboard input (Paseo's native terminal input label).
terminal-tabs-input = Entrada de la terminal

# Settings > Terminal: the scrollback row's label (Paseo's settings.terminal.scrollback.label).
terminal-tabs-scrollback = Historial de terminal

# Settings > Terminal: the scrollback row's description (Paseo's settings.terminal.scrollback.description), with a
# word on memory (P3 app review note 3: a million lines is a lot of memory for each busy terminal).
terminal-tabs-scrollback-hint = Líneas que conserva la terminal integrada. Los valores altos consumen más memoria por terminal.

# Settings > Terminal: the scrollback field's accessible name (Paseo's settings.terminal.scrollback.accessibilityLabel).
terminal-tabs-scrollback-label = Líneas del historial de terminal

# A paste refused because more than 32 MiB already waits to go to the terminal (no Paseo source: Paseo has no bound;
# P3 app review note 1). Said once until a paste is taken again.
terminal-tabs-paste-too-large = No se pegó el contenido: ya hay más de 32 MiB pendientes de envío a esta terminal.
