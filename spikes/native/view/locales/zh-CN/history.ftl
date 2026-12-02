## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = 导入会话
# The sheet's first page when no machine is in context: choose one.
history-choose-host = 从主机导入
# Placeholder of the first page's search over machines.
history-search-hosts = 搜索 Hosts...
# The first page when no machine matches its search.
history-no-hosts = 没有匹配的主机
# Shown when no machine is connected.
history-connect-host = 连接到 Host 以导入会话
# Placeholder of the sheet's search over the listed sessions.
history-search = 搜索会话...
# The line under the title when the list covers the whole machine.
history-scope-host = { $host } 上的会话
# The line under the title when the list covers the current folder only.
history-scope-workspace = 此 workspace
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = 显示全部
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = 全部
# Title of the provider filter's list on a phone.
history-filter-title = 按提供方筛选
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = 筛选：{ $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = 刷新会话
# Shown while the first sessions are read.
history-loading = 正在加载最近会话...
# The machine has no agent that can list its sessions.
history-no-providers = 没有已启用的可导入 Provider。
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = 无法加载 { $provider } 的会话
# The button that reads one failed agent again. Keep short.
history-retry = 重试
# The pressed session could not be imported.
history-failed-import = 无法导入所选会话。
# The button after the list that shows more sessions. Keep short.
history-more = 加载更多
# A listed session without a title.
history-untitled = 未命名会话
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = 没有 prompt 预览
# The pressed row while its session is imported. Keep short.
history-importing = 正在导入...
# Empty list: nothing on the machine to import.
history-empty-recent = 没有可导入的最近会话。
# Empty list: the search matches nothing.
history-empty-matches = 没有与搜索匹配的会话。
# Empty list: every listed session is already in the app.
history-empty-imported = 所有最近会话都已导入。
# Empty list: the filtered agent has no sessions.
history-empty-provider = 未找到 { $provider } 的会话。

# Import failure: the machine is not connected.
history-offline = 请连接此机器以读取其历史记录。
# Import failure: the request could not be sent.
history-unsent = 请求未发送。请重试。
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = 更新 Host 以导入会话。
# Import failure: no answer in time.
history-timeout = 读取历史记录超时。请刷新后重试。
# Import failure: the import may have happened.
history-uncertain = 导入可能已经完成。请先刷新历史记录，再重试。
# Import failure: the machine refused.
history-refused = 机器拒绝了请求。请刷新后重试。
# Import failure: not allowed on this connection.
history-forbidden = 此连接无权导入对话。
# Import failure: already open elsewhere.
history-conflict = 此对话已在别处打开。请刷新历史记录以查找它。
# Import failure: the machine answered nonsense.
history-invalid-reply = 机器返回了无效响应。请先刷新，再重试。
# Import failure: the app ran out of request numbers.
history-exhausted = 请求标识符已耗尽。请重新打开应用。
# Import guard when a saved machine name points to a different node.
history-identity-changed = 机器的标识已更改。请先刷新历史记录，再导入。
# A finite retained-history or batch admission limit.
history-capacity = 请缩小文件夹范围，或减少一次导入的对话数量。
