## Formatting contract. These are data, not caller-selected language branches.
# Number grouping separator. A quoted empty string disables visible separators.
formats-group-separator = { "\u00A0" }
# Decimal separator; must differ from the grouping separator.
formats-decimal-separator = ,
# Exactly ten digit characters, in the order zero through nine.
formats-digits = 0123456789
# Digits in the rightmost group, from 1 to 9.
formats-group-primary = 3
# Digits in each earlier group; use 2 for a 3,2 grouping system.
formats-group-secondary = 3
# Clock convention for this language: h12 or h24.
formats-hour-cycle = h24
# Month name. $month is a number from 1 to 12.
formats-month = { $month ->
    [1] января
    [2] февраля
    [3] марта
    [4] апреля
    [5] мая
    [6] июня
    [7] июля
    [8] августа
    [9] сентября
    [10] октября
    [11] ноября
   *[12] декабря
    }
# Weekday name. $weekday is Monday=1 through Sunday=7.
formats-weekday = { $weekday ->
    [1] пн
    [2] вт
    [3] ср
    [4] чт
    [5] пт
    [6] сб
   *[7] вс
    }
# Whole Gregorian date. Numeric $year/$day; names use $month/$weekday.
formats-date = { formats-weekday }, { NUMBER($day, useGrouping: "false") } { formats-month } { NUMBER($year, useGrouping: "false") } г.
# Whole local time. $hour-cycle chooses a convention; $hour is 0–23,
# $hour-twelve is 1–12, $minute is 0–59, $period is am/pm; $zone is a label.
formats-time = { $hour-cycle ->
    [h12] { NUMBER($hour-twelve, useGrouping: "false") }:{ NUMBER($minute, minimumIntegerDigits: 2, useGrouping: "false") } { $period ->
        [am] до полудня
       *[pm] после полудня
        } { $zone }
   *[h24] { NUMBER($hour, minimumIntegerDigits: 2, useGrouping: "false") }:{ NUMBER($minute, minimumIntegerDigits: 2, useGrouping: "false") } { $zone }
    }
# Whole local date and time, with the same typed parts as the two patterns.
formats-date-time = { formats-date } в { formats-time }
