## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = جارٍ التحقق من صلاحيات هذا الاتصال

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = التحقق من الصلاحيات

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = لا يستطيع هذا الاتصال إدارة الأجهزة المقترنة. استخدم اتصالًا يتمتع بصلاحيات المسؤول.


# Authority read failed because the selected admission was replaced.
device-authority-changed = تعذر التحقق من الصلاحيات لأن اتصال المضيف تغيّر. أعد التحقق.

# Authority read failed because its original transport closed.
device-authority-offline = تعذر التحقق من الصلاحيات لأن المضيف انقطع. أعد الاتصال وتحقق مجددًا.

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = تعذر التحقق من الصلاحيات بأمان. أعد فتح التطبيق وحاول مرة أخرى.

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = تعذر التحقق من الصلاحيات لأن المضيف أعاد ردًا غير صالح. أعد المحاولة.

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = لم تتأكد صلاحيات الإدارة لهذا الاتصال. تحقق من الصلاحيات قبل إعادة المحاولة.

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = لا يستطيع هذا المضيف الإبلاغ عن صلاحيات الاتصال. حدّث Vessel عليه وأعد الاتصال.

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = تعذر التحقق من صلاحيات الاتصال. أعد الاتصال بهذا المضيف وحاول مجددًا.

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = تعذر التحقق من صلاحيات الاتصال الآن. حاول مرة أخرى.

# Short settings row title above the known non-admin explanation.
device-authority-management = إدارة الأجهزة

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = النتيجة غير مؤكدة
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = تعذر تأكيد إنشاء رابط الاقتران، فلا يمكن عرضه بأمان. أنشئ رابطًا جديدًا عند الحاجة.
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = تعذر تأكيد إلغاء الصلاحيات. تحقق من الأجهزة المقترنة قبل إعادة المحاولة، وأعد الاتصال أولًا إذا لزم الأمر.
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = تعذر تأكيد إنشاء رابط الاقتران أو إلغاء الصلاحيات. تحقق من الأجهزة المقترنة قبل إعادة المحاولة. أعد الاتصال وأنشئ رابطًا جديدًا عند الحاجة.
