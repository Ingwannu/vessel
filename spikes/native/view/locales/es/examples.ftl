## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = Hola, { $name }.
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = { NUMBER($count) ->
    [one] { $count } sesión activa
   *[other] { $count } sesiones activas
    }
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] Conectando con tu equipo.
   *[ready] Tu equipo está listo.
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = Quitar { $name }.
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { NUMBER($count) ->
        [one] Hace { $count } minuto
       *[other] Hace { $count } minutos
        }
   *[hour] { NUMBER($count) ->
        [one] Hace { $count } hora
       *[other] Hace { $count } horas
        }
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = { NUMBER($count) } sesiones en total.
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = Emparejado el { DATETIME($date) }.
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = Emparejado a las { DATETIME($date) }.
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = Emparejado el { DATETIME($date) }.
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { NUMBER($count) ->
    [one] en { $count } minuto
   *[other] en { $count } minutos
    }
