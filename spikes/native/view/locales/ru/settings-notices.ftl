## Safe preference-change refusal notices, shared by Settings pages.

# Whole refusal for the shortcut-action bound. $limit is `MAX_ACTIONS`, a number.
settings-notices-actions = { $limit ->
    [one] Изменение не сохранено. Можно сохранить сочетания не более чем для { NUMBER($limit) } действия.
    [few] Изменение не сохранено. Можно сохранить сочетания не более чем для { NUMBER($limit) } действий.
    [many] Изменение не сохранено. Можно сохранить сочетания не более чем для { NUMBER($limit) } действий.
   *[other] Изменение не сохранено. Можно сохранить сочетания не более чем для { NUMBER($limit) } действия.
    }

# Whole refusal for the per-machine defaults bound. $limit is `MAX_MACHINES`, a number.
settings-notices-machines = { $limit ->
    [one] Изменение не сохранено. Можно сохранить настройки по умолчанию не более чем для { NUMBER($limit) } машины.
    [few] Изменение не сохранено. Можно сохранить настройки по умолчанию не более чем для { NUMBER($limit) } машин.
    [many] Изменение не сохранено. Можно сохранить настройки по умолчанию не более чем для { NUMBER($limit) } машин.
   *[other] Изменение не сохранено. Можно сохранить настройки по умолчанию не более чем для { NUMBER($limit) } машины.
    }

# Whole safe fallback if the bounded explanation could not be prepared.
settings-notices-change-not-kept = Изменение не сохранено.
