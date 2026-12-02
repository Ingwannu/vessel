## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = الإضافات

# Warning title at the top of the page. No values.
plugins-trusted-title = ثبّت الإضافات التي تثق بها فقط

# Warning text under its title. No values.
plugins-trusted-description = تعمل الإضافات على هذا المضيف دون عزل. ثبّت فقط الشيفرة التي تثق بها.

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = تمكين الإضافات

# Hint under the machine-wide switch. No values.
plugins-global-hint = مفتاح عام لكل الإضافات المُعدّة

# Label above the install field; keep short. No values.
plugins-source-label = مصدر الإضافة

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = مجلد على هذا المضيف، مثل ~/… أو /…

# Button that installs the field's source; keep short. No values.
plugins-install = تثبيت إضافة

# The install button while it installs; keep short. No values.
plugins-installing = جارٍ التثبيت...

# Status badge of a running plugin; keep short. No values.
plugins-status-running = قيد التشغيل

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = عاجز

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = تعذر التشغيل

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = إجراءات { $id }

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }: تمكين

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }: تعطيل

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = إعادة التحميل

# The reload row while it reloads; keep short. No values.
plugins-reloading = جارٍ إعادة التحميل…

# Status and reload action for an open plugin settings document.
plugins-document-loading = جارٍ تحميل الإعدادات...

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = جارٍ حفظ الإعدادات…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = تعذرت قراءة مستند الإعدادات.

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = إعادة تحميل الإعدادات

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = إزالة

# The remove row while it removes; keep short. No values.
plugins-removing = جارٍ الإزالة...

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = السجلات

# Note after an install. $id is the installation made.
plugins-installed = ثُبّتت { $id }

# Note after a reload.
plugins-reloaded = أُعيد تحميل { $id }

# Note after a plugin's switch was turned on.
plugins-enabled = مُكّنت { $id }

# Note after a plugin's switch was turned off.
plugins-disabled = عُطّلت { $id }

# Note after a removal.
plugins-removed = أُزيلت { $id }

# Note after a removal was cancelled.
plugins-kept = بقيت { $id } محفوظة

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = الإضافات مُمكّنة

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = الإضافات معطلة

# Title of the removal question.
plugins-remove-title = إزالة { $id }؟

# Text of the removal question. No values.
plugins-remove-message = ستُزال الإعدادات وسيبقى مجلد المصدر.

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = إلغاء

# Warning title while the machine is not connected. No values.
plugins-offline-title = مضيف الإضافات غير متصل

# Warning text under it. No values.
plugins-offline-description = أعد الاتصال بهذا المضيف لإدارة إضافاته.

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = حدّث هذا المضيف لإدارة الإضافات

# Shown while the list is first read. No values.
plugins-loading = جارٍ تحميل الإضافات…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = تعذر تحميل الإضافات

# Button that reads the list again; keep short. No values.
plugins-retry = إعادة المحاولة

# Shown when nothing is installed. No values.
plugins-empty = لا توجد إضافات مُعدّة

# A row's source line. $path is the directory on the machine.
plugins-directory = المجلد: { $path }

# Title of a plugin's logs dialog.
plugins-logs-title = السجلات: { $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = جارٍ تحميل السجلات…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = تحديث

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = جارٍ التحديث…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = تعذر تحميل سجلات الإضافة

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = لا مخرجات للإضافة بعد

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = المضيف غير متصل. تحقق من أنه يعمل وأن Vessel قيد التشغيل عليه.

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = انقطع الاتصال قبل وصول الرد. ربما اكتملت العملية.

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = لم يردّ المضيف في الوقت المحدد. ربما اكتملت العملية.

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = يعمل هذا المضيف بإصدار أقدم من Vessel. حدّثه لاستخدام هذه الميزة.

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = رفض المضيف العملية ({ $code }).

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = مضيف الإضافة غير متصل.

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = واجهة الإضافة هذه غير متاحة.

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = إغلاق الإضافة

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = يغلق

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = يتطلب تغيير هذا الإعداد صلاحيات المسؤول على { $machine }.

plugins-paseo-installations-failed = تعذّر تحميل الإضافات المضبوطة

plugins-paseo-catalog-failed = تعذّر تحميل دليل الإضافات من الخدمة الخلفية

plugins-paseo-empty = لم يُعثر على إضافات في هذا المضيف

plugins-paseo-client-bundle = حزمة العميل متاحة في Electron

plugins-paseo-daemon-only = إضافة تعمل في الخدمة الخلفية فقط

plugins-paseo-catalog-entry = نشرتها الخدمة الخلفية

plugins-paseo-back = العودة إلى الإضافات

plugins-paseo-stdout = المخرجات القياسية

plugins-paseo-stderr = مجرى الأخطاء القياسي

plugins-paseo-enable-action = تفعيل

plugins-paseo-disable-action = تعطيل

plugins-paseo-changing = جارٍ تغيير الإضافة…

plugins-paseo-change-refused = رفضت الخدمة الخلفية تغيير الإضافة.

plugins-paseo-change-unconfirmed = تعذّر تأكيد تغيير الإضافة. تحقّق من حالتها الحالية.

plugins-paseo-native-host-agents = وكلاء المضيف

plugins-paseo-native-workspace-sidebar = مساحات عمل نموذجية

plugins-paseo-native-counter = عدّاد الإضافة

plugins-paseo-native-list-agents = عرض وكلاء المضيف المحدد

plugins-paseo-native-agent-count = عدد الوكلاء الذين أعادهم هذا المضيف: { $count }

plugins-paseo-native-page-count = عدد الوكلاء في الصفحة الأولى: { $count }

plugins-paseo-native-increment = عدّاد RPC: { $value }

plugins-paseo-native-choose-workspace = افتح مساحة عمل لاستخدام لوحة الإضافة هذه.

plugins-paseo-native-request-pending = في انتظار ردّ الخدمة الخلفية…

plugins-paseo-native-read-failed = تعذّر إكمال طلب الإضافة.

plugins-paseo-native-projects = المشاريع

plugins-paseo-native-workspaces = مساحات العمل

plugins-paseo-native-choose-project = اختر مشروعًا.

plugins-paseo-native-no-projects = لا توجد مشاريع على هذا المضيف.

plugins-paseo-native-no-workspaces = لا توجد مساحات عمل نشطة في هذا المشروع.

plugins-paseo-native-more = تحميل المزيد من مساحات العمل

plugins-paseo-market-absolute-path = أدخل المسار المطلق لمجلد على المضيف.

plugins-paseo-market-activated = الإضافات مفعّلة على هذا المضيف.

plugins-paseo-market-confirm-host = الثقة بالإضافات وتفعيلها

plugins-paseo-market-confirm-install = الثقة والتثبيت

plugins-paseo-market-conflict = تغيّرت الإعدادات على المضيف. أعد تحميلها قبل الحفظ مجددًا.

plugins-paseo-market-directory = التثبيت من مجلد

plugins-paseo-market-display = إعدادات العرض

plugins-paseo-market-display-title = العنوان

plugins-paseo-market-electron = افتح شاشات هذه الإضافة وإعداداتها في Electron.

plugins-paseo-market-empty = لا توجد إضافات في معرض هذا المضيف.

plugins-paseo-market-failed = فشل طلب الإضافة.

plugins-paseo-market-gallery = معرض الإضافات

plugins-paseo-market-group = التجميع حسب

plugins-paseo-market-group-none = بلا تجميع

plugins-paseo-market-hide-metadata = إخفاء البيانات الوصفية

plugins-paseo-market-host-off = الإضافات معطّلة على هذا المضيف.

plugins-paseo-market-host-trust = يتيح تفعيل الإضافات لكل إضافة مفعّلة تشغيل تعليمات برمجية موثوقة على هذا المضيف.

plugins-paseo-market-inspect = فحص المجلد

plugins-paseo-market-installed = أكّد المضيف التثبيت.

plugins-paseo-market-invalid-display = أدخل عنوانًا من حرف واحد إلى 40 حرفًا وتحقّق من إعدادات العرض.

plugins-paseo-market-open = فتح

plugins-paseo-market-path = المسار المطلق لمجلد على المضيف

plugins-paseo-market-pending = في انتظار ردّ المضيف…

plugins-paseo-market-permission = رفض المضيف الإذن. استخدم اتصالًا مصرحًا به للمسؤول.

plugins-paseo-market-reload-failed = لم تبدأ الإضافة في العمل. تحقّق من سجلاتها.

plugins-paseo-market-reloaded = أعاد المضيف تحميل الإضافة.

plugins-paseo-market-reviewed = تاريخ المراجعة في السجل

plugins-paseo-market-save = حفظ الإعدادات

plugins-paseo-market-saved = حُفظت الإعدادات.

plugins-paseo-market-show-metadata = إظهار البيانات الوصفية

plugins-paseo-market-unavailable = هذا المضيف لا يعلن عن دعم هذه الميزة للإضافات.

plugins-paseo-market-uncertain = لم يؤكّد المضيف التغيير. أعد الاتصال عند الحاجة وحدّث قائمة الإضافات المثبتة قبل المحاولة مجددًا.
