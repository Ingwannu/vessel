## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = إنشاء PR
# The entry while the request runs. Keep short.
pulls-creating = إنشاء PR...
# Toast after the pull request was made. Keep short.
pulls-created = تم إنشاء PR
# Toast when one was already open for the branch. Keep short.
pulls-existing = يوجد بالفعل طلب دمج مفتوح لهذا الفرع
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = عرض PR
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = طلب دمج
# Toast title when making it failed. Keep short.
pulls-failed = فشل في إنشاء PR

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = إنشاء PR غير متاح لأن هذا الفرع ليس لديه أي التزامات جديدة حتى الآن
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = لا يمكن إنشاء طلب دمج لأنك لم تحدد فرعًا
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = لا يمكن إنشاء طلب دمج لأن هذا الفرع لا يحتوي على مستودع GitHub بعيد
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = يتعذر إنشاء طلب الدمج الآن لأن { $host } غير متصل
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = لا يمكن إنشاء طلب الدمج لأن هذا المضيف لم يسجّل الدخول إلى { $host }. شغّل gh auth login على المضيف.
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = لا يمكن إنشاء الطلب لأن { $host } رفض تسجيل دخول هذا المضيف
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = يتعذر إنشاء الطلب الآن لأن { $host } يحد من الطلبات. حاول لاحقًا.
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = يتعذر إنشاء الطلب الآن لأن الوصول إلى { $host } متعذر
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = لا يمكن إنشاء الطلب لأن المضيف يتتبع الحد الأقصى من طلبات الدمج
# Why Create PR is unavailable: the session ended.
pulls-ended = لا يمكن إنشاء طلب دمج لأن الجلسة انتهت
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = يتعذر إنشاء طلب دمج الآن

# The form's title. Keep short.
pulls-form-title = إنشاء طلب دمج
# Title field label. Keep short.
pulls-field-title = العنوان
# Description field label. Keep short.
pulls-field-body = الوصف
# Base branch field label. Keep short.
pulls-field-base = الفرع الهدف
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = الفرع الافتراضي
# Draft check box label. Keep short.
pulls-field-draft = الإنشاء كمسودة
# Close the form without sending. Keep short.
pulls-cancel = إلغاء
# The title is empty.
pulls-title-blank = أدخل عنوانًا
# The title is too long.
pulls-title-long = يجب ألا يزيد العنوان عن 256 محرفًا
# The description is too long.
pulls-body-long = يجب أن يقل حجم الوصف عن 64 كيلوبايت
# The wire refused the title or description for another rule.
pulls-not-accepted = لا يمكن إرسال هذا العنوان أو الوصف

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = ادفع هذا الفرع أولًا قبل فتح طلب دمج له
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = رُفض دفع الفرع
# Refused by the forge; its own message is shown under this.
pulls-rejected = رُفض طلب الدمج
# Refused for a reason this app does not know.
pulls-refused-unknown = لم يُنشأ طلب الدمج

# A pull request's state, beside its icon. Keep short.
pulls-state-open = مفتوح
# A draft's state. Keep short.
pulls-state-draft = مسودة
# A merged one's state. Keep short.
pulls-state-merged = مدمَج
# A closed one's state. Keep short.
pulls-state-closed = مغلق
# A state this app does not know. Keep short.
pulls-state-unknown = مجهول

# Section title. Keep short.
pulls-checks = الفحوص
# Section title. Keep short.
pulls-activity = النشاط
# Checks headline: one failed.
pulls-checks-failure = بعض الفحوصات لم تنجح
# Checks headline: some still run.
pulls-checks-pending = بعض الفحوصات لم تكتمل بعد
# Checks headline: all passed.
pulls-checks-success = نجحت جميع الفحوصات
# Checks headline: none reported.
pulls-checks-none = لا توجد فحوصات
# Checks headline: not read yet.
pulls-checks-unknown = لم تُقرأ نتائج الفحوص بعد
# A count of failing checks. $count is a number.
pulls-count-failing = الفاشلة: { NUMBER($count) }
# A count of running checks. $count is a number.
pulls-count-pending = قيد التنفيذ: { NUMBER($count) }
# A count of passed checks. $count is a number.
pulls-count-passed = الناجحة: { NUMBER($count) }
# More failing checks than listed.
pulls-checks-more = هناك فحوص أخرى فاشلة غير معروضة

# Review verdict. Keep short.
pulls-approved = موافقة
# Review verdict. Keep short.
pulls-changes-requested = طُلبت تغييرات
# Review verdict. Keep short.
pulls-review-required = المراجعة مطلوبة
# Unresolved review threads. $count is a number.
pulls-unresolved = عدد النقاشات غير المحلولة: { NUMBER($count) }

# Mergeability. Keep short.
pulls-merge-ready = جاهز للدمج
# Mergeability. Keep short.
pulls-merge-conflicts = يتعارض مع الفرع الهدف
# Mergeability. Keep short.
pulls-merge-blocked = الدمج محظور بقاعدة
# Mergeability. Keep short.
pulls-merge-unstable = لم تنجح كل الفحوص
# Mergeability. Keep short.
pulls-merge-behind = متأخر عن الفرع الهدف
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = حالة الدمج غير معروفة بعد

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = فتح على { $host }
# Read it from the forge now. Keep short.
pulls-refresh = تحديث
# Empty view title.
pulls-empty-title = لا يوجد طلب سحب بعد
# Empty view description.
pulls-empty-description = أنشئ طلب سحب لنسخة العمل هذه لعرض تفاصيله هنا.

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = نجح
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = فشل
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = قيد التنفيذ

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = دمج PR (squash)
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = دمج PR (merge)
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = دمج PR (rebase)
# A merge entry while the merge runs. Keep short.
pulls-merging = دمج PR...
# Toast after the merge. Keep short.
pulls-merged = تم دمج PR
# Toast title when the merge failed. Keep short.
pulls-merge-failed = فشل دمج PR
# Merge refused: the session has no pull request.
pulls-merge-missing = دمج PR غير متاح لأنه لا يوجد طلب سحب حتى الآن
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = لا يمكن الدمج لأن رقم طلب هذه الجلسة أصبح { $number }
# Merge refused: already merged.
pulls-merge-already = دمج PR غير متاح لأن طلب السحب مدمج بالفعل
# Merge refused: closed.
pulls-merge-closed = دمج PR غير متاح لأن طلب السحب مغلق
# Merge refused: a draft.
pulls-merge-draft = دمج PR غير متاح لأن طلب السحب لا يزال مسودة
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = أضيفت إيداعات جديدة إلى الفرع بعد آخر مراجعة. حدّث ثم أعد محاولة الدمج.
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = لا يمكن الدمج حتى يشير GitHub إلى أن الطلب جاهز
# Merge refused: the repository does not allow the method.
pulls-merge-method = لا يسمح المستودع بطريقة الدمج هذه
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = دمج PR غير متاح هنا لأن هذا المستودع يستخدم قائمة انتظار دمج
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = لا يستطيع GitHub دمج الإيداعات التي راجعتها تحديدًا بهذه الطريقة
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = دمج PR غير متاح الآن لأن GitHub غير متصل
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = رُفض الدمج
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = لم يُدمج الطلب
# Switch label in the pull request view. Keep it one line.
pulls-feedback = إرسال الفحوص الفاشلة والمراجعات إلى الجلسة
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = عرض
# The pane's words when the pull request could not be read.
pulls-pane-failed = فشل تحديث حالة git.
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = إعادة المحاولة
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = المتخطّاة: { NUMBER($count) }
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = نتائج الفحوص: { $parts } (الإجمالي: { NUMBER($total) })
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = الفحوص الفاشلة: { $count }
# A group of checks still running. $count is a number.
pulls-group-pending = الفحوص قيد التنفيذ: { $count }
# A group of passed checks. $count is a number.
pulls-group-passed = الفحوص الناجحة: { $count }
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = الفحوص المتخطّاة: { $count }
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = قيد التنفيذ منذ { $duration }
# The pane's Activity when the pull request has none.
pulls-no-activity = لا يوجد نشاط بعد
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = علق
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = موافقة
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = التغييرات المطلوبة
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = تمت المراجعة
# A review thread with no file, in its header.
pulls-thread-discussion = سلسلة المناقشة
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = تم الحل
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = قديم
# An activity card's age: under a minute.
pulls-age-now = الآن
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = منذ { NUMBER($count) } د
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = منذ { NUMBER($count) } س
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = منذ { NUMBER($count) } ي
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = منذ { NUMBER($count) } شهر
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = منذ { NUMBER($count) } سنة
# A card whose author the forge did not name.
pulls-unknown-author = مجهول
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = إضافة إلى الدردشة
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = جارٍ الإضافة…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = إضافة الكل إلى الدردشة
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = تحديث حالة Git و{ $forge }
# The refresh icon's name while it reads.
pulls-refreshing = جارٍ التحديث
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = ينسخ
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = إجراءات التعليق
# The name of the button that opens a review thread's menu.
pulls-thread-actions = إجراءات سلسلة النقاش
