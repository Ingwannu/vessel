## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = جلسة الاستيراد
# The sheet's first page when no machine is in context: choose one.
history-choose-host = الاستيراد من مضيف
# Placeholder of the first page's search over machines.
history-search-hosts = بحث عن المضيفين...
# The first page when no machine matches its search.
history-no-hosts = لا يوجد مضيفون مطابقون
# Shown when no machine is connected.
history-connect-host = اتصل بمضيف لاستيراد الجلسات
# Placeholder of the sheet's search over the listed sessions.
history-search = البحث في الجلسات...
# The line under the title when the list covers the whole machine.
history-scope-host = الجلسات على { $host }
# The line under the title when the list covers the current folder only.
history-scope-workspace = مساحة العمل هذه
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = عرض الكل
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = الكل
# Title of the provider filter's list on a phone.
history-filter-title = التصفية حسب الموفر
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = تصفية: { $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = تحديث الجلسات
# Shown while the first sessions are read.
history-loading = جارٍ تحميل الجلسات الأخيرة...
# The machine has no agent that can list its sessions.
history-no-providers = لم يتم تمكين أي موفري خدمات قابلين للاستيراد.
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = تعذر تحميل جلسات { $provider }
# The button that reads one failed agent again. Keep short.
history-retry = إعادة المحاولة
# The pressed session could not be imported.
history-failed-import = تعذر استيراد الجلسة المحددة.
# The button after the list that shows more sessions. Keep short.
history-more = تحميل المزيد
# A listed session without a title.
history-untitled = جلسة بلا عنوان
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = لا توجد معاينة سريعة
# The pressed row while its session is imported. Keep short.
history-importing = جارٍ الاستيراد...
# Empty list: nothing on the machine to import.
history-empty-recent = لا توجد جلسات حديثة لاستيرادها.
# Empty list: the search matches nothing.
history-empty-matches = لا توجد جلسات تطابق بحثك.
# Empty list: every listed session is already in the app.
history-empty-imported = تم بالفعل استيراد كافة الجلسات الأخيرة.
# Empty list: the filtered agent has no sessions.
history-empty-provider = لم يُعثر على جلسات { $provider }.

# Import failure: the machine is not connected.
history-offline = اتصل بهذا المضيف لقراءة سجله.
# Import failure: the request could not be sent.
history-unsent = لم يُرسل الطلب. حاول مرة أخرى.
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = قم بتحديث المضيف لاستيراد الجلسات.
# Import failure: no answer in time.
history-timeout = انتهت مهلة قراءة السجل. حدّثه لإعادة المحاولة.
# Import failure: the import may have happened.
history-uncertain = ربما اكتمل الاستيراد. حدّث السجل قبل إعادة المحاولة.
# Import failure: the machine refused.
history-refused = رفض المضيف الطلب. حدّث السجل وحاول مجددًا.
# Import failure: not allowed on this connection.
history-forbidden = لا يملك هذا الاتصال إذنًا باستيراد المحادثات.
# Import failure: already open elsewhere.
history-conflict = هذه المحادثة مفتوحة بالفعل في مكان آخر. حدّث السجل للعثور عليها.
# Import failure: the machine answered nonsense.
history-invalid-reply = أعاد المضيف ردًا غير صالح. حدّث السجل قبل إعادة المحاولة.
# Import failure: the app ran out of request numbers.
history-exhausted = نفدت معرّفات الطلبات. أعد فتح التطبيق.
# Import guard when a saved machine name points to a different node.
history-identity-changed = تغيّرت هوية المضيف. حدّث السجل قبل الاستيراد.
# A finite retained-history or batch admission limit.
history-capacity = اختر مجلدًا أضيق نطاقًا أو استورد عددًا أقل من المحادثات في المرة الواحدة.
