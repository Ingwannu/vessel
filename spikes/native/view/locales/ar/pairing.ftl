## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = الصق رابط الاقتران
# Paste-link dialog help, above the link input.
pairing-helper = الصق رابط الاقتران الذي عرضه المضيف.
# Link input label. Keep short.
pairing-label = رابط الاقتران
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = تعامل مع رابط الاقتران مثل كلمة المرور. يمكن لأي شخص يملكه الوصول إلى هذا المضيف.
# Cancel either pairing dialog. Keep short.
pairing-cancel = إلغاء
# Primary action after entering the link. Keep short.
pairing-pair = زوج
# Primary action while the request is running. Keep short.
pairing-busy = الاقتران...
# Confirmation dialog title. Keep short.
pairing-confirm-title = الاتصال بهذا المضيف؟
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = سيستطيع هذا المضيف تشغيل الشيفرة في التطبيق والوصول إلى المضيفين الآخرين المتصلين. لا تتصل إلا إذا كنت تعرفه.
# Confirmation's machine identity row label. Keep short.
pairing-machine = المضيف
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = بصمة المفتاح
# Confirmation's relay row label. Keep short.
pairing-relay = خادم الترحيل
# Primary action after confirming the machine. Keep short.
pairing-connect = اتصال

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = اسم هذا المضيف

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = استخدم اسمًا قصيرًا يسهل تمييزه، مثل home-pc.

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = القيمة التي أدخلتها هي المفتاح. أدخل اسمًا قصيرًا بدلًا منه، مثل home-pc.

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = القيمة التي أدخلتها هي رابط الاقتران. أدخل اسمًا قصيرًا أو اترك الحقل فارغًا لاستخدام اسم المضيف.

# Name field error when nothing was typed.
pairing-name-empty = أدخل اسمًا قصيرًا، مثل home-pc.

# Name field error for the node book naming rules.
pairing-name-invalid = استخدم الحروف والأرقام والرموز «.» و«_» و«-»، وابدأ بحرف أو رقم.

# Name field error when another machine already has that name.
pairing-name-taken = هناك مضيف آخر يستخدم هذا الاسم.

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = الصق رابط الاقتران أولًا.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = هذا الرابط ليس للاقتران. انسخ رابط الاقتران من المضيف والصقه هنا.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = رابط الاقتران تالف. انسخ الرابط الكامل من المضيف مجددًا.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = تعذرت قراءة رابط الاقتران. أنشئ رابطًا جديدًا على المضيف وحاول مرة أخرى.


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = لم يعد هذا الاسم متاحًا. اختر اسمًا آخر وحاول مجددًا.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = تعذر حفظ المضيف. تحقق من إمكانية كتابة التطبيق في مجلد الإعدادات، ثم أنشئ رابط اقتران جديدًا وحاول مجددًا.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = تعذر الاتصال بالمضيف. تحقق من أنه قيد التشغيل، ثم أنشئ رابط اقتران جديدًا وحاول مجددًا.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = الاقتران غير متاح في هذا المتصفح. اقترن بالمضيف من تطبيق سطح المكتب.

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = تعذر الإرسال. حاول مرة أخرى.

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] تم الاقتران بـ { $name } عبر اتصال مباشر
   *[relay] تم الاقتران بـ { $name } عبر خادم ترحيل
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = اتركه فارغًا لاستخدام اسم المضيف
