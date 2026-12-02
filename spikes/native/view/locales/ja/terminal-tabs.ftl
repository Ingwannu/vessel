## A shell terminal's tab in a workspace pane (TRACKER 481/482), after Paseo's
## workspace.terminal and workspace.tabs strings. Short labels are buttons.

# Tab label of a terminal without a title (Paseo's workspace.tabs.fallback.terminal). Keep short.
terminal-tabs-fallback = ターミナル

# The pane's centre when the terminal's machine is not connected (Paseo's workspace.terminal.hostDisconnected).
terminal-tabs-host-disconnected = ホストが接続されていません

# The red line under the terminal when its program ended (Paseo's terminal stream "Terminal exited").
terminal-tabs-exited = ターミナルが終了しました

# The red line under the terminal when its machine no longer has it (Paseo's "Terminal not found").
terminal-tabs-not-found = ターミナルが見つかりません

# The red line under the terminal when following it failed (Paseo's workspace.terminal.unableToSubscribe).
terminal-tabs-unable-to-subscribe = ターミナルに接続できません

# Toast when a new terminal could not be opened; the machine's own words are not shown.
terminal-tabs-create-failed = ターミナルを作成できませんでした

# Close confirmation's title (Paseo's workspace.tabs.confirmations.closeTerminalTitle).
terminal-tabs-close-title = ターミナルを閉じますか？

# Close confirmation's message (Paseo's workspace.tabs.confirmations.closeTerminalMessage).
terminal-tabs-close-message = このターミナルで実行中のプロセスはすぐに停止されます。

# Close confirmation's destructive button (Paseo's workspace.tabs.confirmations.close). Keep short.
terminal-tabs-close = 閉じる

# Close confirmation's dismiss button (Paseo's workspace.tabs.confirmations.cancel). Keep short.
terminal-tabs-cancel = キャンセル

# Find bar's field placeholder and its accessible name (Paseo's paneFind.placeholder).
terminal-tabs-find-placeholder = ペイン内を検索

# Find bar's previous match button (Paseo's paneFind.previous). Keep short.
terminal-tabs-find-previous = 前の一致

# Find bar's next match button (Paseo's paneFind.next). Keep short.
terminal-tabs-find-next = 次の一致

# Find bar's close button (Paseo's paneFind.close). Keep short.
terminal-tabs-find-close = 検索を閉じる

# Find bar's counter when nothing matches (Paseo's paneFind.noMatches).
terminal-tabs-find-none = 一致なし

# Find bar's counter with matches and none current (Paseo's paneFind.matches); total may end in "+".
terminal-tabs-find-total = 一致 { $total } 件

# Find bar's counter: the current match of all (Paseo's paneFind.position); total may end in "+".
terminal-tabs-find-position = { $total } 件中 { $current } 件目

# Accessible name of the find bar's counter (Paseo's paneFind.results).
terminal-tabs-find-matches = 検索結果

# Accessible name of the terminal's keyboard input (Paseo's native terminal input label).
terminal-tabs-input = ターミナルへの入力

# Settings > Terminal: the scrollback row's label (Paseo's settings.terminal.scrollback.label).
terminal-tabs-scrollback = ターミナルスクロールバック

# Settings > Terminal: the scrollback row's description (Paseo's settings.terminal.scrollback.description), with a
# word on memory (P3 app review note 3: a million lines is a lot of memory for each busy terminal).
terminal-tabs-scrollback-hint = 内蔵ターミナルのバッファーに保持する行数です。値を増やすと、ターミナルごとに多くのメモリを使用します。

# Settings > Terminal: the scrollback field's accessible name (Paseo's settings.terminal.scrollback.accessibilityLabel).
terminal-tabs-scrollback-label = ターミナルスクロールバック行数

# A paste refused because more than 32 MiB already waits to go to the terminal (no Paseo source: Paseo has no bound;
# P3 app review note 1). Said once until a paste is taken again.
terminal-tabs-paste-too-large = このターミナルには 32 MiB を超える送信待ちデータがあるため、貼り付けを送信できませんでした。
