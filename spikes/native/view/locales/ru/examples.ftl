## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = Здравствуйте, { $name }!
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = { NUMBER($count) ->
    [one] { $count } активная сессия
    [few] { $count } активные сессии
    [many] { $count } активных сессий
   *[other] { $count } активной сессии
    }
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] Подключение к вашей машине.
   *[ready] Ваша машина готова.
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = Удалить { $name }.
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { NUMBER($count) ->
        [one] { $count } минуту назад
        [few] { $count } минуты назад
        [many] { $count } минут назад
       *[other] { $count } минуты назад
        }
   *[hour] { NUMBER($count) ->
        [one] { $count } час назад
        [few] { $count } часа назад
        [many] { $count } часов назад
       *[other] { $count } часа назад
        }
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = Всего сессий: { NUMBER($count) }.
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = Дата подключения: { DATETIME($date) }.
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = Время подключения: { DATETIME($date) }.
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = Подключение: { DATETIME($date) }.
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { NUMBER($count) ->
    [one] через { $count } минуту
    [few] через { $count } минуты
    [many] через { $count } минут
   *[other] через { $count } минуты
    }
