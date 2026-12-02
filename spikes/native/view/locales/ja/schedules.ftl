## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = すべてのマシン

# Active filter empty title; centred, short.
schedules-empty-active = 有効なスケジュールはありません

# Ended filter empty title; centred, short.
schedules-empty-ended = 終了済みのスケジュールはありません

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = その他の状態のスケジュールはありません

# Active empty description below the calendar-clock glyph.
schedules-empty-description = 設定した間隔でエージェントを実行します。

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = スケジュールを読み込めません

# Ghost load-error retry and safe host retry action; short.
schedules-retry = 再試行

# Cancel schedule deletion; short.
schedules-cancel = キャンセル

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = 一時停止中…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = 再開中…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = 開始中…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = 削除中…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = 無題のチャット

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = チャットの詳細を利用できません

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = プロジェクトの詳細を利用できません

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = 作業ツリーの詳細を利用できません

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = エージェントの既定のフォルダー

# History clause when the node reports no past run; short.
schedules-never-run = 未実行

# List unavailable because the peer has no schedule method.
schedules-failed-older = スケジュールを使うには、このマシンを更新してください。

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = このマシンに接続できません。接続を確認して再試行してください。

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = 別のスケジュールリクエストを処理中です。少し待ってから再試行してください。

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = マシンから予期しない応答が返されました。更新してから再試行してください。

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = スケジュールリクエストを再度送信するには、アプリを開き直してください。

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = このデバイスはマシンのスケジュールを表示できません。

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = マシンがスケジュールを受け付けませんでした。一覧を更新し、設定を確認してください。

# Device credential no longer accepted.
schedules-failed-unauthorized = このデバイスとマシンをもう一度ペアリングしてください。

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = 接続できるように、アプリとマシンを更新してください。

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = スケジュールまたは対象は利用できなくなりました。一覧を更新してください。

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = スケジュールが変更されたか、現在の状態では実行できません。一覧を更新してください。

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = このマシンでは、そのスケジュール操作を実行できません。

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = 実行する前に、このスケジュールのエージェントをマシンにインストールしてください。

# Node could not start the scheduled agent.
schedules-failed-spawn = マシンがエージェントを起動できませんでした。インストール状態とフォルダーを確認してください。

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = マシンがビジーか、終了処理中です。少し待ってから再試行してください。

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = マシンはリクエストを完了できませんでした。更新してから再試行してください。

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = スケジュールの詳細の一部を表示できません。アプリを更新して再試行してください。

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = たった今

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = { NUMBER($count, useGrouping: "false") } 分前

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = { NUMBER($count, useGrouping: "false") } 時間前

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = { NUMBER($count, useGrouping: "false") } 日前

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { formats-month }{ NUMBER($day, useGrouping: "false") }日

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = 作成：{ $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = まもなく

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = { NUMBER($count, useGrouping: "false") } 分後

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = { NUMBER($count, useGrouping: "false") } 時間後

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = { NUMBER($count, useGrouping: "false") } 日後

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = 「{ $title }」を削除しますか？ この操作は取り消せません。

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = 削除

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = 操作を確認できませんでした。完了している可能性があるため、最新の状態を確認してから再試行してください。

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = 一致するマシンがありません

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = スケジュールの操作

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = 定期チェックの操作

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = このブラウザービルドでは、スケジュールを利用できません。

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = マシンで絞り込み

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = このビルドでは、このスケジュール機能を利用できません。

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = マシンとの接続が変わりました。更新してから再試行してください。

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = マシンから時間内に応答がありませんでした。接続を確認して再試行してください。

# Runnable bucket label and active status badge.
schedules-active = 接続中

# Filter for schedules that have finished.
schedules-ended = 終了済み

# A newer node reported a status this app does not recognize.
schedules-unknown = 不明

# Status badge for an explicitly paused schedule.
schedules-paused = 一時停止

# Status badge when a schedule has used its run allowance.
schedules-finished = 完了

# Status badge when the schedule reached its expiry time.
schedules-expired = 期限切れ

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = 作成者のアクセス権がありません

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = 対象を利用できません

# Row notice when the paired device cannot change the schedule.
schedules-read-only = このデバイスはマシンのスケジュールを表示するだけです。

# Row menu action to stop future automatic runs.
schedules-pause = スケジュールを一時停止

# Row menu action to allow automatic runs again.
schedules-resume = スケジュールを再開

# Row menu action to request one run outside the cadence.
schedules-run-now = 今すぐ実行

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = スケジュールを削除

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = 定期チェックを削除

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = 新しいバージョンのアプリが必要です

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = 前回の実行：{ $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = 次回の実行：{ $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }：ユーザーが作成できるスケジュールの上限（{ NUMBER($count) } 件）に達しています。

# Cadence label for once per minute.
schedules-every-minute = 毎分

# Cadence label for once on each hour boundary.
schedules-every-hour = 毎時

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = 毎時 { $minute } 分

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = { $duration } ごと

# Cadence label for an elapsed interval of one day.
schedules-every-day = 毎日

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { NUMBER($count) } 日

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { NUMBER($count) } 時間

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { NUMBER($count) } 分

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { NUMBER($count) } 秒

# Day group in a fixed-time cron description.
schedules-daily = 毎日

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = 平日

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = 週末

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = 月曜日

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = 火曜日

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = 水曜日

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = 木曜日

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = 金曜日

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = 土曜日

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = 日曜日

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = スケジュール 自動化 繰り返し 定期実行

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = 毎分

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = 毎時

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = 毎日 9:00

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = 平日 9:00

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = 月曜日 9:00

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = 制御文字を含まない短い名前を 1 行で入力してください。

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = UTF-8 で { NUMBER($maximum, useGrouping: "false") } バイト以下のプロンプトを入力してください。タブと改行以外の制御文字は使えません。

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = 1～{ NUMBER($maximum, useGrouping: "false") } の整数を入力してください。空欄にすると実行回数に上限がなくなります。

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = マシンから異なるか不完全なプレビューが返されました。実行時刻は表示されません。

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = このマシンはルールのプレビューに対応していません。プレビューなしで保存できます。

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = 新しいスケジュール

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = スケジュールを編集

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = スケジュールを作成

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = 変更を保存

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = 名前

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = プロンプト

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = ホスト

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = プロジェクト

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = モデル

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = 思考

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = モード

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = 終了時にアーカイブ

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = 最大実行回数

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = 任意

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = 毎回の実行でエージェントに何をさせますか？

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = 無制限

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = 実行頻度

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = タイムゾーン

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = プロジェクトを選択

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = モデルを選択

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = タイムゾーンを選択

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = カスタム cron

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = プロジェクトを検索…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = モデルを検索…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = 推論オプションを検索…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = モードを検索...
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = タイムゾーンを検索…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = プロジェクトが見つかりません
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = モデルが見つかりません
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = 推論オプションが見つかりません
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = モードが見つかりません
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = タイムゾーンが見つかりません
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = 一致するオプションがありません
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = 読み込み中
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = 再試行
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = 再試行中…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = 検索に一致するモデルがありません

# Schedule form control or status.
schedules-form-zone-invalid = Asia/Seoul などの IANA タイムゾーンを入力してください。

# Schedule form control or status.
schedules-form-cron-invalid = 5 フィールドの有効な cron 式を入力してください。

# Schedule form control or status.
schedules-form-ownership = 今後の実行では、この変更を保存する人の権限を使用します。

# Schedule form control or status.
schedules-form-default-model = 既定のモデル

# Schedule form control or status.
schedules-form-default-choice = 既定

# Schedule form control or status.
schedules-form-saving = 保存中...

# Schedule form control or status.
schedules-form-script = cron 式

# Schedule form control or status.
schedules-form-no-machine = スケジュールを作成するには、マシンに接続してください。

# Accessible name of the row that opens the editor.
schedules-form-edit-row = スケジュール「{ $title }」を編集

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · 次回の実行：{ DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · このマシンではプレビューできません

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = ハートビート
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = 定期チェック「{ $title }」を表示
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = 対象
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = 閉じる
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = 定期チェックの頻度を変更するには、新しいバージョンのノードが必要です。

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = 定期チェックを編集
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = 定期チェック「{ $title }」を編集
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = 実行履歴を表示

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = 実行履歴 · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = まだ実行履歴はありません

# Close the read-only history dialog; short.
schedules-history-close = 閉じる

# Explicit history reload; short.
schedules-history-refresh = 更新

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = チャットを開く

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = 実行 { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = 前回の実行はまだ進行中です。

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = 前回のプロンプトはまだキューにあります。

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = チャットは停止し、自動では再起動されませんでした。

# Typed missed slots; $count numeric from node.
schedules-history-missed = マシンを利用できない間、{ NUMBER($count, useGrouping: "false") } 回の予定された実行を逃しました。

# Forward-compatible reason in run history.
schedules-history-reason-unknown = 理由を読むにはアプリを更新してください。

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = マシンが実行の入力を拒否しました。

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = この実行の資格情報は受け付けられませんでした。

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = スケジュールの作成者には実行する権限がありませんでした。

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = 互換性のないプロトコルが使用されました。

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = 実行に必要なリソースが見つかりませんでした。

# Historical Conflict.
schedules-history-run-conflict = 別の操作がこの実行の開始を妨げました。

# Historical Unsupported.
schedules-history-run-unsupported = マシンは実行に必要な操作に対応していませんでした。

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = 必要なエージェントがインストールされていませんでした。

# Historical `SpawnFailed`.
schedules-history-run-spawn = エージェントを起動できませんでした。

# Historical Unavailable.
schedules-history-run-unavailable = 実行に必要なサービスを利用できませんでした。

# Historical Internal; no private diagnostic.
schedules-history-run-internal = マシンはこの実行を完了できませんでした。

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = 実行履歴

# Visible session identifier from a run outcome.
schedules-history-session = セッション { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = 準備中
# Status of the scheduled session's active first turn.
schedules-history-running = 実行中
# Status of a run waiting for a permission answer.
schedules-history-waiting = 許可待ち
# Status of a first turn that ended normally.
schedules-history-finished = 完了
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = プロンプトを送信済み
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = 現在のターンに追加済み
# Status of a prompt still in the existing session's queue.
schedules-history-queued = キューに追加済み
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = スキップ済み
# Status of a failed run, turn, or session.
schedules-history-failed = 失敗
# Status of a turn stopped by a person.
schedules-history-cancelled = キャンセル済み
# Status of a turn that reached a token or request limit.
schedules-history-limited = 上限に達しました
# Status of a turn that the provider refused.
schedules-history-refused = 拒否されました
# Status of a session that exited before its turn completed.
schedules-history-session-ended = セッション終了
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = 中断
# Status for a run outcome this client does not recognize.
schedules-history-unknown = 結果不明

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = 実行 { NUMBER($number, useGrouping: "false") } の詳細

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = 実行履歴に戻る

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = 実行 { NUMBER($number, useGrouping: "false") } は利用可能な履歴にありません。

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = 予定時刻: { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = スケジュール実行

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = 実行の補完 · 未実行の予定 { NUMBER($count, useGrouping: "false") } 件

# A person or device asked for this run.
schedules-history-trigger-manual = 手動で要求された実行

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = 実行のきっかけは不明

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = 実行結果
