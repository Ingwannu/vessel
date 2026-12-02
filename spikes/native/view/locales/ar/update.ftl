## Updates in the title bar, About and the updated-on-start banner.
## About follows Paseo settings.about, desktop.updates.status and desktop.daemon.logs.
## Title-bar wording keeps the existing Zed-inspired labels. Values are data,
## and every dynamic message is formatted before a frame is drawn.

# Title bar while checking for a build. Keep short.
update-checking = جارٍ التحقق من التحديثات…

# Title-bar action once a build is ready. Keep short.
update-restart = إعادة التشغيل للتحديث

# Title-bar status when an attempt fails. Keep short.
update-failed = فشل التحديث

# Title-bar retry action. Keep short.
update-try-again = إعادة المحاولة

# Settings page title. Keep short.
update-about = عن

# About: running app's version row title. Keep short.
update-app-version = نسخة التطبيق

# About: hint below the running version's row title. Keep short.
update-this-device = هذا الجهاز

# About: update status row title. Keep short.
update-app-updates = تحديثات التطبيق

# About: check now action. Keep short.
update-check = يفحص

# About: check action while waiting. Keep short.
update-checking-short = جارٍ التحقق...

# About: install action before a newer build is ready. Keep short.
update-update = تحديث

# About: a check is running.
update-status-checking = جارٍ التحقق من وجود تحديثات للتطبيق...

# About: the running build is the newest.
update-status-up-to-date = التطبيق محدث.

# About: the attempt failed; the safe explanation is shown below.
update-status-failed = فشل في تحديث التطبيق.

# About: no check has been made this run.
update-status-idle = لم يتم التحقق من حالة التحديث بعد.

# About: application log row title. Keep short.
update-log-file = ملف السجل

# About: open the log folder. Keep short.
update-open-logs = فتح السجلات

# About and General: copy a folder's path. Keep short.
update-copy-path = نسخ المسار

# Frame notice after the log folder path was copied.
update-log-path-copied = تم نسخ مسار السجل.

# About: no log folder path is known.
update-log-unavailable = مسار السجل غير متاح

# About: open this build's release notes. Keep short.
update-whats-new = ما الجديد

# About: hint below the release-notes action.
update-whats-new-hint = ملاحظات إصدار هذه النسخة

# Install confirmation dialog title. Keep short.
update-install-title = تثبيت تحديث سطح المكتب

# Install confirmation: this app on this computer will be replaced.
update-install-message = سيُحدّث Vessel على هذا الكمبيوتر

# Install confirmation action. Keep short.
update-install-confirm = تثبيت التحديث

# Close install confirmation without installing. Keep short.
update-cancel = إلغاء

# About: automatic-update switch label. Keep short.
update-automatic = التحديث تلقائيًا

# About: effect of disabling automatic checks.
update-automatic-note = عند إيقافه، لا يتحقق Vessel من إصدار جديد إلا عند طلب ذلك.

# About: the development build has no updater.
update-no-updates = نسخة التطوير هذه لا تحدّث نفسها.

# Dismiss the updated-on-start banner. Keep short.
update-dismiss = تجاهل

# Title-bar progress. $percent is a numeric percentage. Keep short.
update-downloading = جارٍ تنزيل التحديث… { NUMBER($percent) }٪

# Banner after restarting into a build. $label is its raw release label.
update-updated-to = تم التحديث إلى { $label }

# Numbered build display. $label is the release label without v; words such as dev stay data.
update-version = v{ $label }

# About install action for a ready numbered build. $label has no v prefix. Keep short.
# $kind selects a numbered release or a build word such as dev.
update-update-to = { $kind ->
    [numbered] التحديث إلى الإصدار v{ $label }
   *[word] التحديث إلى { $label }
    }

# About: a numbered build is downloading. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-downloading = { $kind ->
    [numbered] يتوفر التحديث v{ $label }. جارٍ التنزيل…
   *[word] يتوفر التحديث { $label }. جارٍ التنزيل…
    }

# About: a numbered build is ready. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-ready = { $kind ->
    [numbered] التحديث جاهز: v{ $label }
   *[word] التحديث جاهز: { $label }
    }

# Safe fallback only if message preparation itself fails; diagnostics stay in logs.
update-details-unavailable = معلومات التحديث غير متاحة.

# Update failure recovery: check. Diagnostics stay in logs.
update-problem-check = تعذر إكمال التحقق من التحديث. حاول لاحقًا.

# Update failure recovery: feed too large. Diagnostics stay in logs.
update-problem-feed-too-large = معلومات التحديث كبيرة جدًا لهذا التطبيق. حاول لاحقًا.

# Update failure recovery: feed invalid. Diagnostics stay in logs.
update-problem-feed-invalid = تعذرت قراءة معلومات التحديث. حاول لاحقًا.

# Update failure recovery: feed unverified. Diagnostics stay in logs.
update-problem-feed-unverified = تعذر التحقق من معلومات التحديث، وبقي التطبيق دون تغيير.

# Update failure recovery: feed new format. Diagnostics stay in logs.
update-problem-feed-new-format = لا يستطيع التطبيق قراءة تنسيق التحديث الأحدث. ثبّت آخر إصدار يدويًا.

# Update failure recovery: no build. Diagnostics stay in logs.
update-problem-no-build = لا يتضمن التحديث نسخة لهذا الجهاز.

# Update failure recovery: download. Diagnostics stay in logs.
update-problem-download = تعذر تنزيل التحديث. تحقق من الاتصال وحاول مجددًا.

# Update failure recovery: download write. Diagnostics stay in logs.
update-problem-download-write = تعذر حفظ التحديث في مجلد التطبيق. تحقق من صلاحيات الكتابة وحاول مجددًا.

# Update failure recovery: download integrity. Diagnostics stay in logs.
update-problem-download-integrity = تعذر التحقق من التنزيل، فلم يُثبّت التحديث. حاول مجددًا.

# Update failure recovery: install write. Diagnostics stay in logs.
update-problem-install-write = تعذر على التحديث استبدال التطبيق. تحقق من صلاحيات الكتابة في المجلد وحاول مجددًا.

# Update failure recovery: unsupported. Diagnostics stay in logs.
update-problem-unsupported = هذه النسخة لا تحدّث نفسها. ثبّت آخر إصدار يدويًا.

# Update failure recovery: interrupted. Diagnostics stay in logs.
update-problem-interrupted = انقطع التحديث. حاول مجددًا.

# Update failure recovery: restart. Diagnostics stay in logs.
update-problem-restart = تعذر تشغيل التطبيق بعد تحديثه. ما زال Vessel مفتوحًا. أعد تشغيله.
