## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = 插件

# Warning title at the top of the page. No values.
plugins-trusted-title = 请只使用可信的插件

# Warning text under its title. No values.
plugins-trusted-description = 插件在此机器上运行时没有沙箱隔离。请只安装你信任的代码。

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = 启用插件

# Hint under the machine-wide switch. No values.
plugins-global-hint = 所有已配置插件的总开关

# Label above the install field; keep short. No values.
plugins-source-label = 插件来源

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = 此机器上的文件夹（~/… 或 /…）

# Button that installs the field's source; keep short. No values.
plugins-install = 安装插件

# The install button while it installs; keep short. No values.
plugins-installing = 正在安装...

# Status badge of a running plugin; keep short. No values.
plugins-status-running = 正在运行

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = 已禁用

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = 失败

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = { $id } 的操作

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }：启用

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }：停用

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = 重新加载

# The reload row while it reloads; keep short. No values.
plugins-reloading = 正在重新加载…

# Status and reload action for an open plugin settings document.
plugins-document-loading = 正在加载设置...

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = 正在保存设置…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = 无法读取设置文档。

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = 重新加载设置

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = 移除

# The remove row while it removes; keep short. No values.
plugins-removing = 正在移除...

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = 日志

# Note after an install. $id is the installation made.
plugins-installed = 已安装 { $id }

# Note after a reload.
plugins-reloaded = 已重新加载 { $id }

# Note after a plugin's switch was turned on.
plugins-enabled = 已启用 { $id }

# Note after a plugin's switch was turned off.
plugins-disabled = 已停用 { $id }

# Note after a removal.
plugins-removed = 已移除 { $id }

# Note after a removal was cancelled.
plugins-kept = 已保留 { $id }

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = 插件已启用

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = 插件已停用

# Title of the removal question.
plugins-remove-title = 移除 { $id }？

# Text of the removal question. No values.
plugins-remove-message = 将移除配置，并保留源文件夹。

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = 取消

# Warning title while the machine is not connected. No values.
plugins-offline-title = 插件主机已离线

# Warning text under it. No values.
plugins-offline-description = 请重新连接此机器以管理其插件。

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = 请更新此机器以管理插件

# Shown while the list is first read. No values.
plugins-loading = 正在加载插件…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = 无法加载插件

# Button that reads the list again; keep short. No values.
plugins-retry = 重试

# Shown when nothing is installed. No values.
plugins-empty = 没有已配置的插件

# A row's source line. $path is the directory on the machine.
plugins-directory = 文件夹：{ $path }

# Title of a plugin's logs dialog.
plugins-logs-title = 日志：{ $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = 正在加载日志…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = 刷新

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = 正在刷新…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = 无法加载插件日志

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = 插件尚无输出

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = 机器未连接。请确认机器已开机且正在运行 Vessel。

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = 收到响应前连接已断开。操作可能已经完成。

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = 机器未在规定时间内响应。操作可能已经完成。

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = 该机器运行的是旧版 Vessel。请更新后再使用此功能。

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = 机器拒绝了操作（{ $code }）。

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = 插件所在的机器已离线。

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = 此插件界面不可用。

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = 关闭插件

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = 关闭

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = 更改此设置需要 { $machine } 的管理员权限。

plugins-paseo-installations-failed = 无法加载已配置的插件

plugins-paseo-catalog-failed = 无法加载守护进程的扩展目录

plugins-paseo-empty = 此主机上没有找到插件

plugins-paseo-client-bundle = 可在 Electron 中使用的客户端包

plugins-paseo-daemon-only = 仅在守护进程中运行的插件

plugins-paseo-catalog-entry = 由守护进程发布

plugins-paseo-back = 返回插件列表

plugins-paseo-stdout = 标准输出

plugins-paseo-stderr = 标准错误

plugins-paseo-enable-action = 启用

plugins-paseo-disable-action = 停用

plugins-paseo-changing = 正在更改插件…

plugins-paseo-change-refused = 守护进程拒绝了插件更改。

plugins-paseo-change-unconfirmed = 无法确认插件更改。请查看插件的当前状态。

plugins-paseo-native-host-agents = 主机上的智能体

plugins-paseo-native-workspace-sidebar = 示例工作区

plugins-paseo-native-counter = 插件计数器

plugins-paseo-native-list-agents = 列出所选主机上的智能体

plugins-paseo-native-agent-count = 此主机返回的智能体数量：{ $count }

plugins-paseo-native-page-count = 第一页的智能体数量：{ $count }

plugins-paseo-native-increment = RPC 计数器：{ $value }

plugins-paseo-native-choose-workspace = 请打开一个工作区以使用此插件面板。

plugins-paseo-native-request-pending = 正在等待守护进程响应…

plugins-paseo-native-read-failed = 无法完成插件请求。

plugins-paseo-native-projects = 项目

plugins-paseo-native-workspaces = 工作区

plugins-paseo-native-choose-project = 请选择一个项目。

plugins-paseo-native-no-projects = 此主机上没有项目。

plugins-paseo-native-no-workspaces = 此项目中没有活跃的工作区。

plugins-paseo-native-more = 加载更多工作区

plugins-paseo-market-absolute-path = 请输入主机上目录的绝对路径。

plugins-paseo-market-activated = 此主机已启用插件。

plugins-paseo-market-confirm-host = 信任并启用插件

plugins-paseo-market-confirm-install = 信任并安装

plugins-paseo-market-conflict = 主机上的设置已更改。请重新加载设置后再保存。

plugins-paseo-market-directory = 从目录安装

plugins-paseo-market-display = 显示设置

plugins-paseo-market-display-title = 标题

plugins-paseo-market-electron = 请在 Electron 中打开此插件的页面和设置。

plugins-paseo-market-empty = 此主机的插件库中没有插件。

plugins-paseo-market-failed = 插件请求失败。

plugins-paseo-market-gallery = 插件库

plugins-paseo-market-group = 分组依据

plugins-paseo-market-group-none = 不分组

plugins-paseo-market-hide-metadata = 隐藏元数据

plugins-paseo-market-host-off = 此主机的插件功能已关闭。

plugins-paseo-market-host-trust = 启用插件后，所有已启用的插件都可在此主机上运行受信任的代码。

plugins-paseo-market-inspect = 检查目录

plugins-paseo-market-installed = 主机已确认安装。

plugins-paseo-market-invalid-display = 请输入 1 至 40 个字符的标题，并检查显示设置。

plugins-paseo-market-open = 打开

plugins-paseo-market-path = 主机上目录的绝对路径

plugins-paseo-market-pending = 正在等待主机响应…

plugins-paseo-market-permission = 主机拒绝了权限。请使用经过授权的管理员连接。

plugins-paseo-market-reload-failed = 插件未能进入运行状态。请查看其日志。

plugins-paseo-market-reloaded = 主机已重新加载插件。

plugins-paseo-market-reviewed = 注册库审核日期

plugins-paseo-market-save = 保存设置

plugins-paseo-market-saved = 设置已保存。

plugins-paseo-market-show-metadata = 显示元数据

plugins-paseo-market-unavailable = 此主机未通告此插件功能。

plugins-paseo-market-uncertain = 主机没有确认更改。请在需要时重新连接，并在重试前刷新已安装插件列表。
