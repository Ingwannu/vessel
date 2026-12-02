## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = 所有机器

# Active filter empty title; centred, short.
schedules-empty-active = 没有活动的计划任务

# Ended filter empty title; centred, short.
schedules-empty-ended = 没有已结束的计划任务

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = 没有处于其他状态的计划任务

# Active empty description below the calendar-clock glyph.
schedules-empty-description = 按设定频率运行代理。

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = 无法加载计划任务

# Ghost load-error retry and safe host retry action; short.
schedules-retry = 重试

# Cancel schedule deletion; short.
schedules-cancel = 取消

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = 正在暂停…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = 正在恢复…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = 正在启动…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = 正在删除…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = 无标题聊天

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = 聊天详情不可用

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = 项目详情不可用

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = 工作树详情不可用

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = 代理的默认文件夹

# History clause when the node reports no past run; short.
schedules-never-run = 从未运行

# List unavailable because the peer has no schedule method.
schedules-failed-older = 请更新此机器以使用计划任务。

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = 无法连接此机器。请检查连接后重试。

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = 其他计划任务请求仍在处理。请稍后重试。

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = 机器返回了意外响应。请先刷新，再重试。

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = 请重新打开应用以继续发送计划任务请求。

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = 此设备无权查看此机器上的计划任务。

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = 机器无法接受此计划任务。请刷新列表并检查任务设置。

# Device credential no longer accepted.
schedules-failed-unauthorized = 请重新将此设备与机器配对。

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = 请更新应用和此机器，以便建立连接。

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = 此计划任务或其目标已不可用。请刷新列表。

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = 任务已更改，或无法在当前状态下运行。请刷新列表。

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = 此机器无法执行该计划任务操作。

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = 请先在机器上安装此任务所用的代理，再运行任务。

# Node could not start the scheduled agent.
schedules-failed-spawn = 机器无法启动代理。请检查代理的安装情况和文件夹。

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = 机器正忙或即将关闭。请稍后重试。

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = 机器无法完成请求。请先刷新，再重试。

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = 部分计划任务详情无法显示。请更新应用后重试。

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = 刚刚

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = { NUMBER($count, useGrouping: "false") } 分钟前

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = { NUMBER($count, useGrouping: "false") } 小时前

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = { NUMBER($count, useGrouping: "false") } 天前

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { formats-month }{ NUMBER($day, useGrouping: "false") }日

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = 创建时间：{ $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = 即将运行

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = { NUMBER($count, useGrouping: "false") } 分钟后

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = { NUMBER($count, useGrouping: "false") } 小时后

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = { NUMBER($count, useGrouping: "false") } 天后

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = 删除“{ $title }”？此操作无法撤销。

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = 删除

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = 无法确认此操作。操作可能已经完成。请先检查最新状态，再重试。

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = 没有匹配的机器

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = 计划任务操作

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = 定期检查操作

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = 此浏览器版本无法使用计划任务。

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = 按机器筛选

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = 此版本不支持该计划任务功能。

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = 此机器的连接已更改。请先刷新，再重试。

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = 机器未在规定时间内响应。请检查连接后重试。

# Runnable bucket label and active status badge.
schedules-active = 当前使用

# Filter for schedules that have finished.
schedules-ended = 已结束

# A newer node reported a status this app does not recognize.
schedules-unknown = 未知

# Status badge for an explicitly paused schedule.
schedules-paused = 已暂停

# Status badge when a schedule has used its run allowance.
schedules-finished = 已完成

# Status badge when the schedule reached its expiry time.
schedules-expired = 已过期

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = 创建者已失去访问权限

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = 目标不可用

# Row notice when the paired device cannot change the schedule.
schedules-read-only = 此设备只能查看这台机器上的计划任务。

# Row menu action to stop future automatic runs.
schedules-pause = 暂停计划任务

# Row menu action to allow automatic runs again.
schedules-resume = 恢复计划任务

# Row menu action to request one run outside the cadence.
schedules-run-now = 立即运行

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = 删除计划任务

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = 删除定期检查

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = 需要更新版本的应用

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = 上次运行：{ $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = 下次运行：{ $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }：此机器上用户创建的计划任务已达到上限（{ NUMBER($count) } 个）。

# Cadence label for once per minute.
schedules-every-minute = 每分钟

# Cadence label for once on each hour boundary.
schedules-every-hour = 每小时

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = 每小时第 { $minute } 分钟

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = 每隔 { $duration }

# Cadence label for an elapsed interval of one day.
schedules-every-day = 每天

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { NUMBER($count) } 天

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { NUMBER($count) } 小时

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { NUMBER($count) } 分钟

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { NUMBER($count) } 秒

# Day group in a fixed-time cron description.
schedules-daily = 每天

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = 工作日

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = 周末

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = 每周一

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = 每周二

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = 每周三

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = 每周四

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = 每周五

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = 每周六

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = 每周日

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = 计划任务 定时 计划 自动化 周期

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = 每分钟

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = 每小时

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = 每天 9:00

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = 工作日 9:00

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = 每周一 9:00

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = 请输入不含控制字符的单行简短名称。

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = 请输入不超过 { NUMBER($maximum, useGrouping: "false") } 个 UTF-8 字节的提示词。除制表符和换行符外，不可使用控制字符。

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = 请输入 1 到 { NUMBER($maximum, useGrouping: "false") } 之间的整数。留空表示不限次数。

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = 机器返回的预览不匹配或不完整。将不显示运行时间。

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = 此机器无法预览该规则。你可以直接保存。

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = 新建计划任务

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = 编辑计划任务

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = 创建计划任务

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = 保存更改

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = 名称

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = 提示词

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = 主机

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = 项目

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = 模型

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = 思考

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = 模式

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = 完成时归档

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = 最多运行次数

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = 可选

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = 每次运行时，代理需要做什么？

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = 不限

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = 频率

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = 时区

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = 选择项目

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = 选择模型

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = 选择时区

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = 自定义 cron

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = 搜索项目…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = 搜索模型…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = 搜索推理选项…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = 搜索 modes...
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = 搜索时区…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = 未找到项目
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = 未找到模型
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = 未找到推理选项
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = 未找到模式
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = 未找到时区
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = 没有匹配的选项
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = 正在加载
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = 重试
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = 正在重试…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = 没有符合搜索条件的模型

# Schedule form control or status.
schedules-form-zone-invalid = 请输入 IANA 时区，例如 Asia/Seoul。

# Schedule form control or status.
schedules-form-cron-invalid = 请输入有效的五字段 cron 表达式。

# Schedule form control or status.
schedules-form-ownership = 以后运行时，将使用保存这些更改的用户身份。

# Schedule form control or status.
schedules-form-default-model = 默认模型

# Schedule form control or status.
schedules-form-default-choice = 默认

# Schedule form control or status.
schedules-form-saving = 正在保存…

# Schedule form control or status.
schedules-form-script = cron 表达式

# Schedule form control or status.
schedules-form-no-machine = 请连接机器以创建计划任务。

# Accessible name of the row that opens the editor.
schedules-form-edit-row = 编辑计划任务“{ $title }”

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · 下次运行：{ DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · 此机器不支持预览

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = 心跳
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = 查看定期检查“{ $title }”
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = 目标
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = 关闭
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = 更改定期检查频率需要较新版本的节点。

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = 编辑定期检查
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = 编辑定期检查“{ $title }”
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = 查看运行记录

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = 运行记录 · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = 还没有运行记录

# Close the read-only history dialog; short.
schedules-history-close = 关闭

# Explicit history reload; short.
schedules-history-refresh = 刷新

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = 打开聊天

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = 运行 { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = 上一次运行仍在进行。

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = 上一次发送的提示词仍在排队。

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = 聊天已停止，未自动重启。

# Typed missed slots; $count numeric from node.
schedules-history-missed = 机器不可用期间错过了 { NUMBER($count, useGrouping: "false") } 次计划运行。

# Forward-compatible reason in run history.
schedules-history-reason-unknown = 请更新应用以查看此次运行的原因。

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = 机器拒绝了此次运行的输入。

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = 此次运行使用的凭据未获接受。

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = 创建此任务的身份无权执行此次运行。

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = 此次运行使用了不兼容的协议。

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = 找不到此次运行需要的资源。

# Historical Conflict.
schedules-history-run-conflict = 另一项操作阻止了此次运行启动。

# Historical Unsupported.
schedules-history-run-unsupported = 机器不支持此次运行需要的操作。

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = 所需代理未安装。

# Historical `SpawnFailed`.
schedules-history-run-spawn = 无法启动代理。

# Historical Unavailable.
schedules-history-run-unavailable = 此次运行所需的服务不可用。

# Historical Internal; no private diagnostic.
schedules-history-run-internal = 机器无法完成此次运行。

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = 运行记录

# Visible session identifier from a run outcome.
schedules-history-session = 会话 { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = 正在准备
# Status of the scheduled session's active first turn.
schedules-history-running = 正在运行
# Status of a run waiting for a permission answer.
schedules-history-waiting = 等待授权
# Status of a first turn that ended normally.
schedules-history-finished = 已完成
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = 提示词已发送
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = 已加入当前轮次
# Status of a prompt still in the existing session's queue.
schedules-history-queued = 已排队
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = 已跳过
# Status of a failed run, turn, or session.
schedules-history-failed = 失败
# Status of a turn stopped by a person.
schedules-history-cancelled = 已取消
# Status of a turn that reached a token or request limit.
schedules-history-limited = 已达到上限
# Status of a turn that the provider refused.
schedules-history-refused = 已拒绝
# Status of a session that exited before its turn completed.
schedules-history-session-ended = 会话已结束
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = 已中断
# Status for a run outcome this client does not recognize.
schedules-history-unknown = 结果未知

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = 运行 { NUMBER($number, useGrouping: "false") } 的详情

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = 返回运行列表

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = 可用历史记录中已无运行 { NUMBER($number, useGrouping: "false") }。

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = 计划时间：{ DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = 计划运行

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = 补跑 · 错过 { NUMBER($count, useGrouping: "false") } 次

# A person or device asked for this run.
schedules-history-trigger-manual = 手动请求的运行

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = 运行触发原因未知

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = 运行输出
