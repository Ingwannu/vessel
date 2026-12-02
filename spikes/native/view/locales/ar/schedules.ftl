## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = كل المضيفين

# Active filter empty title; centred, short.
schedules-empty-active = لا توجد مهام مجدولة نشطة

# Ended filter empty title; centred, short.
schedules-empty-ended = لا توجد مهام مجدولة منتهية

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = لا توجد مهام مجدولة في حالات أخرى

# Active empty description below the calendar-clock glyph.
schedules-empty-description = تشغّل المهام المجدولة الوكلاء وفق التكرار المحدد.

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = تعذر تحميل المهام المجدولة

# Ghost load-error retry and safe host retry action; short.
schedules-retry = إعادة المحاولة

# Cancel schedule deletion; short.
schedules-cancel = إلغاء

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = جارٍ الإيقاف المؤقت…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = جارٍ الاستئناف…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = جارٍ البدء…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = جارٍ الحذف…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = دردشة بلا عنوان

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = تفاصيل الدردشة غير متاحة

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = تفاصيل المشروع غير متاحة

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = تفاصيل شجرة العمل غير متاحة

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = مجلد الوكيل الافتراضي

# History clause when the node reports no past run; short.
schedules-never-run = لم تُشغّل بعد

# List unavailable because the peer has no schedule method.
schedules-failed-older = حدّث هذا المضيف لاستخدام المهام المجدولة.

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = تعذر الاتصال بالمضيف. تحقق من اتصاله وحاول مجددًا.

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = لا تزال طلبات جدولة أخرى قيد التنفيذ. حاول بعد قليل.

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = أعاد المضيف ردًا غير متوقع. حدّث قبل إعادة المحاولة.

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = أعد فتح التطبيق لإرسال مزيد من طلبات الجدولة.

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = لا يستطيع هذا الجهاز عرض المهام المجدولة لهذا المضيف.

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = لم يقبل المضيف هذه المهمة. حدّث القائمة وتحقق من إعداداتها.

# Device credential no longer accepted.
schedules-failed-unauthorized = أعد اقتران هذا الجهاز بالمضيف.

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = حدّث التطبيق وهذا المضيف لكي يتمكنا من الاتصال.

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = لم تعد المهمة المجدولة أو وجهتها متاحة. حدّث القائمة.

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = تغيّرت المهمة أو لا يمكن تشغيلها في حالتها الحالية. حدّث القائمة.

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = لا يستطيع هذا المضيف تنفيذ إجراء الجدولة المطلوب.

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = ثبّت وكيل هذه المهمة على المضيف قبل تشغيلها.

# Node could not start the scheduled agent.
schedules-failed-spawn = تعذر على المضيف بدء تشغيل الوكيل. تحقق من تثبيته ومجلده.

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = المضيف مشغول أو قيد الإغلاق. حاول مجددًا بعد قليل.

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = تعذر على المضيف إكمال الطلب. حدّث قبل إعادة المحاولة.

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = يتعذر عرض بعض تفاصيل المهمة. حدّث التطبيق وحاول مجددًا.

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = الآن

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = منذ { NUMBER($count, useGrouping: "false") } د

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = منذ { NUMBER($count, useGrouping: "false") } س

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = منذ { NUMBER($count, useGrouping: "false") } ي

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { NUMBER($day, useGrouping: "false") } { formats-month }

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = الإنشاء: { $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = قريبًا

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = بعد { NUMBER($count, useGrouping: "false") } د

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = بعد { NUMBER($count, useGrouping: "false") } س

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = بعد { NUMBER($count, useGrouping: "false") } ي

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = هل تريد حذف «{ $title }»؟ لا يمكن التراجع عن هذا الإجراء.

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = حذف

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = تعذر تأكيد هذا الإجراء، وربما اكتمل. تحقق من الحالة الحالية قبل إعادة المحاولة.

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = لا يوجد مضيفون مطابقون

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = إجراءات المهمة المجدولة

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = إجراءات الفحص الدوري

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = المهام المجدولة غير متاحة في هذه النسخة للمتصفح.

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = التصفية حسب المضيف

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = ميزة الجدولة هذه غير متاحة في هذه النسخة.

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = تغيّر اتصال المضيف. حدّث قبل إعادة المحاولة.

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = لم يردّ المضيف في الوقت المحدد. تحقق من اتصاله وحاول مجددًا.

# Runnable bucket label and active status badge.
schedules-active = نشط

# Filter for schedules that have finished.
schedules-ended = توقفت

# A newer node reported a status this app does not recognize.
schedules-unknown = غير معروفة

# Status badge for an explicitly paused schedule.
schedules-paused = موقوفة مؤقتًا

# Status badge when a schedule has used its run allowance.
schedules-finished = مكتملة

# Status badge when the schedule reached its expiry time.
schedules-expired = منتهية الصلاحية

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = لم يعد لمن أنشأها حق الوصول

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = الوجهة غير متاحة

# Row notice when the paired device cannot change the schedule.
schedules-read-only = يمكن لهذا الجهاز عرض المهام المجدولة لهذا المضيف فقط.

# Row menu action to stop future automatic runs.
schedules-pause = إيقاف المهمة مؤقتًا

# Row menu action to allow automatic runs again.
schedules-resume = استئناف المهمة المجدولة

# Row menu action to request one run outside the cadence.
schedules-run-now = تشغيل الآن

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = حذف المهمة المجدولة

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = حذف الفحص الدوري

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = يتطلب إصدارًا أحدث من التطبيق

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = آخر تشغيل: { $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = التشغيل التالي: { $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }: بلغ الحد الأقصى للمهام المجدولة التي أنشأها المستخدمون ({ NUMBER($count) }).

# Cadence label for once per minute.
schedules-every-minute = كل دقيقة

# Cadence label for once on each hour boundary.
schedules-every-hour = كل ساعة

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = في الدقيقة { $minute } من كل ساعة

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } في { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = كل { $duration }

# Cadence label for an elapsed interval of one day.
schedules-every-day = كل يوم

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { $count ->
    [one] يوم واحد
    [two] يومين
    [few] { NUMBER($count) } أيام
   *[other] { NUMBER($count) } يومًا
    }

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { $count ->
    [one] ساعة واحدة
    [two] ساعتين
    [few] { NUMBER($count) } ساعات
   *[other] { NUMBER($count) } ساعة
    }

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { $count ->
    [one] دقيقة واحدة
    [two] دقيقتين
    [few] { NUMBER($count) } دقائق
   *[other] { NUMBER($count) } دقيقة
    }

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { $count ->
    [one] ثانية واحدة
    [two] ثانيتين
    [few] { NUMBER($count) } ثوانٍ
   *[other] { NUMBER($count) } ثانية
    }

# Day group in a fixed-time cron description.
schedules-daily = يوميًا

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = أيام العمل

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = عطلة نهاية الأسبوع

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = أيام الاثنين

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = أيام الثلاثاء

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = أيام الأربعاء

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = أيام الخميس

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = أيام الجمعة

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = أيام السبت

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = أيام الأحد

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = جدولة مهمة مجدولة تكرار أتمتة

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = كل دقيقة

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = كل ساعة

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = يوميًا الساعة 9:00

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = أيام العمل الساعة 9:00

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = الاثنين الساعة 9:00

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = أدخل اسمًا قصيرًا في سطر واحد من دون محارف تحكم.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = أدخل توجيهًا لا يتجاوز { NUMBER($maximum, useGrouping: "false") } بايت بترميز UTF-8. لا تستخدم محارف تحكم عدا علامات الجدولة وفواصل الأسطر.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = أدخل عددًا صحيحًا من 1 إلى { NUMBER($maximum, useGrouping: "false") } أو اترك الحقل فارغًا لعدد غير محدود من مرات التشغيل.

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = أعاد المضيف معاينة مختلفة أو ناقصة. لن تظهر أوقات التشغيل.

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = لا يستطيع المضيف معاينة القاعدة. يمكنك حفظها دون معاينة.

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = مهمة مجدولة جديدة

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = تعديل مهمة مجدولة

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = إنشاء مهمة مجدولة

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = حفظ التغييرات

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = الاسم

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = التوجيه

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = المضيف

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = المشروع

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = النموذج

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = التفكير

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = الوضع

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = الأرشفة عند الانتهاء

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = الحد الأقصى للتشغيل

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = خياري

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = ماذا ينبغي للوكيل أن يفعل في كل مرة تشغيل؟

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = غير محدود

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = التكرار

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = المنطقة الزمنية

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = اختيار مشروع

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = حدد النموذج

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = اختيار منطقة زمنية

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = تعبير cron مخصّص

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = البحث في المشاريع…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = البحث في النماذج…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = البحث في خيارات الاستدلال…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = أوضاع البحث...
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = البحث في المناطق الزمنية…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = لم يُعثر على مشاريع
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = لم يُعثر على نماذج
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = لم يُعثر على خيارات استدلال
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = لم يُعثر على أوضاع
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = لم يُعثر على مناطق زمنية
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = لا توجد خيارات مطابقة
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = جارٍ التحميل
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = إعادة المحاولة
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = جارٍ إعادة المحاولة…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = لا توجد نماذج تطابق بحثك

# Schedule form control or status.
schedules-form-zone-invalid = أدخل منطقة زمنية من IANA، مثل Asia/Seoul.

# Schedule form control or status.
schedules-form-cron-invalid = أدخل تعبير cron صالحًا من خمسة حقول.

# Schedule form control or status.
schedules-form-ownership = ستستخدم عمليات التشغيل التالية هوية من يحفظ هذه التغييرات.

# Schedule form control or status.
schedules-form-default-model = النموذج الافتراضي

# Schedule form control or status.
schedules-form-default-choice = الافتراضي

# Schedule form control or status.
schedules-form-saving = جارٍ الحفظ...

# Schedule form control or status.
schedules-form-script = تعبير cron

# Schedule form control or status.
schedules-form-no-machine = اتصل بمضيف لإنشاء مهمة مجدولة.

# Accessible name of the row that opens the editor.
schedules-form-edit-row = تعديل المهمة المجدولة «{ $title }»

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · التشغيل التالي: { DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · لا تتوفر معاينة على هذا المضيف

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = نبضة دورية
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = عرض الفحص الدوري «{ $title }»
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = الوجهة
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = يغلق
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = يتطلب تغيير تكرار الفحص الدوري عقدة أحدث.

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = تعديل الفحص الدوري
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = تعديل الفحص الدوري «{ $title }»
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = عرض عمليات التشغيل

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = سجل التشغيل · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = لا توجد عمليات تشغيل بعد

# Close the read-only history dialog; short.
schedules-history-close = يغلق

# Explicit history reload; short.
schedules-history-refresh = تحديث

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = فتح الدردشة

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = التشغيل { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = عملية التشغيل السابقة ما زالت قيد التنفيذ.

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = التوجيه السابق ما زال في قائمة الانتظار.

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = توقفت الدردشة ولم تُشغّل مجددًا تلقائيًا.

# Typed missed slots; $count numeric from node.
schedules-history-missed = عدد عمليات التشغيل المجدولة التي فاتت أثناء عدم توفر المضيف: { NUMBER($count, useGrouping: "false") }.

# Forward-compatible reason in run history.
schedules-history-reason-unknown = حدّث التطبيق لعرض سبب عملية التشغيل هذه.

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = رفض المضيف بيانات الإدخال لعملية التشغيل.

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = لم تُقبل بيانات الاعتماد المستخدمة في عملية التشغيل.

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = لم تكن لهوية منشئ المهمة صلاحية تنفيذ عملية التشغيل.

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = استخدمت عملية التشغيل بروتوكولًا غير متوافق.

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = لم يُعثر على مورد تحتاجه عملية التشغيل.

# Historical Conflict.
schedules-history-run-conflict = منعت عملية أخرى بدء التشغيل.

# Historical Unsupported.
schedules-history-run-unsupported = لم يدعم المضيف إجراءً تحتاجه عملية التشغيل.

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = الوكيل المطلوب غير مثبّت.

# Historical `SpawnFailed`.
schedules-history-run-spawn = تعذر بدء تشغيل الوكيل.

# Historical Unavailable.
schedules-history-run-unavailable = لم تتوفر خدمة تحتاجها عملية التشغيل.

# Historical Internal; no private diagnostic.
schedules-history-run-internal = تعذر على المضيف إكمال عملية التشغيل.

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = سجل التشغيل

# Visible session identifier from a run outcome.
schedules-history-session = الجلسة { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = جارٍ التجهيز
# Status of the scheduled session's active first turn.
schedules-history-running = قيد التنفيذ
# Status of a run waiting for a permission answer.
schedules-history-waiting = بانتظار الإذن
# Status of a first turn that ended normally.
schedules-history-finished = اكتمل
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = أُرسل التوجيه
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = أُضيف إلى الجولة الحالية
# Status of a prompt still in the existing session's queue.
schedules-history-queued = أُضيف إلى قائمة الانتظار
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = تم التخطي
# Status of a failed run, turn, or session.
schedules-history-failed = فشل
# Status of a turn stopped by a person.
schedules-history-cancelled = تم الإلغاء
# Status of a turn that reached a token or request limit.
schedules-history-limited = تم بلوغ الحد
# Status of a turn that the provider refused.
schedules-history-refused = رُفض
# Status of a session that exited before its turn completed.
schedules-history-session-ended = انتهت الجلسة
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = توقف
# Status for a run outcome this client does not recognize.
schedules-history-unknown = النتيجة غير معروفة

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = تفاصيل التشغيل { NUMBER($number, useGrouping: "false") }

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = العودة إلى قائمة التشغيل

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = التشغيل { NUMBER($number, useGrouping: "false") } لم يعد موجودًا في السجل المتاح.

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = الموعد المحدد: { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = تشغيل مجدول

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = تشغيل تعويضي · المواعيد الفائتة: { NUMBER($count, useGrouping: "false") }

# A person or device asked for this run.
schedules-history-trigger-manual = تشغيل بطلب يدوي

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = سبب التشغيل غير معروف

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = مخرجات التشغيل
