## Safe preference-change refusal notices, shared by Settings pages.

# Whole refusal for the shortcut-action bound. $limit is `MAX_ACTIONS`, a number.
settings-notices-actions = { $limit ->
    [one] El cambio no se guardó. Solo se pueden guardar atajos para { NUMBER($limit) } acción.
   *[other] El cambio no se guardó. Solo se pueden guardar atajos para { NUMBER($limit) } acciones.
    }

# Whole refusal for the per-machine defaults bound. $limit is `MAX_MACHINES`, a number.
settings-notices-machines = { $limit ->
    [one] El cambio no se guardó. Solo se pueden guardar valores predeterminados para { NUMBER($limit) } equipo.
   *[other] El cambio no se guardó. Solo se pueden guardar valores predeterminados para { NUMBER($limit) } equipos.
    }

# Whole safe fallback if the bounded explanation could not be prepared.
settings-notices-change-not-kept = El cambio no se guardó.
