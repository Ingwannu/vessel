## Updates in the title bar, About and the updated-on-start banner.
## About follows Paseo settings.about, desktop.updates.status and desktop.daemon.logs.
## Title-bar wording keeps the existing Zed-inspired labels. Values are data,
## and every dynamic message is formatted before a frame is drawn.

# Title bar while checking for a build. Keep short.
update-checking = 正在检查更新…

# Title-bar action once a build is ready. Keep short.
update-restart = 重启以更新

# Title-bar status when an attempt fails. Keep short.
update-failed = 更新失败

# Title-bar retry action. Keep short.
update-try-again = 重试

# Settings page title. Keep short.
update-about = 关于

# About: running app's version row title. Keep short.
update-app-version = 应用版本

# About: hint below the running version's row title. Keep short.
update-this-device = 此设备

# About: update status row title. Keep short.
update-app-updates = 应用更新

# About: check now action. Keep short.
update-check = 检查

# About: check action while waiting. Keep short.
update-checking-short = 正在检查...

# About: install action before a newer build is ready. Keep short.
update-update = 更新

# About: a check is running.
update-status-checking = 正在检查 app 更新...

# About: the running build is the newest.
update-status-up-to-date = App 已是最新版本。

# About: the attempt failed; the safe explanation is shown below.
update-status-failed = App 更新失败。

# About: no check has been made this run.
update-status-idle = 尚未检查更新状态。

# About: application log row title. Keep short.
update-log-file = 日志文件

# About: open the log folder. Keep short.
update-open-logs = 打开日志

# About and General: copy a folder's path. Keep short.
update-copy-path = 复制路径

# Frame notice after the log folder path was copied.
update-log-path-copied = 日志路径已复制。

# About: no log folder path is known.
update-log-unavailable = 日志路径不可用

# About: open this build's release notes. Keep short.
update-whats-new = 更新内容

# About: hint below the release-notes action.
update-whats-new-hint = 此版本的发布说明

# Install confirmation dialog title. Keep short.
update-install-title = 安装桌面版更新

# Install confirmation: this app on this computer will be replaced.
update-install-message = 将在此电脑上更新 Vessel

# Install confirmation action. Keep short.
update-install-confirm = 安装更新

# Close install confirmation without installing. Keep short.
update-cancel = 取消

# About: automatic-update switch label. Keep short.
update-automatic = 自动更新

# About: effect of disabling automatic checks.
update-automatic-note = 关闭后，Vessel 只会在你手动检查时查找新版本。

# About: the development build has no updater.
update-no-updates = 此开发版本无法自行更新。

# Dismiss the updated-on-start banner. Keep short.
update-dismiss = 关闭

# Title-bar progress. $percent is a numeric percentage. Keep short.
update-downloading = 正在下载更新… { NUMBER($percent) }%

# Banner after restarting into a build. $label is its raw release label.
update-updated-to = 已更新到 { $label }

# Numbered build display. $label is the release label without v; words such as dev stay data.
update-version = v{ $label }

# About install action for a ready numbered build. $label has no v prefix. Keep short.
# $kind selects a numbered release or a build word such as dev.
update-update-to = { $kind ->
    [numbered] 更新到 v{ $label }
   *[word] 更新到 { $label }
    }

# About: a numbered build is downloading. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-downloading = { $kind ->
    [numbered] 发现更新：v{ $label }。正在下载…
   *[word] 发现更新：{ $label }。正在下载…
    }

# About: a numbered build is ready. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-ready = { $kind ->
    [numbered] 更新已就绪：v{ $label }
   *[word] 更新已就绪：{ $label }
    }

# Safe fallback only if message preparation itself fails; diagnostics stay in logs.
update-details-unavailable = 更新信息不可用。

# Update failure recovery: check. Diagnostics stay in logs.
update-problem-check = 无法完成更新检查。请稍后重试。

# Update failure recovery: feed too large. Diagnostics stay in logs.
update-problem-feed-too-large = 更新信息过大。请稍后重试。

# Update failure recovery: feed invalid. Diagnostics stay in logs.
update-problem-feed-invalid = 无法读取更新信息。请稍后重试。

# Update failure recovery: feed unverified. Diagnostics stay in logs.
update-problem-feed-unverified = 无法验证更新信息。应用未更改。

# Update failure recovery: feed new format. Diagnostics stay in logs.
update-problem-feed-new-format = 此应用无法读取较新的更新格式。请手动安装最新版本。

# Update failure recovery: no build. Diagnostics stay in logs.
update-problem-no-build = 此更新没有适用于该设备的版本。

# Update failure recovery: download. Diagnostics stay in logs.
update-problem-download = 无法下载更新。请检查连接后重试。

# Update failure recovery: download write. Diagnostics stay in logs.
update-problem-download-write = 无法将更新保存到应用所在目录。请检查此目录的写入权限后重试。

# Update failure recovery: download integrity. Diagnostics stay in logs.
update-problem-download-integrity = 无法验证下载内容，因此未安装更新。请重试。

# Update failure recovery: install write. Diagnostics stay in logs.
update-problem-install-write = 更新无法替换此应用。请检查应用目录的写入权限后重试。

# Update failure recovery: unsupported. Diagnostics stay in logs.
update-problem-unsupported = 此版本无法自行更新。请手动安装最新版本。

# Update failure recovery: interrupted. Diagnostics stay in logs.
update-problem-interrupted = 更新已中断。请重试。

# Update failure recovery: restart. Diagnostics stay in logs.
update-problem-restart = 无法启动更新后的应用。Vessel 仍然打开，请尝试重新启动。
