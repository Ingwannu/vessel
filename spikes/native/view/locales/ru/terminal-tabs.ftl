## A shell terminal's tab in a workspace pane (TRACKER 481/482), after Paseo's
## workspace.terminal and workspace.tabs strings. Short labels are buttons.

# Tab label of a terminal without a title (Paseo's workspace.tabs.fallback.terminal). Keep short.
terminal-tabs-fallback = Терминал

# The pane's centre when the terminal's machine is not connected (Paseo's workspace.terminal.hostDisconnected).
terminal-tabs-host-disconnected = Хост не подключён

# The red line under the terminal when its program ended (Paseo's terminal stream "Terminal exited").
terminal-tabs-exited = Терминал завершил работу

# The red line under the terminal when its machine no longer has it (Paseo's "Terminal not found").
terminal-tabs-not-found = Терминал не найден

# The red line under the terminal when following it failed (Paseo's workspace.terminal.unableToSubscribe).
terminal-tabs-unable-to-subscribe = Не удалось подключиться к терминалу

# Toast when a new terminal could not be opened; the machine's own words are not shown.
terminal-tabs-create-failed = Не удалось создать терминал

# Close confirmation's title (Paseo's workspace.tabs.confirmations.closeTerminalTitle).
terminal-tabs-close-title = Закрыть терминал?

# Close confirmation's message (Paseo's workspace.tabs.confirmations.closeTerminalMessage).
terminal-tabs-close-message = Любой запущенный процесс в этом терминале будет немедленно остановлен.

# Close confirmation's destructive button (Paseo's workspace.tabs.confirmations.close). Keep short.
terminal-tabs-close = Закрыть

# Close confirmation's dismiss button (Paseo's workspace.tabs.confirmations.cancel). Keep short.
terminal-tabs-cancel = Отмена

# Find bar's field placeholder and its accessible name (Paseo's paneFind.placeholder).
terminal-tabs-find-placeholder = Найти в панели

# Find bar's previous match button (Paseo's paneFind.previous). Keep short.
terminal-tabs-find-previous = Предыдущее совпадение

# Find bar's next match button (Paseo's paneFind.next). Keep short.
terminal-tabs-find-next = Следующее совпадение

# Find bar's close button (Paseo's paneFind.close). Keep short.
terminal-tabs-find-close = Закрыть поиск

# Find bar's counter when nothing matches (Paseo's paneFind.noMatches).
terminal-tabs-find-none = Нет совпадений

# Find bar's counter with matches and none current (Paseo's paneFind.matches); total may end in "+".
terminal-tabs-find-total = Совпадений: { $total }

# Find bar's counter: the current match of all (Paseo's paneFind.position); total may end in "+".
terminal-tabs-find-position = { $current } из { $total }

# Accessible name of the find bar's counter (Paseo's paneFind.results).
terminal-tabs-find-matches = Совпадения

# Accessible name of the terminal's keyboard input (Paseo's native terminal input label).
terminal-tabs-input = Ввод в терминал

# Settings > Terminal: the scrollback row's label (Paseo's settings.terminal.scrollback.label).
terminal-tabs-scrollback = Буфер прокрутки терминала

# Settings > Terminal: the scrollback row's description (Paseo's settings.terminal.scrollback.description), with a
# word on memory (P3 app review note 3: a million lines is a lot of memory for each busy terminal).
terminal-tabs-scrollback-hint = Количество строк в буфере встроенного терминала. Большие значения увеличивают потребление памяти каждым терминалом.

# Settings > Terminal: the scrollback field's accessible name (Paseo's settings.terminal.scrollback.accessibilityLabel).
terminal-tabs-scrollback-label = Количество строк в буфере прокрутки терминала

# A paste refused because more than 32 MiB already waits to go to the terminal (no Paseo source: Paseo has no bound;
# P3 app review note 1). Said once until a paste is taken again.
terminal-tabs-paste-too-large = Вставка не отправлена: в очереди этого терминала уже больше 32 МиБ данных.
