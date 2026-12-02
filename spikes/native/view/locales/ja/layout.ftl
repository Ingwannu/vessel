## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = 新しいタブ
# Workspace tab or pane control; keep short.
layout-new-agent = 新しいエージェント
# Workspace tab or pane control; keep short.
layout-files = ファイル
# Workspace tab or pane control; keep short.
layout-changes = 変更
# Workspace tab or pane control; keep short.
layout-close = 閉じる
# Workspace tab or pane control; keep short.
layout-close-pane = ペインを閉じる
# Workspace tab or pane control; keep short.
layout-close-others = 他のタブを閉じる
# Workspace tab or pane control; keep short.
layout-close-left = 左のタブを閉じる
# Workspace tab or pane control; keep short.
layout-close-right = 右のタブを閉じる
# Workspace tab or pane control; keep short.
layout-split-right = 右にペインを分割
# Workspace tab or pane control; keep short.
layout-split-down = 下にペインを分割
# Workspace tab or pane control; keep short.
layout-copy-id = ID をコピー
# Workspace tab or pane control; keep short.
layout-copy-path = パスをコピー
# Workspace tab or pane control; keep short.
layout-rename = 名前を変更
# Workspace tab or pane control; keep short.
layout-reload = エージェントを再読み込み
# Workspace tab or pane control; keep short.
layout-tabs = タブ
# Workspace tab or pane control; keep short.
layout-menu = タブの操作
# Workspace tab or pane control; keep short.
layout-maximize = ペインを最大化
# Workspace tab or pane control; keep short.
layout-restore = ペインを元に戻す
# Workspace tab or pane control; keep short.
layout-promote = タブで開く
# Workspace tab or pane control; keep short.
layout-unavailable = ワークスペースの配置を復元できませんでした。
# Workspace tab or pane control; keep short.
layout-modified = 閉じる前にファイルの変更を保存するか破棄してください。
# Workspace tab or pane control; keep short.
layout-refused = この配置操作は利用できません。

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = このパネルはこのホストでは利用できません。

# Tab rename modal label or failure; retain user input.
layout-rename-field = タイトル
# Tab rename modal label or failure; retain user input.
layout-rename-save = 名前を変更
# Tab rename modal label or failure; retain user input.
layout-cancel = キャンセル
# Tab rename modal label or failure; retain user input.
layout-rename-busy = 名前を変更中…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = 名前を変更する前に、このホストに接続してください。
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = ホストから名前変更の確認がありませんでした。現在のタイトルを確認してから再試行してください。
# Tab rename modal label or failure; retain user input.
layout-rename-queue = リクエストキューが混み合っています。もう一度お試しください。
# Tab rename modal label or failure; retain user input.
layout-rename-failed = ホストが名前の変更を拒否しました。入力したタイトルは保持されています。
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = 名前の変更時にホストから予期しない結果が返されました。
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = このホストの識別情報が変わりました。元のセッションを開き直してから名前を変更してください。
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = その他のアクション
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = エージェント
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = ターミナル
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = 差分
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = ブラウザ
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = プルリクエスト
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = タブを切り替え（{ $count } 個開いています）
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = ワークスペースのタブ
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = 新しいターミナル
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = ワークスペースアクション
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = ワークスペースパスをコピー
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = エージェントIDをコピー
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = 上のタブを閉じる
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = 下のタブを閉じる
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = { $label } のメニューを開く
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = サイドパネルを開く
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = サイドパネルを閉じる
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = エージェントの名前を変更
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = 再開コマンドをコピー
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = ターミナルIDをコピー
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = ファイルパスをコピー
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = コピーしました：{ $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = エージェントID
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = ターミナルID
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = ファイルパス
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = 再開コマンド
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = ワークスペースパス
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = 再開IDが利用できません
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = 再開コマンドが利用できません
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = エージェントを再読み込み
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = スキル、MCP、ログイン状態を更新するためにエージェントを再読み込みします。
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = エージェントを再読み込み中...
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = エージェントを再読み込みしました
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = エージェントの再読み込みに失敗しました
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = ホストが接続されていません
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = 名前は必須です
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = 保存中...
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = 保存できません
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = ターミナルプロファイル
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = プロファイルを編集

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = ワークスペースの名前を変更
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = デフォルトに戻す
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = ワークスペース名
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = ワークスペース名を保存しました。
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = ワークスペース名の変更をホストで確認できませんでした。
