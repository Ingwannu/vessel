## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = 新建标签页
# Workspace tab or pane control; keep short.
layout-new-agent = 新建 Agent
# Workspace tab or pane control; keep short.
layout-files = 文件
# Workspace tab or pane control; keep short.
layout-changes = 更改
# Workspace tab or pane control; keep short.
layout-close = 关闭
# Workspace tab or pane control; keep short.
layout-close-pane = 关闭窗格
# Workspace tab or pane control; keep short.
layout-close-others = 关闭其他标签
# Workspace tab or pane control; keep short.
layout-close-left = 关闭左侧标签
# Workspace tab or pane control; keep short.
layout-close-right = 关闭右侧标签
# Workspace tab or pane control; keep short.
layout-split-right = 向右拆分窗格
# Workspace tab or pane control; keep short.
layout-split-down = 向下拆分窗格
# Workspace tab or pane control; keep short.
layout-copy-id = 复制 ID
# Workspace tab or pane control; keep short.
layout-copy-path = 复制路径
# Workspace tab or pane control; keep short.
layout-rename = 重命名
# Workspace tab or pane control; keep short.
layout-reload = 重新加载 Agent
# Workspace tab or pane control; keep short.
layout-tabs = 标签页
# Workspace tab or pane control; keep short.
layout-menu = 标签页操作
# Workspace tab or pane control; keep short.
layout-maximize = 最大化窗格
# Workspace tab or pane control; keep short.
layout-restore = 还原窗格
# Workspace tab or pane control; keep short.
layout-promote = 作为标签页打开
# Workspace tab or pane control; keep short.
layout-unavailable = 无法恢复工作区布局。
# Workspace tab or pane control; keep short.
layout-modified = 关闭前，请保存或放弃文件的修改。
# Workspace tab or pane control; keep short.
layout-refused = 此布局操作不可用。

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = 此主机上无法使用此面板。

# Tab rename modal label or failure; retain user input.
layout-rename-field = 标题
# Tab rename modal label or failure; retain user input.
layout-rename-save = 重命名
# Tab rename modal label or failure; retain user input.
layout-cancel = 取消
# Tab rename modal label or failure; retain user input.
layout-rename-busy = 正在重命名…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = 请先连接此主机，再重命名。
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = 主机未确认重命名。请先检查当前标题，再重试。
# Tab rename modal label or failure; retain user input.
layout-rename-queue = 请求队列正忙。请重试。
# Tab rename modal label or failure; retain user input.
layout-rename-failed = 主机拒绝了重命名。输入的标题仍然保留。
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = 主机返回了意外的重命名结果。
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = 此主机的标识已更改。请重新打开原会话，再重命名。
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = 更多操作
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = 代理
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = 终端
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = 差异
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = 浏览器
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = 拉取请求
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = 切换标签页（已打开 { $count } 个）
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = Workspace 标签
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = 新建终端
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = Workspace 操作
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = 复制 workspace 路径
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = 复制 Agent ID
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = 关闭上方标签
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = 关闭下方标签
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = 打开 { $label } 的菜单
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = 打开侧边面板
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = 关闭侧边面板
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = 重命名 Agent
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = 复制恢复命令
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = 复制 Terminal ID
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = 复制文件路径
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = 已复制：{ $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = 代理 ID
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = 终端 ID
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = 文件路径
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = 恢复命令
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = Workspace 路径
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = 恢复 ID 不可用
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = 恢复命令不可用
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = 重新加载 Agent
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = 重新加载 Agent 以更新 skills、MCPs 或登录状态。
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = 正在重新加载 Agent...
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = 已重新加载 Agent
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = 重新加载 Agent 失败
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = Host 未连接
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = 名称必填
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = 正在保存…
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = 无法保存
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = 终端配置
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = 编辑配置

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = 重命名 workspace
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = 重置为默认
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = 工作区名称
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = 工作区名称已保存。
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = 主机未确认工作区名称的更改。
