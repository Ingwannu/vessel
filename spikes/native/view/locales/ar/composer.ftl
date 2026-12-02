## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] يتعذر على الوكيل إجراء هذا التغيير الآن.
    [not-offered] لم يعد الوكيل يوفر هذا الخيار. اختر خيارًا آخر.
    [read-only] يستطيع هذا الجهاز عرض المضيف فقط ولا يمكنه تغيير الجلسة.
    [gone] لم تعد هذه الجلسة قيد التشغيل على مضيفها.
    [unsupported] لا يمكن لهذا الوكيل تغيير خياراته أثناء تشغيل الجلسة.
    [unavailable] تعذر إرسال التغيير الآن. حاول مجددًا بعد قليل.
   *[other] لم يُطبّق التغيير. حاول مرة أخرى.
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = تعذر تحديث القائمة، وقد تكون بياناتها قديمة.

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = لم يتم العثور على أي أوامر

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = تظهر أوامر هذا الوكيل هنا بعد تشغيل إحدى جلساته.

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = إضافة مرفق
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = أضف صورة
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = رفع ملف
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = ملف
# A pill's second line: the session's agent takes no images.
composer-file-no-images = لا يقبل هذا الوكيل الصور
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = لا يقبل هذا الوكيل الصوت
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = الملف أكبر من الحد المسموح لإرساله
# A pill's second line: an empty file.
composer-file-empty = الملف فارغ
# A pill's second line: more files than one message may carry.
composer-file-too-many = عدد الملفات كبير جدًا لرسالة واحدة
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = عدد الصور كبير جدًا لرسالة واحدة
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = نوع الصورة لا يطابق امتداد اسم الملف
# A pill's second line: the file changed while it was sent.
composer-file-changed = تغيّر الملف أثناء إرساله
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = تعذرت قراءة الملف
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = تعذر رفع الملف. انقر لإعادة المحاولة

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = جارٍ تحميل الصورة…
# Image viewer action or status; a complete label.
composer-image-failed = تعذر تحميل الصورة
# Image viewer action or status; a complete label.
composer-image-close = إغلاق الصورة
# Image viewer action or status; a complete label.
composer-image-zoom-in = تكبير
# Image viewer action or status; a complete label.
composer-image-zoom-out = تصغير
# Image viewer action or status; a complete label.
composer-image-reset = إعادة ضبط التكبير

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = تعذر فتح منتقي الملفات

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = تعذر استئناف الجلسة. بقيت مرفقاتك محفوظة.

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = جارٍ تحميل الملفات...

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = لم يُعثر على ملفات

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = تعذر تحميل الملفات. عدّل الإشارة لإعادة المحاولة.

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = عنصر في المتصفح

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = تعليقات المراجعة

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = سجل المحادثة

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = سياق طلب الدمج

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = بلاغ

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = مورد إضافة

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = تعذر التحقق من أنواع المرفقات التي يقبلها الوكيل. انقر لإعادة المحاولة.

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = لصق صورة

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = لا توجد صورة في الحافظة

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = لا يمكن لصق هذا التنسيق بعد. اختر صورة PNG أو JPEG أو GIF أو WebP.


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = هناك عملية إرسال مرفقات معلقة


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = مرفقات السياق أكثر من الحد المسموح


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = مرفق السياق غير صالح أو كبير جدًا


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = ينتمي هذا المرفق إلى مساحة عمل أخرى


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = مرفقات السياق غير متاحة الآن


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = تعذر حفظ المرفق على هذا الجهاز. بقي الملف الأصلي دون تغيير.


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = قد تخص هذه المرفقات المحفوظة رسالة أُرسلت قبل إعادة التشغيل. لن يتاح الإرسال حتى تتأكد نتيجة تسليمها.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = لم تُرسل الرسالة. بقيت المرفقات المجهزة محفوظة.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = جارٍ تجهيز المرفقات…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = حُفظت الرسالة المرفقة لأن تسليمها لم يتأكد، ولن تُرسل مجددًا تلقائيًا.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = إعادة محاولة إرسال هذه الرسالة


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = جارٍ إرسال الرسالة المحفوظة مع مرفقاتها…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = نص

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = المحادثة السابقة

# A sent message's review pill, its first line.
composer-sent-review = مراجعة

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = فتح مرفق المراجعة

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = افتح مرفق عنصر المتصفح

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = فتح مرفق السياق

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = فتح سجل المحادثة المرفق

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = عدد التعليقات: { NUMBER($count) }

# Retry the captured sent image after its download failed.
composer-image-retry = إعادة تحميل الصورة

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = تعذّر تجهيز أحد المرفقات. لم تُرسل الرسالة.

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = تحرير المسودة

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = الرسالة غير المرسلة والمسودة الحالية أطول من الحد المسموح به عند دمجهما.
