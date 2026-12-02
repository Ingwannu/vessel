## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = ملء الشاشة
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = الخروج من ملء الشاشة
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = وكيل الرسائل...
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = إدخال الطرفية
# Built-in /exit description in autocomplete.
composer-shell-client-exit = أرشفة الوكيل الحالي
# Built-in /clear description in autocomplete.
composer-shell-client-clear = أرشفة هذا الوكيل وابدأ مسودة جديدة
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = اختر مشروعًا لعرض الأوامر
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = اختر نموذجًا لعرض الأوامر
# Pending provider command discovery.
composer-shell-commands-loading = جارٍ تحميل الأوامر...
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = تعذر تحميل الأوامر
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = جارٍ الإرسال…
# Editor retained in a view-only context.
composer-shell-read-only = هذه المحادثة للقراءة فقط.
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = لم يُعثر على ملف مطابق في مساحة العمل هذه.
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = هذا الملف خارج مجلدات مساحة العمل المتاحة.
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] لا يوفر هذا الموفر قائمة أوامر.
    [version] حدّث Vessel على هذا الجهاز وعلى المضيف لتحميل الأوامر.
    [access] لا يملك هذا الجهاز إذنًا لتحميل الأوامر.
    [disconnected] اتصل بهذا المضيف لعرض الأوامر.
    [invalid] تعذر استخدام إعدادات المسودة لتحميل الأوامر.
   *[unavailable] تعذر تحميل الأوامر. حاول مرة أخرى.
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = ما الذي تريد العمل عليه؟

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = أصلح اختبارًا يفشل في هذا المشروع

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = اشرح بنية هذا المشروع

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = خطط للخطوة التالية لهذه الميزة

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = اعثر على خطأ في هذا المشروع وأصلحه

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = المجلد الرئيسي

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = ماذا ينبغي للوكيل أن يفعل؟ (البدء: { $key })

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = اطلب من الوكيل… (الإرسال: { $key })
