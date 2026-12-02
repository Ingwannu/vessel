## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = 常规

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = 内容宽度（像素）

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = 全宽

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = 重置宽度

# Heading over the send preference rows. Short.
general-sending = 发送

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = 发送快捷键

# Label of the default delivery-mode picker. Short.
general-default-send = 默认发送

# Queue delivery-mode choice. Short.
general-queue = 排队

# Steer delivery-mode choice. Short.
general-steer = 引导

# Interrupt delivery-mode choice. Short.
general-interrupt = 中断

# Heading over local preference storage. Short.
general-kept = 存储

# Label of the preference storage row. Short.
general-preferences = 偏好设置

# Status when preferences last only until this app quits. Short.
general-this-launch = 仅本次运行

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = 代理工作时发送的消息会排队，在当前轮次结束后送达。如果有待处理的权限请求，消息会立即中断当前轮次。

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = 代理工作时发送的消息会在代理支持时加入当前轮次。如果代理不支持，消息会中断当前轮次并开始下一轮。

# Whole hint for interrupt delivery.
general-interrupt-hint = 代理工作时发送的消息会中断当前轮次并开始下一轮。

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    Vessel 将偏好设置保存在此电脑上，并在每次启动时加载。
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = 此电脑没有可用的存储位置，偏好设置仅保留到 Vessel 退出。

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = 无法确定偏好设置的存储位置，设置仅保留到 Vessel 退出。

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = { $path } 由更新的 Vessel（版本 { NUMBER($version, useGrouping: "false") }）写入。文件将保持原样，本次偏好设置仅保留到 Vessel 退出。

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = 无法获取偏好设置的存储信息。

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = 偏好设置文件路径

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = 无法读取 { $path }（{ $problem ->
        [not-toml] TOML 格式无效，请检查未闭合的引号、括号以及缺少 `=` 的行
        [not-json] JSON 格式无效
        [unknown-key] 文件包含不支持的键
        [duplicate-key] 有重复的键
        [missing-key] 缺少必需的键
        [wrong-token] `token` 应指向保存令牌的文件，格式为 token = { "{" } file = "…" { "}" }，不能直接填写令牌
        [wrong-value] 值的类型不正确
       *[cannot-open] 无法打开文件，请检查其所有者和访问权限
    }）。偏好设置仅保留到 Vessel 退出。请修正或删除文件，然后重启 Vessel。

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = 无法读取 { $path }（`{ $field }` 的值类型不正确）。偏好设置仅保留到 Vessel 退出。请修正或删除文件，然后重启 Vessel。

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = 无法读取 { $path }（第 { NUMBER($line, useGrouping: "false") } 行，第 { NUMBER($column, useGrouping: "false") } 列：{ $problem ->
        [not-toml] TOML 格式无效，请检查未闭合的引号、括号以及缺少 `=` 的行
        [not-json] JSON 格式无效
        [unknown-key] 文件包含不支持的键
        [duplicate-key] 有重复的键
        [missing-key] 缺少必需的键
        [wrong-token] `token` 应指向保存令牌的文件，格式为 token = { "{" } file = "…" { "}" }，不能直接填写令牌
        [wrong-value] 值的类型不正确
       *[cannot-open] 无法打开文件，请检查其所有者和访问权限
    }）。偏好设置仅保留到 Vessel 退出。请修正或删除文件，然后重启 Vessel。

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = 无法读取 { $path }（第 { NUMBER($line, useGrouping: "false") } 行，第 { NUMBER($column, useGrouping: "false") } 列：`{ $field }` 的值类型不正确）。偏好设置仅保留到 Vessel 退出。请修正或删除文件，然后重启 Vessel。

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = 首次设置

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = 重新设置外观、提供方、项目和手机配对

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = 再次显示设置

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = 继续设置

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = 跳过设置

# Wizard navigation to the previous step.
general-setup-back = 返回

# Wizard primary action before the final step.
general-setup-continue = 继续

# Wizard primary action on the final step, recording completion.
general-setup-finish = 完成

# Wizard step for choosing the visual theme.
general-setup-appearance = 外观

# Wizard step for connecting a Vessel host.
general-setup-machine = 主机

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = 与 Vessel 主机配对后即可使用其提供方和项目。

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = 与主机配对

# Wizard step for reviewing the selected host's providers.
general-setup-providers = 提供方

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = 查看可用的提供方及其登录说明。

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = 打开提供方设置

# Wizard step for managing the selected host's projects.
general-setup-projects = 项目

# Explanation on the step that links to existing project management.
general-setup-projects-hint = 在主机上添加项目文件夹，或查看已设置的项目。

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = 打开项目设置

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = 编排

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = 查看主机为代理提供的工具。

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = 打开代理设置

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = 手机

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = 打开“设备”，将手机加入此主机。

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = 打开设备设置

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Paseo 设置文件

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = 应用默认设置

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = 导入以前的设置

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = 选择 Paseo 设置 JSON 文件以替换此电脑上的偏好设置。

# Opens the confirmation and labels its destructive action.
general-restore-defaults = 恢复默认设置

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = 要恢复此电脑上的所有应用偏好设置吗？主机、项目和对话都会保留。

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = 取消

# One of two app preference operations is still writing.
general-app-settings-saving = 正在保存偏好设置…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = 偏好设置已保存。

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = 暂时无法保存偏好设置。

# The chooser or input file could not be opened.
general-app-settings-read-import = 无法读取选中的偏好设置文件。

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = 请选择有效的 Paseo 设置 JSON 文件，大小不超过 512 KiB。

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = 无法读取当前的偏好设置文件。文件保持原样。

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = 无法写入偏好设置。仍在使用以前的设置。
