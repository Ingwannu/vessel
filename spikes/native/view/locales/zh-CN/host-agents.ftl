## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = 启用 Vessel 工具
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = Agent 将能够管理 worktree、Agent 和计划
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = 为代理添加 Vessel 工具
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = 无法更新 Vessel 工具设置。
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = 系统提示词
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = 为 Codex 代理添加系统提示词
# Button that opens the system prompt editor.
host-agents-prompt-edit = 编辑
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = 追加 system prompt
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = 正在读取系统提示词…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = 始终保持回复简洁。
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = 重置
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = 保存
# Status label while the selected machine processes the save.
host-agents-prompt-saving = 正在保存…
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = 请输入不超过 16 KiB 的文本。除制表符和换行符外，不可使用控制字符。
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = 无法读取系统提示词。
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = 无法保存系统提示词。
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = 此设备需要管理员权限才能读取或更改此设置。

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = 连接到此机器以管理智能体

# Title of the idle agent cleanup switch.
host-agents-idle-title = 释放空闲智能体

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = 停止智能体进程，但保留对话。发送消息即可继续。

    正在进行的工作、待处理的通知和服务提供商的安全检查会阻止清理。

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = 空闲一小时后释放内存。

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = 闲置 { $minutes } 分钟后释放内存。

# Node is too old to change this preference.
host-agents-idle-too-old = 此机器上的节点版本过旧，无法通过应用修改此设置。请更新节点后再在此修改。

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = 此设备无权更改这台机器的设置。

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = 机器未接受此次更改。请重试。
