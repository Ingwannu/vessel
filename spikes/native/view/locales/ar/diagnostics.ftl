## Settings Diagnostics controls, after Paseo's settings.diagnostics.app.
## The hint names Vessel's machines and agents where Paseo names its daemon
## and providers. Short labels are buttons. The report is fixed technical data.

# The Settings navigation entry and page title. Keep short.
diagnostics-title = التشخيص

# The report row and its dialog title. Keep short.
diagnostics-report-title = تشخيص التطبيق

# The Run row hint. The copied technical report retains its fixed schema.
diagnostics-description = جمع تفاصيل الاتصالات والمضيفين والوكلاء والسجلات

# Collect the report and open its dialog. Keep short.
diagnostics-run = يجري

# Copy the collected report. Keep short.
diagnostics-copy = ينسخ

# Collect the report again. Keep short.
diagnostics-refresh = تحديث

# The copied-toast label for the report, lower case after "Copied" (Paseo's settings.diagnostics.app.copyLabel).
diagnostics-copied-label = التشخيص

## The app diagnostic's progress (Paseo's settings.diagnostics.app.running and
## its progress rows, "Client" said "App" here). A label is a machine's name.

# Shown while the first diagnostic is collected, beside a spinner.
diagnostics-running = تشغيل التشخيص...

# The progress row for the app's own facts. Keep short.
diagnostics-step-app = التطبيق

# A progress row while a machine is asked. $label is the step's name.
diagnostics-step-running = { $label }: قيد التشغيل

# A progress row once a machine answered, or had nothing to ask.
diagnostics-step-done = { $label }: اكتمل

# A progress row when asking a machine failed.
diagnostics-step-failed = { $label }: تعذر التنفيذ

# The Copy action's accessible name in a diagnostic's title row (Paseo's copyAccessibility).
diagnostics-copy-label = نسخ التشخيص

# The Refresh action's accessible name in a diagnostic's title row (Paseo's refreshAccessibility).
diagnostics-refresh-label = تحديث التشخيص

# The Refresh action's accessible name while it collects (Paseo's refreshingAccessibility).
diagnostics-refreshing-label = تحديث التشخيص

## An agent's Diagnostic (Paseo's settings.providers.diagnostic).

# The button beside an agent's details, and its dialog's title. Keep short.
diagnostics-agent = التشخيص

# The dialog's body when nothing was collected.
diagnostics-agent-none = لا يوجد تشخيص متاح

# Why a diagnostic, or a node's log, could not be read: no connection.
diagnostics-problem-offline = المضيف غير متصل.

# Why it could not be read: the node refused. $code is the wire code, such as "forbidden".
diagnostics-problem-refused = رفضت العقدة العملية ({ $code }).

# Why it could not be read: no answer within the call's bound.
diagnostics-problem-timed-out = لم يردّ المضيف في الوقت المحدد.

## A machine's log (Paseo's desktop.daemon.logs, "daemon" said "node").

# The Overview section holding the log row (Paseo's desktop.daemon.title, "Daemon" said "Node"). Keep short.
diagnostics-log-section = العقدة


# The Overview row's title. Keep short.
diagnostics-log-title = ملف السجل

# The row's hint and the dialog's path line when the path cannot be read.
diagnostics-log-unavailable = مسار السجل غير متاح

# Copy the log's path. Keep short.
diagnostics-log-copy-path = نسخ المسار

# Open the log's dialog. Keep short.
diagnostics-log-open = فتح السجلات

# The log dialog's title.
diagnostics-log-dialog = سجلات العقدة

# The dialog's contents when the file has no lines.
diagnostics-log-empty = (ملف السجل فارغ)

# The toast after the path was copied.
diagnostics-log-copied = تم نسخ مسار السجل.

# Shown while the dialog reads the log, beside a spinner.
diagnostics-log-loading = جارٍ تحميل سجلات العقدة…

# The row's hint when the node writes to the terminal it was started in.
diagnostics-log-terminal = تكتب هذه العقدة سجلها في الطرفية التي بدأ تشغيلها منها.

# The row's hint when the node's log goes anywhere but a file it keeps.
diagnostics-log-elsewhere = لا تحتفظ العقدة بسجلها في ملف مستقل. قد تجده مثلًا في سجل مدير الخدمات.
