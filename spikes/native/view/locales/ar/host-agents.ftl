## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = تمكين أدوات Vessel
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = سيتمكن الوكلاء من إدارة أشجار العمل والوكلاء والجداول الزمنية
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = إتاحة أدوات Vessel للوكلاء
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = تعذر تحديث إعدادات أدوات Vessel.
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = موجه النظام
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = إضافة توجيه نظام إلى وكلاء Codex
# Button that opens the system prompt editor.
host-agents-prompt-edit = تحرير
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = إلحاق موجه النظام
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = جارٍ قراءة توجيه النظام…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = اجعل الردود موجزة دائمًا.
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = إعادة ضبط
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = حفظ
# Status label while the selected machine processes the save.
host-agents-prompt-saving = جارٍ الحفظ...
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = استخدم نصًا لا يتجاوز 16 كيبيبايت. تجنب محارف التحكم باستثناء علامات الجدولة وفواصل الأسطر.
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = تعذرت قراءة توجيه النظام.
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = تعذر حفظ توجيه النظام.
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = يحتاج هذا الجهاز إلى صلاحيات المسؤول لقراءة هذا الإعداد أو تغييره.

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = اتصل بهذا الجهاز لإدارة الوكلاء

# Title of the idle agent cleanup switch.
host-agents-idle-title = تحرير الوكلاء الخاملين

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = يوقف عملية الوكيل مع الاحتفاظ بمحادثته. أرسل رسالة لاستئنافها.

    يمنع العمل النشط والإشعارات المعلّقة وفحوصات أمان المزوّد عملية التنظيف.

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = تحرير الذاكرة بعد ساعة من الخمول.

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { NUMBER($minutes) ->
    [zero] يحرّر الذاكرة فور بدء الخمول.
    [one] يحرّر الذاكرة بعد دقيقة من الخمول.
    [two] يحرّر الذاكرة بعد دقيقتين من الخمول.
    [few] يحرّر الذاكرة بعد { $minutes } دقائق من الخمول.
    [many] يحرّر الذاكرة بعد { $minutes } دقيقةً من الخمول.
   *[other] يحرّر الذاكرة بعد { $minutes } دقيقة من الخمول.
    }

# Node is too old to change this preference.
host-agents-idle-too-old = إصدار العقدة على هذا الجهاز قديم ولا يتيح تغيير هذا الإعداد من التطبيق. حدّث العقدة لتتمكن من تغييره هنا.

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = هذا الجهاز غير مخوّل بتغيير إعدادات الجهاز المتصل.

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = لم يقبل الجهاز التغيير. حاول مرة أخرى.
