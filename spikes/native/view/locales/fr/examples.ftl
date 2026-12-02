## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = Bienvenue, { $name }.
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = { NUMBER($count) ->
    [one] { $count } session active
   *[other] { $count } sessions actives
    }
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] Connexion à votre machine.
   *[ready] Votre machine est prête.
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = Retirer { $name }.
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { NUMBER($count) ->
        [one] Il y a { $count } minute
       *[other] Il y a { $count } minutes
        }
   *[hour] { NUMBER($count) ->
        [one] Il y a { $count } heure
       *[other] Il y a { $count } heures
        }
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = { NUMBER($count) } sessions au total.
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = Associé le { DATETIME($date) }.
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = Associé à { DATETIME($date) }.
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = Associé le { DATETIME($date) }.
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { NUMBER($count) ->
    [one] dans { $count } minute
   *[other] dans { $count } minutes
    }
