## Formatting contract. These are data, not caller-selected language branches.
# Number grouping separator. A quoted empty string disables visible separators.
formats-group-separator = ,
# Decimal separator; must differ from the grouping separator.
formats-decimal-separator = .
# Exactly ten digit characters, in the order zero through nine.
formats-digits = 0123456789
# Digits in the rightmost group, from 1 to 9.
formats-group-primary = 3
# Digits in each earlier group; use 2 for a 3,2 grouping system.
formats-group-secondary = 3
# Clock convention for this language: h12 or h24.
formats-hour-cycle = h24
# Month name. $month is a number from 1 to 12.
formats-month = { NUMBER($month, useGrouping: "false") }月
# Weekday name. $weekday is Monday=1 through Sunday=7.
formats-weekday = { $weekday ->
    [1] 周一
    [2] 周二
    [3] 周三
    [4] 周四
    [5] 周五
    [6] 周六
   *[7] 周日
    }
# Whole Gregorian date. Numeric $year/$day; names use $month/$weekday.
formats-date = { NUMBER($year, useGrouping: "false") }年{ formats-month }{ NUMBER($day, useGrouping: "false") }日（{ formats-weekday }）
# Whole local time. $hour-cycle chooses a convention; $hour is 0–23,
# $hour-twelve is 1–12, $minute is 0–59, $period is am/pm; $zone is a label.
formats-time = { $hour-cycle ->
    [h12] { $period ->
        [am] 上午
       *[pm] 下午
        }{ NUMBER($hour-twelve, useGrouping: "false") }:{ NUMBER($minute, minimumIntegerDigits: 2, useGrouping: "false") } { $zone }
   *[h24] { NUMBER($hour, minimumIntegerDigits: 2, useGrouping: "false") }:{ NUMBER($minute, minimumIntegerDigits: 2, useGrouping: "false") } { $zone }
    }
# Whole local date and time, with the same typed parts as the two patterns.
formats-date-time = { formats-date } { formats-time }
