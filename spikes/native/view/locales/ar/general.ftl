## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = عام

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = عرض المحتوى بالبكسل

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = العرض الكامل

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = إعادة ضبط العرض

# Heading over the send preference rows. Short.
general-sending = الإرسال

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = اختصار الإرسال

# Label of the default delivery-mode picker. Short.
general-default-send = إرسال افتراضي

# Queue delivery-mode choice. Short.
general-queue = طابور

# Steer delivery-mode choice. Short.
general-steer = توجيه

# Interrupt delivery-mode choice. Short.
general-interrupt = مقاطعة

# Heading over local preference storage. Short.
general-kept = التخزين

# Label of the preference storage row. Short.
general-preferences = التفضيلات

# Status when preferences last only until this app quits. Short.
general-this-launch = حتى إغلاق Vessel

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = تنتظر الرسالة المرسلة أثناء عمل الوكيل في قائمة الانتظار حتى تنتهي جولته الحالية. إذا كان طلب إذن معلقًا، تقطع الرسالة الجولة فورًا.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = تنضم الرسالة المرسلة أثناء عمل الوكيل إلى الجولة الحالية إذا كان الوكيل يدعم ذلك. وإلا فإنها تقطع الجولة الحالية وتبدأ الجولة التالية.

# Whole hint for interrupt delivery.
general-interrupt-hint = تقطع الرسالة المرسلة أثناء عمل الوكيل الجولة الحالية وتبدأ الجولة التالية.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    يحفظ Vessel التفضيلات على هذا الكمبيوتر ويحمّلها عند كل تشغيل.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = تبقى التفضيلات حتى إغلاق Vessel، إذ لا يوجد على هذا الكمبيوتر مكان متاح لحفظها.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = تبقى التفضيلات حتى إغلاق Vessel، إذ تعذر تحديد مكان حفظها.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = تبقى التفضيلات حتى إغلاق Vessel. أنشأ إصدار أحدث من Vessel الملف { $path } (الإصدار { NUMBER($version, useGrouping: "false") })، وسيبقى الملف كما هو.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = معلومات تخزين التفضيلات غير متاحة.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = مسار ملف التفضيلات

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = تبقى التفضيلات حتى إغلاق Vessel. تعذرت قراءة { $path } ({ $problem ->
        [not-toml] صيغة TOML غير صالحة. تحقق من علامات الاقتباس والأقواس المفتوحة أو من الأسطر التي لا تحتوي على `=`
        [not-json] صيغة JSON غير صالحة
        [unknown-key] يحتوي الملف على مفتاح غير مدعوم
        [duplicate-key] تكرر أحد المفاتيح
        [missing-key] هناك مفتاح مطلوب مفقود
        [wrong-token] يجب أن يشير `token` إلى الملف الذي يحتوي على الرمز بالصيغة token = { "{" } file = "…" { "}" }، ولا يوضع الرمز نفسه هنا
        [wrong-value] نوع إحدى القيم غير صحيح
       *[cannot-open] تعذر فتح الملف. تحقق من مالكه وأذونات الوصول إليه
    }). أصلح الملف أو أزله ثم أعد تشغيل Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = تبقى التفضيلات حتى إغلاق Vessel. تعذرت قراءة { $path }، إذ إن نوع قيمة `{ $field }` غير صحيح. أصلح الملف أو أزله ثم أعد تشغيل Vessel.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = تبقى التفضيلات حتى إغلاق Vessel. تعذرت قراءة { $path } (السطر { NUMBER($line, useGrouping: "false") }، العمود { NUMBER($column, useGrouping: "false") }: { $problem ->
        [not-toml] صيغة TOML غير صالحة. تحقق من علامات الاقتباس والأقواس المفتوحة أو من الأسطر التي لا تحتوي على `=`
        [not-json] صيغة JSON غير صالحة
        [unknown-key] يحتوي الملف على مفتاح غير مدعوم
        [duplicate-key] تكرر أحد المفاتيح
        [missing-key] هناك مفتاح مطلوب مفقود
        [wrong-token] يجب أن يشير `token` إلى الملف الذي يحتوي على الرمز بالصيغة token = { "{" } file = "…" { "}" }، ولا يوضع الرمز نفسه هنا
        [wrong-value] نوع إحدى القيم غير صحيح
       *[cannot-open] تعذر فتح الملف. تحقق من مالكه وأذونات الوصول إليه
    }). أصلح الملف أو أزله ثم أعد تشغيل Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = تبقى التفضيلات حتى إغلاق Vessel. تعذرت قراءة { $path } (السطر { NUMBER($line, useGrouping: "false") }، العمود { NUMBER($column, useGrouping: "false") }: نوع قيمة `{ $field }` غير صحيح). أصلح الملف أو أزله ثم أعد تشغيل Vessel.

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = الإعداد الأولي

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = أعد المرور على المظهر والمزوّدين والمشاريع وإقران الهاتف

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = إظهار الإعداد مجددًا

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = متابعة الإعداد

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = تخطي الإعداد

# Wizard navigation to the previous step.
general-setup-back = خلف

# Wizard primary action before the final step.
general-setup-continue = متابعة

# Wizard primary action on the final step, recording completion.
general-setup-finish = إنهاء

# Wizard step for choosing the visual theme.
general-setup-appearance = المظهر

# Wizard step for connecting a Vessel host.
general-setup-machine = المضيف

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = اقترن بمضيف Vessel لاستخدام موفريه ومشاريعه.

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = الاقتران بمضيف

# Wizard step for reviewing the selected host's providers.
general-setup-providers = الموفرون

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = اطّلع على الموفرين المتاحين وتعليمات تسجيل الدخول إليهم.

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = فتح إعدادات الموفرين

# Wizard step for managing the selected host's projects.
general-setup-projects = المشاريع

# Explanation on the step that links to existing project management.
general-setup-projects-hint = أضف مجلد مشروع على المضيف أو راجع المشاريع التي أُعدّت بالفعل.

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = فتح إعدادات المشاريع

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = التنسيق

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = راجع الأدوات التي يتيحها المضيف للوكلاء.

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = فتح إعدادات الوكلاء

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = الهاتف

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = افتح «الأجهزة» لدعوة هاتفك إلى هذا المضيف.

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = فتح إعدادات الأجهزة

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = ملف إعدادات Paseo

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = الإعدادات الافتراضية للتطبيق

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = استيراد الإعدادات السابقة

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = اختر ملف إعدادات Paseo بصيغة JSON لاستبدال التفضيلات على هذا الكمبيوتر.

# Opens the confirmation and labels its destructive action.
general-restore-defaults = استعادة الإعدادات الافتراضية

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = هل تريد استعادة جميع التفضيلات الافتراضية للتطبيق على هذا الكمبيوتر؟ ستظلّ بيانات المضيفين والمشاريع والمحادثات محفوظة.

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = إلغاء

# One of two app preference operations is still writing.
general-app-settings-saving = جارٍ حفظ التفضيلات…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = حُفظت التفضيلات.

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = تعذر حفظ التفضيلات الآن.

# The chooser or input file could not be opened.
general-app-settings-read-import = تعذرت قراءة ملف التفضيلات المحدد.

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = اختر ملف إعدادات Paseo صالحًا بصيغة JSON لا يزيد حجمه عن 512 كيبيبايت.

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = تعذرت قراءة ملف التفضيلات الحالي، وبقي دون تغيير.

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = تعذرت كتابة التفضيلات، وسيستمر استخدام الإعدادات السابقة.
