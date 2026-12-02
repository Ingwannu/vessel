## New session/workspace creation, shown inline while the draft is pending.
# Provisioning progress. Keep the whole sentence together.
creation-preparing-workspace = جارٍ تجهيز مساحة العمل…
# Agent or shell registration progress.
creation-creating-resource = جارٍ بدء الجلسة…
# Registration succeeded; first-message delivery is a separate stage.
creation-sending-first-message = جارٍ إرسال الرسالة الأولى…
# No command was sent; retry is safe.
creation-queue-full = تعذر الإرسال الآن. أعد المحاولة عندما يصبح التطبيق جاهزًا.
# The node has no required creation capability.
creation-unsupported = لا يدعم هذا المضيف إنشاء الجلسة بهذه الطريقة بعد.
# No side effect was sent to an offline node.
creation-offline = اتصل بالمضيف المحدد، ثم حاول مرة أخرى.
# An explicit node refusal; raw diagnostics are not interpolated here.
creation-refused = رفض المضيف هذه الخطوة. بقيت مسودتك محفوظة.
# Side effect may have committed; never invite blind resubmission.
creation-outcome-unknown = انقطع الاتصال قبل تأكيد النتيجة. تحقق من الجلسة الحالية قبل بدء جلسة جديدة.

# Registration is retained after a known first-message refusal.
creation-registered-retry = أُنشئت الجلسة. أعد إرسال الرسالة الأولى في تلك الجلسة.
# Retries delivery to the already-created session.
creation-retry-first-message = إعادة إرسال الرسالة الأولى

# Workspace launch and primary action; empty Chat creates only a workspace.
creation-create-workspace = إنشاء مساحة عمل

# Launch target: a chat, or only a workspace when there is no payload.
creation-launch-chat = دردشة

# Launch target: the node configured shell, distinct from a stored profile.
creation-launch-shell = طرفية فارغة
