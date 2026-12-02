## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = 모든 머신

# Active filter empty title; centred, short.
schedules-empty-active = 활성 일정 없음

# Ended filter empty title; centred, short.
schedules-empty-ended = 종료된 일정 없음

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = 다른 상태의 일정 없음

# Active empty description below the calendar-clock glyph.
schedules-empty-description = 일정은 정해진 주기로 에이전트를 실행합니다.

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = 일정을 불러올 수 없습니다

# Ghost load-error retry and safe host retry action; short.
schedules-retry = 다시 시도

# Cancel schedule deletion; short.
schedules-cancel = 취소

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = 일시 정지 중...

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = 재개 중...

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = 실행 시작 중...

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = 삭제 중...

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = 제목 없는 대화

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = 대화 정보를 불러올 수 없음

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = 프로젝트 정보를 불러올 수 없음

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = 작업 트리 정보를 불러올 수 없음

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = 에이전트 기본 폴더

# History clause when the node reports no past run; short.
schedules-never-run = 아직 실행하지 않음

# List unavailable because the peer has no schedule method.
schedules-failed-older = 일정을 사용하려면 이 머신을 업데이트하세요.

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = 머신에 연결할 수 없습니다. 연결을 확인한 뒤 다시 시도하세요.

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = 다른 일정 요청을 처리하고 있습니다. 잠시 후 다시 시도하세요.

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = 머신에서 예상과 다른 응답을 받았습니다. 새로 고침한 뒤 다시 시도하세요.

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = 일정 요청을 계속하려면 앱을 다시 여세요.

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = 이 기기에서는 이 머신의 일정을 조회할 수 없습니다.

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = 머신에서 이 일정을 처리할 수 없습니다. 새로 고침한 뒤 설정을 확인하세요.

# Device credential no longer accepted.
schedules-failed-unauthorized = 이 기기를 머신과 다시 연결하세요.

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = 연결할 수 있도록 앱과 머신을 업데이트하세요.

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = 이 일정 또는 실행 대상을 찾을 수 없습니다. 목록을 새로 고침하세요.

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = 일정이 변경되었거나 현재 상태에서 실행할 수 없습니다. 목록을 새로 고침하세요.

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = 이 머신에서 해당 일정 작업을 지원하지 않습니다.

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = 실행하기 전에 이 일정의 에이전트를 머신에 설치하세요.

# Node could not start the scheduled agent.
schedules-failed-spawn = 머신에서 에이전트를 시작하지 못했습니다. 설치 상태와 폴더를 확인하세요.

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = 머신이 다른 작업을 처리하거나 종료 중입니다. 잠시 후 다시 시도하세요.

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = 머신에서 요청을 완료하지 못했습니다. 새로 고침한 뒤 다시 시도하세요.

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = 일부 일정 정보를 표시할 수 없습니다. 앱을 업데이트한 뒤 다시 시도하세요.

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = 방금

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = { NUMBER($count, useGrouping: "false") }분 전

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = { NUMBER($count, useGrouping: "false") }시간 전

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = { NUMBER($count, useGrouping: "false") }일 전

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { NUMBER($month, useGrouping: "false") }월 { NUMBER($day, useGrouping: "false") }일

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = 생성: { $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = 곧

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = { NUMBER($count, useGrouping: "false") }분 후

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = { NUMBER($count, useGrouping: "false") }시간 후

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = { NUMBER($count, useGrouping: "false") }일 후

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = “{ $title }” 항목을 삭제할까요? 이 작업은 되돌릴 수 없습니다.

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = 삭제

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = 작업 결과를 확인할 수 없습니다. 작업이 완료되었을 수도 있습니다. 최신 상태를 확인한 뒤 다시 시도하세요.

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = 일치하는 머신 없음

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = 일정 작업

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = 하트비트 작업

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = 이 브라우저 버전에서는 일정을 사용할 수 없습니다.

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = 머신별로 보기

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = 이 버전에서는 해당 일정 기능을 사용할 수 없습니다.

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = 머신 연결이 변경되었습니다. 새로 고침한 뒤 다시 시도하세요.

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = 머신에서 제시간에 응답하지 않았습니다. 연결을 확인한 뒤 다시 시도하세요.

# Runnable bucket label and active status badge.
schedules-active = 활성

# Filter for schedules that have finished.
schedules-ended = 종료

# A newer node reported a status this app does not recognize.
schedules-unknown = 알 수 없음

# Status badge for an explicitly paused schedule.
schedules-paused = 일시 정지

# Status badge when a schedule has used its run allowance.
schedules-finished = 완료

# Status badge when the schedule reached its expiry time.
schedules-expired = 만료

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = 생성자 없음

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = 대상 없음

# Row notice when the paired device cannot change the schedule.
schedules-read-only = 이 머신의 일정은 이 기기에서 조회만 할 수 있습니다.

# Row menu action to stop future automatic runs.
schedules-pause = 일정 일시 정지

# Row menu action to allow automatic runs again.
schedules-resume = 일정 재개

# Row menu action to request one run outside the cadence.
schedules-run-now = 지금 실행

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = 일정 삭제

# Destructive action and confirmation title for an agent’s self-owned recurring prompt.
schedules-delete-heartbeat = 하트비트 삭제

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = 앱을 업데이트해야 표시할 수 있습니다

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = 마지막 실행 { $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = 다음 실행 { $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }: 이 머신의 사용자 소유 일정이 한도인 { NUMBER($count) }개에 도달했습니다.

# Cadence label for once per minute.
schedules-every-minute = 매분

# Cadence label for once on each hour boundary.
schedules-every-hour = 매시 정각

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = 매시 { $minute }분

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } { $time } ({ $zone })

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = { $duration }마다

# Cadence label for an elapsed interval of one day.
schedules-every-day = 매일

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { NUMBER($count) }일

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { NUMBER($count) }시간

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { NUMBER($count) }분

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { NUMBER($count) }초

# Day group in a fixed-time cron description.
schedules-daily = 매일

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = 평일

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = 주말

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = 월요일

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = 화요일

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = 수요일

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = 목요일

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = 금요일

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = 토요일

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = 일요일

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = 일정 일정 자동 실행 반복 schedules scheduled automation recurring

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = 매분

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = 매시간

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = 매일 09:00

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = 평일 09:00

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = 월요일 09:00

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = 제어 문자 없이 짧은 이름을 한 줄로 입력하세요.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = 프롬프트를 { NUMBER($maximum, useGrouping: "false") } UTF-8 바이트 이내로 입력하세요. 제어 문자는 탭과 줄바꿈만 사용할 수 있습니다.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = 1부터 { NUMBER($maximum, useGrouping: "false") } 사이의 정수를 입력하거나, 실행 횟수를 제한하지 않으려면 비워 두세요.

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = 머신에서 규칙과 다르거나 불완전한 미리보기를 받았습니다. 실행 시각을 표시할 수 없습니다.

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = 이 머신은 이 규칙을 미리 확인할 수 없습니다. 미리보기 없이 저장할 수 있습니다.

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = 새 예약

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = 예약 편집

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = 예약 만들기

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = 변경 사항 저장

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = 이름

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = 프롬프트

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = 머신

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = 프로젝트

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = 모델

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = 추론

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = 모드

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = 완료 후 보관

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = 최대 실행 횟수

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = 선택 사항

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = 에이전트가 실행할 때마다 무엇을 해야 하나요?

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = 제한 없음

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = 실행 주기

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = 시간대

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = 프로젝트 선택

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = 모델 선택

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = 시간대 선택

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = 사용자 지정 크론

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = 프로젝트 검색...
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = 모델 검색...
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = 추론 옵션 검색...
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = 모드 검색...
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = 시간대 검색...
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = 프로젝트를 찾을 수 없습니다
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = 모델을 찾을 수 없습니다
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = 추론 옵션을 찾을 수 없습니다
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = 모드를 찾을 수 없습니다
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = 시간대를 찾을 수 없습니다
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = 일치하는 옵션이 없습니다
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = 불러오는 중
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = 다시 시도
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = 다시 시도 중...
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = 검색과 일치하는 모델이 없습니다

# Schedule form control or status.
schedules-form-zone-invalid = Asia/Seoul과 같은 IANA 시간대를 입력하세요.

# Schedule form control or status.
schedules-form-cron-invalid = 유효한 다섯 필드의 크론 식을 입력하세요.

# Schedule form control or status.
schedules-form-ownership = 이후 실행은 변경 사항을 저장한 사람의 권한을 사용합니다.

# Schedule form control or status.
schedules-form-default-model = 기본 모델

# Schedule form control or status.
schedules-form-default-choice = 기본값

# Schedule form control or status.
schedules-form-saving = 저장 중…

# Schedule form control or status.
schedules-form-script = 크론 식

# Schedule form control or status.
schedules-form-no-machine = 일정을 만들려면 머신에 연결하세요.

# Accessible name of the row that opens the editor.
schedules-form-edit-row = 일정 수정 { $title }

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · 다음 실행 { DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · 이 머신에서는 미리보기를 사용할 수 없습니다

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = 하트비트
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = 하트비트 보기 { $title }
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = 대상
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = 닫기
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = 하트비트 실행 주기를 변경하려면 새 버전의 노드가 필요합니다.

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = 하트비트 편집
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = 하트비트 편집 { $title }
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = 실행 기록 보기

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = 실행 기록 · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = 실행 기록이 없습니다

# Close the read-only history dialog; short.
schedules-history-close = 닫기

# Explicit history reload; short.
schedules-history-refresh = 새로고침

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = 대화 열기

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = 실행 { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = 이전 실행이 아직 진행 중입니다.

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = 이전 프롬프트가 아직 대기 중입니다.

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = 대화를 중지한 상태여서 자동으로 다시 시작하지 않았습니다.

# Typed missed slots; $count numeric from node.
schedules-history-missed = 머신에 연결할 수 없는 동안 예약된 실행 { NUMBER($count, useGrouping: "false") }회를 건너뛰었습니다.

# Forward-compatible reason in run history.
schedules-history-reason-unknown = 이 실행의 사유를 보려면 앱을 업데이트하세요.

# Historical InvalidRequest; no wire diagnostic.
schedules-history-run-invalid = 머신에서 이 실행의 입력을 거절했습니다.

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = 이 실행에 사용한 인증 정보를 받아들이지 않았습니다.

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = 예약을 만든 주체에게 이 실행을 수행할 권한이 없었습니다.

# Historical ProtocolMismatch.
schedules-history-run-protocol = 이 실행에서 호환되지 않는 통신 규약을 사용했습니다.

# Historical NotFound, not guessed target deletion now.
schedules-history-run-not-found = 이 실행에 필요한 리소스를 찾지 못했습니다.

# Historical Conflict.
schedules-history-run-conflict = 다른 작업 때문에 이 실행을 시작하지 못했습니다.

# Historical Unsupported.
schedules-history-run-unsupported = 머신에서 이 실행에 필요한 작업을 지원하지 않았습니다.

# Historical HarnessNotInstalled.
schedules-history-run-agent-missing = 필요한 에이전트가 설치되어 있지 않았습니다.

# Historical SpawnFailed.
schedules-history-run-spawn = 에이전트를 시작하지 못했습니다.

# Historical Unavailable.
schedules-history-run-unavailable = 이 실행에 필요한 서비스를 사용할 수 없었습니다.

# Historical Internal; no private diagnostic.
schedules-history-run-internal = 머신에서 이 실행을 완료하지 못했습니다.

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = 실행 기록

# Visible session identifier from a run outcome.
schedules-history-session = 세션 { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = 준비 중
# Status of the scheduled session's active first turn.
schedules-history-running = 실행 중
# Status of a run waiting for a permission answer.
schedules-history-waiting = 권한 응답 대기
# Status of a first turn that ended normally.
schedules-history-finished = 완료
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = 프롬프트 전송됨
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = 작업 중 전달됨
# Status of a prompt still in the existing session's queue.
schedules-history-queued = 대기열에 추가됨
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = 건너뜀
# Status of a failed run, turn, or session.
schedules-history-failed = 실패
# Status of a turn stopped by a person.
schedules-history-cancelled = 취소됨
# Status of a turn that reached a token or request limit.
schedules-history-limited = 한도 도달
# Status of a turn that the provider refused.
schedules-history-refused = 거부됨
# Status of a session that exited before its turn completed.
schedules-history-session-ended = 세션 종료
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = 중단됨
# Status for a run outcome this client does not recognize.
schedules-history-unknown = 알 수 없는 결과

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = 실행 { NUMBER($number, useGrouping: "false") } 상세

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = 실행 목록으로

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = 실행 { NUMBER($number, useGrouping: "false") }은 현재 기록에 없습니다.

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = 예정 시각 { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = 예약 실행

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = 보충 실행 · 놓친 예약 { NUMBER($count, useGrouping: "false") }회

# A person or device asked for this run.
schedules-history-trigger-manual = 수동 요청 실행

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = 알 수 없는 실행 계기

# 선택한 예약 실행의 상세 화면에서 보존된 에이전트 응답 위에 표시하는 제목.
schedules-history-output = 실행 출력
