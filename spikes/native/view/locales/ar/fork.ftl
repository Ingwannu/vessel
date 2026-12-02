## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = تفريع الرسالة
# Our node's one fork target. Keep short.
fork-in-new-session = إنشاء تفرع في جلسة جديدة
# Heading above a fork that never held a conversation.
fork-empty-heading = تعذر بدء التفرع
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = لم ينشئ الوكيل تفرعًا عند النقطة المحددة. لا يمكن متابعة هذه الجلسة. أزلها وحاول مجددًا.
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = لا يستطيع هذا الوكيل إنشاء تفرع للمحادثة. لا يمكن متابعة هذه الجلسة.
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = إزالة
# First line of a fork; title is the origin's session title.
fork-from-title = تفرع من «{ $title }»
# First line when the source's title is unknown or blank.
fork-from-other = تفرع من جلسة أخرى

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = لا يمكن التفرع من النقطة المحددة. اختر جولة أخرى وحاول مجددًا.

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = لا يملك هذا الجهاز صلاحية إنشاء تفرع لهذه المحادثة.

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = حدّث Vessel على الجهاز والمضيف قبل إنشاء التفرع.

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = لم تعد هذه المحادثة متاحة.

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = يتعذر إنشاء تفرع لهذه المحادثة الآن. أعد فتحها قبل إعادة المحاولة.

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = لا يستطيع هذا الوكيل إنشاء تفرعات للمحادثات.

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = وكيل هذه المحادثة غير مثبّت على المضيف.

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = تعذر تشغيل الوكيل لإنشاء التفرع. حاول مرة أخرى.

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = يتعذر على المضيف إنشاء تفرع لهذه المحادثة الآن. حاول لاحقًا.

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = تعذر تأكيد إنشاء التفرع. تحقق من قائمة الجلسات قبل إعادة المحاولة.

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = أُزيلت المحادثة الأصلية.

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = لا يملك هذا الجهاز إذنًا بقراءة المحادثة الأصلية.

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = حدّث Vessel على هذا الجهاز وعلى المضيف لقراءة المحادثة الأصلية.

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = المضيف غير متاح. أعد فتح الجلسة لمحاولة قراءة المحادثة الأصلية مجددًا.

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = تعذرت قراءة المحادثة الأصلية. أعد فتح الجلسة وحاول مجددًا.

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = لم يتمكن الوكيل من بدء التفرع. لا يمكن متابعة هذه الجلسة. أزلها وحاول مجددًا.
