## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = Все машины

# Active filter empty title; centred, short.
schedules-empty-active = Нет активных расписаний

# Ended filter empty title; centred, short.
schedules-empty-ended = Нет завершённых расписаний

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = Нет расписаний в других состояниях

# Active empty description below the calendar-clock glyph.
schedules-empty-description = Расписания запускают агентов с заданной периодичностью.

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = Не удалось загрузить расписания

# Ghost load-error retry and safe host retry action; short.
schedules-retry = Повторить

# Cancel schedule deletion; short.
schedules-cancel = Отмена

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = Приостановка…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = Возобновление…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = Запуск…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = Удаление…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = Чат без названия

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = Сведения о чате недоступны

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = Сведения о проекте недоступны

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = Сведения о рабочем дереве недоступны

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = Папка агента по умолчанию

# History clause when the node reports no past run; short.
schedules-never-run = Ни разу не запускалось

# List unavailable because the peer has no schedule method.
schedules-failed-older = Чтобы пользоваться расписаниями, обновите эту машину.

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = Не удалось связаться с машиной. Проверьте подключение и попробуйте снова.

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = Другие запросы расписаний ещё выполняются. Попробуйте чуть позже.

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = Машина вернула неожиданный ответ. Обновите перед повторной попыткой.

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = Откройте приложение снова, чтобы отправлять новые запросы расписаний.

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = Устройство не может просматривать расписания этой машины.

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = Машина не смогла принять расписание. Обновите список и проверьте настройки.

# Device credential no longer accepted.
schedules-failed-unauthorized = Выполните сопряжение устройства с машиной ещё раз.

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = Обновите приложение и машину, чтобы они могли соединиться.

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = Расписание или его цель больше недоступны. Обновите список.

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = Расписание изменилось или не может выполняться в текущем состоянии. Обновите список.

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = Машина не может выполнить это действие с расписанием.

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = Перед запуском установите на машине агента этого расписания.

# Node could not start the scheduled agent.
schedules-failed-spawn = Машина не смогла запустить агента. Проверьте его установку и папку.

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = Машина занята или выключается. Попробуйте чуть позже.

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = Машина не смогла завершить запрос. Обновите перед повторной попыткой.

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = Некоторые сведения о расписании не удаётся показать. Обновите приложение и попробуйте снова.

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = только что

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = { NUMBER($count, useGrouping: "false") } мин назад

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = { NUMBER($count, useGrouping: "false") } ч назад

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = { NUMBER($count, useGrouping: "false") } дн. назад

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { NUMBER($day, useGrouping: "false") } { formats-month }

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = Создание: { $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = скоро

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = через { NUMBER($count, useGrouping: "false") } мин

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = через { NUMBER($count, useGrouping: "false") } ч

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = через { NUMBER($count, useGrouping: "false") } дн.

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = Удалить «{ $title }»? Это действие необратимо.

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = Удалить

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = Не удалось подтвердить действие. Оно могло завершиться. Проверьте текущее состояние перед повторной попыткой.

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = Нет подходящих машин

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = Действия с расписанием

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = Действия с периодической проверкой

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = В этой сборке для браузера расписания недоступны.

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = Фильтр по машине

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = Эта возможность расписаний недоступна в данной сборке.

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = Подключение к машине изменилось. Обновите перед повторной попыткой.

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = Машина не ответила вовремя. Проверьте подключение и попробуйте снова.

# Runnable bucket label and active status badge.
schedules-active = Активный

# Filter for schedules that have finished.
schedules-ended = Остановлено

# A newer node reported a status this app does not recognize.
schedules-unknown = Неизвестно

# Status badge for an explicitly paused schedule.
schedules-paused = Приостановлено

# Status badge when a schedule has used its run allowance.
schedules-finished = Завершено

# Status badge when the schedule reached its expiry time.
schedules-expired = Срок истёк

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = У создателя больше нет доступа

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = Цель недоступна

# Row notice when the paired device cannot change the schedule.
schedules-read-only = Устройство может только просматривать расписания этой машины.

# Row menu action to stop future automatic runs.
schedules-pause = Приостановить расписание

# Row menu action to allow automatic runs again.
schedules-resume = Возобновить расписание

# Row menu action to request one run outside the cadence.
schedules-run-now = Запустить сейчас

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = Удалить расписание

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = Удалить периодическую проверку

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = Требуется более новое приложение

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = Последний запуск: { $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = Следующий запуск: { $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }: достигнут предел пользовательских расписаний ({ NUMBER($count) }).

# Cadence label for once per minute.
schedules-every-minute = Каждую минуту

# Cadence label for once on each hour boundary.
schedules-every-hour = Каждый час

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = На { $minute }-й минуте каждого часа

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } в { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = Интервал: { $duration }

# Cadence label for an elapsed interval of one day.
schedules-every-day = Каждый день

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { $count ->
    [one] { NUMBER($count) } день
    [few] { NUMBER($count) } дня
    [many] { NUMBER($count) } дней
   *[other] { NUMBER($count) } дня
    }

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { $count ->
    [one] { NUMBER($count) } час
    [few] { NUMBER($count) } часа
    [many] { NUMBER($count) } часов
   *[other] { NUMBER($count) } часа
    }

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { $count ->
    [one] { NUMBER($count) } минута
    [few] { NUMBER($count) } минуты
    [many] { NUMBER($count) } минут
   *[other] { NUMBER($count) } минуты
    }

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { $count ->
    [one] { NUMBER($count) } секунда
    [few] { NUMBER($count) } секунды
    [many] { NUMBER($count) } секунд
   *[other] { NUMBER($count) } секунды
    }

# Day group in a fixed-time cron description.
schedules-daily = Ежедневно

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = По будням

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = По выходным

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = По понедельникам

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = По вторникам

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = По средам

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = По четвергам

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = По пятницам

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = По субботам

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = По воскресеньям

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = расписания планирование автоматизация периодические задачи

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = Каждую минуту

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = Каждый час

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = Ежедневно в 9:00

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = По будням в 9:00

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = По понедельникам в 9:00

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = Введите короткое название в одну строку без управляющих символов.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = Введите инструкцию длиной не более { NUMBER($maximum, useGrouping: "false") } байт UTF-8. Из управляющих символов разрешены только табуляция и переводы строк.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = Введите целое число от 1 до { NUMBER($maximum, useGrouping: "false") } или оставьте поле пустым для неограниченного числа запусков.

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = Машина вернула отличающийся или неполный предпросмотр. Время запусков не показано.

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = Эта машина не поддерживает предпросмотр правила. Его можно сохранить без предпросмотра.

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = Новое расписание

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = Изменить расписание

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = Создать расписание

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = Сохранить изменения

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = Название

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = Инструкция

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = Хост

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = Проект

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = Модель

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = Рассуждение

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = Режим

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = Архивировать после завершения

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = Максимум запусков

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = Необязательно

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = Что агент должен делать при каждом запуске?

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = Без ограничений

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = Периодичность

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = Часовой пояс

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = Выберите проект

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = Выберите модель

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = Выберите часовой пояс

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = Своё выражение cron

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = Поиск проектов…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = Поиск моделей…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = Поиск настроек рассуждения…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = Поиск режимов...
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = Поиск часовых поясов…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = Проекты не найдены
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = Модели не найдены
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = Настройки рассуждения не найдены
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = Режимы не найдены
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = Часовые пояса не найдены
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = Нет подходящих вариантов
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = Загрузка
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = Повторить
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = Повторная попытка…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = Ни одна модель не соответствует вашему запросу

# Schedule form control or status.
schedules-form-zone-invalid = Введите часовой пояс IANA, например Asia/Seoul.

# Schedule form control or status.
schedules-form-cron-invalid = Введите действительное выражение cron из пяти полей.

# Schedule form control or status.
schedules-form-ownership = Будущие запуски будут выполняться от имени того, кто сохранит изменения.

# Schedule form control or status.
schedules-form-default-model = Модель по умолчанию

# Schedule form control or status.
schedules-form-default-choice = По умолчанию

# Schedule form control or status.
schedules-form-saving = Сохранение...

# Schedule form control or status.
schedules-form-script = Выражение cron

# Schedule form control or status.
schedules-form-no-machine = Подключитесь к машине, чтобы создать расписание.

# Accessible name of the row that opens the editor.
schedules-form-edit-row = Изменить расписание «{ $title }»

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · Следующий запуск: { DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · Предпросмотр недоступен на этой машине

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = Периодический сигнал
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = Открыть периодическую проверку «{ $title }»
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = Цель
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = Закрыть
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = Для изменения частоты проверки требуется более новый узел.

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = Изменить периодическую проверку
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = Изменить периодическую проверку «{ $title }»
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = Просмотреть запуски

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = История запусков · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = Запусков пока нет

# Close the read-only history dialog; short.
schedules-history-close = Закрыть

# Explicit history reload; short.
schedules-history-refresh = Обновить

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = Открыть чат

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = Запуск { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = Предыдущий запуск ещё выполняется.

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = Предыдущая инструкция ещё в очереди.

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = Чат был остановлен и не перезапустился автоматически.

# Typed missed slots; $count numeric from node.
schedules-history-missed = { NUMBER($count, useGrouping: "false") ->
    [one] Пропущен { NUMBER($count, useGrouping: "false") } запланированный запуск, пока машина была недоступна.
    [few] Пропущены { NUMBER($count, useGrouping: "false") } запланированных запуска, пока машина была недоступна.
    [many] Пропущено { NUMBER($count, useGrouping: "false") } запланированных запусков, пока машина была недоступна.
   *[other] Пропущено запусков: { NUMBER($count, useGrouping: "false") }. Машина была недоступна.
    }

# Forward-compatible reason in run history.
schedules-history-reason-unknown = Обновите приложение, чтобы увидеть причину этого запуска.

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = Машина отклонила входные данные запуска.

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = Учётные данные запуска не приняты.

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = У создателя расписания не было прав на этот запуск.

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = Запуск использовал несовместимый протокол.

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = Не найден ресурс, необходимый для запуска.

# Historical Conflict.
schedules-history-run-conflict = Другая операция помешала начать запуск.

# Historical Unsupported.
schedules-history-run-unsupported = Машина не поддерживает операцию, необходимую для запуска.

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = Необходимый агент не установлен.

# Historical `SpawnFailed`.
schedules-history-run-spawn = Агент не запустился.

# Historical Unavailable.
schedules-history-run-unavailable = Служба, необходимая для запуска, была недоступна.

# Historical Internal; no private diagnostic.
schedules-history-run-internal = Машина не смогла завершить запуск.

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = История запусков

# Visible session identifier from a run outcome.
schedules-history-session = Сессия { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = Подготовка
# Status of the scheduled session's active first turn.
schedules-history-running = Выполняется
# Status of a run waiting for a permission answer.
schedules-history-waiting = Ожидает разрешения
# Status of a first turn that ended normally.
schedules-history-finished = Завершено
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = Инструкция отправлена
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = Добавлено в текущий ход
# Status of a prompt still in the existing session's queue.
schedules-history-queued = Добавлено в очередь
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = Пропущено
# Status of a failed run, turn, or session.
schedules-history-failed = Ошибка
# Status of a turn stopped by a person.
schedules-history-cancelled = Отменено
# Status of a turn that reached a token or request limit.
schedules-history-limited = Лимит исчерпан
# Status of a turn that the provider refused.
schedules-history-refused = Отклонено
# Status of a session that exited before its turn completed.
schedules-history-session-ended = Сессия завершена
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = Прервано
# Status for a run outcome this client does not recognize.
schedules-history-unknown = Результат неизвестен

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = Сведения о запуске { NUMBER($number, useGrouping: "false") }

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = Назад к запускам

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = Запуска { NUMBER($number, useGrouping: "false") } больше нет в доступной истории.

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = Запланирован на { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = Запуск по расписанию

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = Запуск для наверстывания · Пропущено: { NUMBER($count, useGrouping: "false") }

# A person or device asked for this run.
schedules-history-trigger-manual = Запуск по ручному запросу

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = Причина запуска неизвестна

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = Результат запуска
