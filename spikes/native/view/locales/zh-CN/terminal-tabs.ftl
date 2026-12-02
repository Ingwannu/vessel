## A shell terminal's tab in a workspace pane (TRACKER 481/482), after Paseo's
## workspace.terminal and workspace.tabs strings. Short labels are buttons.

# Tab label of a terminal without a title (Paseo's workspace.tabs.fallback.terminal). Keep short.
terminal-tabs-fallback = 终端

# The pane's centre when the terminal's machine is not connected (Paseo's workspace.terminal.hostDisconnected).
terminal-tabs-host-disconnected = Host 未连接

# The red line under the terminal when its program ended (Paseo's terminal stream "Terminal exited").
terminal-tabs-exited = 终端已退出

# The red line under the terminal when its machine no longer has it (Paseo's "Terminal not found").
terminal-tabs-not-found = 未找到终端

# The red line under the terminal when following it failed (Paseo's workspace.terminal.unableToSubscribe).
terminal-tabs-unable-to-subscribe = 无法订阅 Terminal

# Toast when a new terminal could not be opened; the machine's own words are not shown.
terminal-tabs-create-failed = 无法创建终端

# Close confirmation's title (Paseo's workspace.tabs.confirmations.closeTerminalTitle).
terminal-tabs-close-title = 关闭 Terminal？

# Close confirmation's message (Paseo's workspace.tabs.confirmations.closeTerminalMessage).
terminal-tabs-close-message = 此 Terminal 中任何正在运行的进程都会立即停止。

# Close confirmation's destructive button (Paseo's workspace.tabs.confirmations.close). Keep short.
terminal-tabs-close = 关闭

# Close confirmation's dismiss button (Paseo's workspace.tabs.confirmations.cancel). Keep short.
terminal-tabs-cancel = 取消

# Find bar's field placeholder and its accessible name (Paseo's paneFind.placeholder).
terminal-tabs-find-placeholder = 在窗格中查找

# Find bar's previous match button (Paseo's paneFind.previous). Keep short.
terminal-tabs-find-previous = 上一个匹配项

# Find bar's next match button (Paseo's paneFind.next). Keep short.
terminal-tabs-find-next = 下一个匹配项

# Find bar's close button (Paseo's paneFind.close). Keep short.
terminal-tabs-find-close = 关闭查找

# Find bar's counter when nothing matches (Paseo's paneFind.noMatches).
terminal-tabs-find-none = 无匹配项

# Find bar's counter with matches and none current (Paseo's paneFind.matches); total may end in "+".
terminal-tabs-find-total = 有 { $total } 处匹配

# Find bar's counter: the current match of all (Paseo's paneFind.position); total may end in "+".
terminal-tabs-find-position = 第 { $current } 处，共 { $total } 处

# Accessible name of the find bar's counter (Paseo's paneFind.results).
terminal-tabs-find-matches = 查找结果

# Accessible name of the terminal's keyboard input (Paseo's native terminal input label).
terminal-tabs-input = 终端输入

# Settings > Terminal: the scrollback row's label (Paseo's settings.terminal.scrollback.label).
terminal-tabs-scrollback = 终端回滚

# Settings > Terminal: the scrollback row's description (Paseo's settings.terminal.scrollback.description), with a
# word on memory (P3 app review note 3: a million lines is a lot of memory for each busy terminal).
terminal-tabs-scrollback-hint = 内置终端缓冲区保留的行数。值越大，每个终端占用的内存越多。

# Settings > Terminal: the scrollback field's accessible name (Paseo's settings.terminal.scrollback.accessibilityLabel).
terminal-tabs-scrollback-label = 终端回滚行数

# A paste refused because more than 32 MiB already waits to go to the terminal (no Paseo source: Paseo has no bound;
# P3 app review note 1). Said once until a paste is taken again.
terminal-tabs-paste-too-large = 无法发送粘贴内容：此终端已有超过 32 MiB 的数据等待发送。
