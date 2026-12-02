## Settings › Terminals: a machine's terminal profiles (ADR 0117), after
## Paseo's settings.host.terminalProfiles strings, "machine" where Paseo says
## "host". Short labels are buttons.

# The section's title (Paseo's sectionTitle).
terminal-profiles-title = ملفات تعريف الطرفية

# The one card while the machine is not connected (Paseo's unavailable).
terminal-profiles-unavailable = اتصل بهذا المضيف لإدارة ملفات تعريف الطرفية

# The one card while the machine's node predates terminal profiles; Paseo shows nothing then.
terminal-profiles-too-old = عقدة هذا المضيف قديمة جدًا لدعم ملفات تعريف الطرفية. حدّث العقدة لإدارتها هنا.

# The card when the list has no rows (Paseo's emptyState).
terminal-profiles-empty = لا توجد ملفات تعريف. أضف ملفًا لتشغيل الطرفية بأمر محدد.

# The section heading's plus button, its accessible name (Paseo's addProfileTitle). Keep short.
terminal-profiles-add = إضافة ملف تعريف للطرفية

# A row's Move up button, its accessible name (Paseo's moveUp). Keep short.
terminal-profiles-move-up = نقل لأعلى

# A row's Move down button, its accessible name (Paseo's moveDown). Keep short.
terminal-profiles-move-down = نقل لأسفل

# A row's Edit button, its accessible name (Paseo's editProfile). Keep short.
terminal-profiles-edit = تعديل الملف

# A row's Remove button, its accessible name, and the remove confirmation's destructive button (Paseo's remove). Keep short.
terminal-profiles-remove = إزالة

# The edit dialog's title when it adds a row (Paseo's addProfileTitle).
terminal-profiles-add-title = إضافة ملف تعريف للطرفية

# The edit dialog's title when it changes a row (Paseo's editProfileTitle).
terminal-profiles-edit-title = تحرير ملف تعريف الطرفية

# The edit dialog's Name field label (Paseo's nameLabel). Keep short.
terminal-profiles-name-label = الاسم

# The edit dialog's Command field label (Paseo's commandLabel). Keep short.
terminal-profiles-command-label = يأمر

# The edit dialog's Arguments field label (Paseo's argsLabel). Keep short.
terminal-profiles-args-label = الوسائط

# The Name field's placeholder (Paseo's namePlaceholder): a product name, not translated.
terminal-profiles-name-placeholder = Claude Code

# The Command field's placeholder (Paseo's commandPlaceholder): a program's name, not translated.
terminal-profiles-command-placeholder = كلود

# The Arguments field's placeholder (Paseo's argsPlaceholder): a program's option, not translated.
terminal-profiles-args-placeholder = --dangerously-skip-permissions

# Under the Arguments field (Paseo's argsHint).
terminal-profiles-args-hint = وسائط تفصل بينها مسافات وتُمرر إلى الأمر

# Under an empty Name field after Save (Paseo's nameRequired).
terminal-profiles-name-required = الاسم مطلوب

# Under an empty Command field after Save (Paseo's commandRequired).
terminal-profiles-command-required = الأمر مطلوب

# The edit dialog's Save button (Paseo's save). Keep short.
terminal-profiles-save = حفظ

# The Save button's words while the save waits for the machine (Paseo's saving). Keep short.
terminal-profiles-saving = جارٍ الحفظ...

# The dialogs' Cancel button (Paseo's common.actions.cancel). Keep short.
terminal-profiles-cancel = إلغاء

# The remove confirmation's title (Paseo's removeConfirmTitle).
terminal-profiles-remove-title = إزالة الملف؟

# The remove confirmation's message (Paseo's removeConfirmMessage); $name is the profile's name.
terminal-profiles-remove-message = إزالة «{ $name }»؟

# Over the list when a move or removal was not kept (Paseo's common.errors.unableToSave).
terminal-profiles-unable-to-save = غير قادر على الحفظ

# Why a change was not kept: this device may read the machine's settings but not change them.
terminal-profiles-forbidden = لا يملك هذا الجهاز صلاحية تغيير إعدادات هذا المضيف.

# Why a change was not kept: the machine refused it or did not answer.
terminal-profiles-refused = لم يقبل المضيف التغيير. حاول مرة أخرى.

# Why a draft cannot be kept: a field, or the command with its arguments, is longer than a profile may be.
terminal-profiles-too-long = ملف التعريف أطول من الحد المسموح للحفظ.

# Why a draft cannot be kept: a field holds a character a profile may not have (a control character).
terminal-profiles-character = يحتوي ملف التعريف على محرف غير مسموح به.

# Why a draft cannot be kept: the machine already keeps the most profiles it may.
terminal-profiles-too-many = بلغ هذا المضيف الحد الأقصى لملفات التعريف.

# Title and assistive label of the selected machine's hook policy switch.
terminal-profiles-hooks-title = تمكين برامج ربط وكلاء الطرفية

# Explains the notifications and that enabling the switch edits agent config files.
terminal-profiles-hooks-hint = احصل على حالة وكلاء الطرفية وإشعاراتهم. تُثبّت برامج الربط في ملفات إعدادات الوكلاء.

# Failure shown after the machine cannot read or save the hook policy.
terminal-profiles-hooks-refused = تعذرت قراءة برامج ربط وكلاء الطرفية أو تغييرها.

# Retry button after the hook policy could not be read.
terminal-profiles-hooks-retry = إعادة المحاولة
