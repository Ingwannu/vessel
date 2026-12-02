## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = Olá, { $name }.
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = { NUMBER($count) ->
    [one] { $count } sessão ativa
   *[other] { $count } sessões ativas
    }
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] Conectando à sua máquina.
   *[ready] Sua máquina está pronta.
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = Remover { $name }.
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { NUMBER($count) ->
        [one] Há { $count } minuto
       *[other] Há { $count } minutos
        }
   *[hour] { NUMBER($count) ->
        [one] Há { $count } hora
       *[other] Há { $count } horas
        }
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = { NUMBER($count) } sessões no total.
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = Emparelhado em { DATETIME($date) }.
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = Emparelhado às { DATETIME($date) }.
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = Emparelhado em { DATETIME($date) }.
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { NUMBER($count) ->
    [one] em { $count } minuto
   *[other] em { $count } minutos
    }
