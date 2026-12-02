## A shell terminal's tab in a workspace pane (TRACKER 481/482), after Paseo's
## workspace.terminal and workspace.tabs strings. Short labels are buttons.

# Tab label of a terminal without a title (Paseo's workspace.tabs.fallback.terminal). Keep short.
terminal-tabs-fallback = Terminal

# The pane's centre when the terminal's machine is not connected (Paseo's workspace.terminal.hostDisconnected).
terminal-tabs-host-disconnected = Host não está conectado

# The red line under the terminal when its program ended (Paseo's terminal stream "Terminal exited").
terminal-tabs-exited = Terminal encerrado

# The red line under the terminal when its machine no longer has it (Paseo's "Terminal not found").
terminal-tabs-not-found = Terminal não encontrado

# The red line under the terminal when following it failed (Paseo's workspace.terminal.unableToSubscribe).
terminal-tabs-unable-to-subscribe = Não foi possível assinar o terminal

# Toast when a new terminal could not be opened; the machine's own words are not shown.
terminal-tabs-create-failed = Não foi possível criar o terminal

# Close confirmation's title (Paseo's workspace.tabs.confirmations.closeTerminalTitle).
terminal-tabs-close-title = Fechar terminal?

# Close confirmation's message (Paseo's workspace.tabs.confirmations.closeTerminalMessage).
terminal-tabs-close-message = Qualquer processo em execução neste terminal será interrompido imediatamente.

# Close confirmation's destructive button (Paseo's workspace.tabs.confirmations.close). Keep short.
terminal-tabs-close = Fechar

# Close confirmation's dismiss button (Paseo's workspace.tabs.confirmations.cancel). Keep short.
terminal-tabs-cancel = Cancelar

# Find bar's field placeholder and its accessible name (Paseo's paneFind.placeholder).
terminal-tabs-find-placeholder = Buscar no painel

# Find bar's previous match button (Paseo's paneFind.previous). Keep short.
terminal-tabs-find-previous = Correspondência anterior

# Find bar's next match button (Paseo's paneFind.next). Keep short.
terminal-tabs-find-next = Próxima correspondência

# Find bar's close button (Paseo's paneFind.close). Keep short.
terminal-tabs-find-close = Fechar busca

# Find bar's counter when nothing matches (Paseo's paneFind.noMatches).
terminal-tabs-find-none = Nenhuma correspondência

# Find bar's counter with matches and none current (Paseo's paneFind.matches); total may end in "+".
terminal-tabs-find-total = Correspondências: { $total }

# Find bar's counter: the current match of all (Paseo's paneFind.position); total may end in "+".
terminal-tabs-find-position = { $current } de { $total }

# Accessible name of the find bar's counter (Paseo's paneFind.results).
terminal-tabs-find-matches = Correspondências

# Accessible name of the terminal's keyboard input (Paseo's native terminal input label).
terminal-tabs-input = Entrada do terminal

# Settings > Terminal: the scrollback row's label (Paseo's settings.terminal.scrollback.label).
terminal-tabs-scrollback = Scrollback do terminal

# Settings > Terminal: the scrollback row's description (Paseo's settings.terminal.scrollback.description), with a
# word on memory (P3 app review note 3: a million lines is a lot of memory for each busy terminal).
terminal-tabs-scrollback-hint = Linhas mantidas no histórico do terminal integrado. Valores maiores usam mais memória por terminal.

# Settings > Terminal: the scrollback field's accessible name (Paseo's settings.terminal.scrollback.accessibilityLabel).
terminal-tabs-scrollback-label = Linhas do scrollback do terminal

# A paste refused because more than 32 MiB already waits to go to the terminal (no Paseo source: Paseo has no bound;
# P3 app review note 1). Said once until a paste is taken again.
terminal-tabs-paste-too-large = O texto não foi colado: já há mais de 32 MiB aguardando envio para este terminal.
