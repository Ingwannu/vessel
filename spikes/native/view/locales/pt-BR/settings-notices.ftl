## Safe preference-change refusal notices, shared by Settings pages.

# Whole refusal for the shortcut-action bound. $limit is `MAX_ACTIONS`, a number.
settings-notices-actions = { $limit ->
    [one] A alteração não foi salva. É possível guardar atalhos para até { NUMBER($limit) } ação.
   *[other] A alteração não foi salva. É possível guardar atalhos para até { NUMBER($limit) } ações.
    }

# Whole refusal for the per-machine defaults bound. $limit is `MAX_MACHINES`, a number.
settings-notices-machines = { $limit ->
    [one] A alteração não foi salva. É possível guardar padrões para até { NUMBER($limit) } máquina.
   *[other] A alteração não foi salva. É possível guardar padrões para até { NUMBER($limit) } máquinas.
    }

# Whole safe fallback if the bounded explanation could not be prepared.
settings-notices-change-not-kept = A alteração não foi salva.
