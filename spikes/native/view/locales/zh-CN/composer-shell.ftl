## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = 全屏
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = 退出全屏
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = 给 Agent 发消息...
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = 终端输入
# Built-in /exit description in autocomplete.
composer-shell-client-exit = 归档当前 Agent
# Built-in /clear description in autocomplete.
composer-shell-client-clear = 归档此 Agent 并开始新的草稿
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = 选择项目以查看命令
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = 选择模型以查看命令
# Pending provider command discovery.
composer-shell-commands-loading = 正在加载 commands...
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = 无法加载命令
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = 正在发送…
# Editor retained in a view-only context.
composer-shell-read-only = 此对话为只读。
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = 此工作区中没有匹配的文件。
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = 此文件不在可访问的工作区文件夹中。
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] 此提供方没有提供命令列表。
    [version] 请更新此设备和机器上的 Vessel，以加载命令。
    [access] 此设备无权加载命令。
    [disconnected] 请连接此机器以查看命令。
    [invalid] 无法使用草稿设置加载命令。
   *[unavailable] 无法加载命令。请重试。
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = 你想处理什么任务？

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = 修复此项目中一个失败的测试

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = 解释此项目的结构

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = 规划此功能的下一步

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = 找出并修复此项目中的一个错误

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = 主文件夹

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = 代理应该做什么？（{ $key } 开始）

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = 向代理发送请求…（{ $key } 发送）
