## Safe preference-change refusal notices, shared by Settings pages.

# Whole refusal for the shortcut-action bound. $limit is `MAX_ACTIONS`, a number.
settings-notices-actions = { $limit ->
    [one] La modification n’a pas été enregistrée. Les raccourcis peuvent être conservés pour { NUMBER($limit) } action au maximum.
   *[other] La modification n’a pas été enregistrée. Les raccourcis peuvent être conservés pour { NUMBER($limit) } actions au maximum.
    }

# Whole refusal for the per-machine defaults bound. $limit is `MAX_MACHINES`, a number.
settings-notices-machines = { $limit ->
    [one] La modification n’a pas été enregistrée. Les valeurs par défaut peuvent être conservées pour { NUMBER($limit) } machine au maximum.
   *[other] La modification n’a pas été enregistrée. Les valeurs par défaut peuvent être conservées pour { NUMBER($limit) } machines au maximum.
    }

# Whole safe fallback if the bounded explanation could not be prepared.
settings-notices-change-not-kept = La modification n’a pas été enregistrée.
