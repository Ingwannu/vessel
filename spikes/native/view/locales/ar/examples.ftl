## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = مرحبًا، { $name }.
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = { NUMBER($count) ->
    [zero] لا توجد جلسات نشطة
    [one] جلسة نشطة واحدة
    [two] جلستان نشطتان
    [few] { $count } جلسات نشطة
    [many] { $count } جلسة نشطة
   *[other] { $count } جلسة نشطة
    }
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] جارٍ الاتصال بجهازك.
   *[ready] جهازك جاهز.
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = إزالة { $name }.
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { NUMBER($count) ->
        [one] منذ دقيقة واحدة
        [two] منذ دقيقتين
        [few] منذ { $count } دقائق
       *[other] منذ { $count } دقيقة
        }
   *[hour] { NUMBER($count) ->
        [one] منذ ساعة واحدة
        [two] منذ ساعتين
        [few] منذ { $count } ساعات
       *[other] منذ { $count } ساعة
        }
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = إجمالي الجلسات: { NUMBER($count) }.
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = تاريخ الاقتران: { DATETIME($date) }.
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = وقت الاقتران: { DATETIME($date) }.
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = تاريخ الاقتران ووقته: { DATETIME($date) }.
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { NUMBER($count) ->
    [one] بعد دقيقة واحدة
    [two] بعد دقيقتين
    [few] بعد { $count } دقائق
   *[other] بعد { $count } دقيقة
    }
