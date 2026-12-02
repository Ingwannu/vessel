## Host-local workspace labels. Session metadata is a separate domain.
# Label manager title text; shown inside the adaptive dialog.
labels-title = Метки
# Label manager manage text; shown inside the adaptive dialog.
labels-manage = Управление метками
# Header for a retained name/color draft, including pending save/inspection.
labels-edit = Изменить метку
# The pencil's accessible name on a label row (Paseo's workspaceLabels.manage.editLabel); $name is the label.
labels-edit-named = Изменить { $name }
# Destructive confirmation target; $name is the original host label, never the unsaved replacement.
labels-delete-title = Удалить «{ $name }»?
# Label manager search text; shown inside the adaptive dialog.
labels-search = Поиск меток
# Label manager name text; shown inside the adaptive dialog.
labels-name = Название метки
# Label manager edit view: the name field's label (Paseo's "Name").
labels-field-name = Название
# Label manager edit view: the colour swatch row's label (Paseo's "Color").
labels-field-color = Цвет
# Label manager create text; shown inside the adaptive dialog.
labels-create = Создать метку
# Label manager save text; shown inside the adaptive dialog.
labels-save = Сохранить
# Label manager delete text; shown inside the adaptive dialog.
labels-delete = Удалить
# Label manager cancel text; shown inside the adaptive dialog.
labels-cancel = Отмена
# Label manager back text; shown inside the adaptive dialog.
labels-back = Назад
# Label manager host text; shown inside the adaptive dialog.
labels-host = Хост
# Label manager empty line, for no labels and for no match alike (Paseo's `manage.empty`).
labels-empty = На этом хосте нет меток.
# Label manager no matches text; shown inside the adaptive dialog.
labels-no-matches = Нет подходящих меток
# Label manager no hosts text; shown inside the adaptive dialog.
labels-no-hosts = Добавьте хост для управления метками.
# A book alias has not yet answered with a verified node identity.
labels-connect = Подключитесь к хосту, чтобы загрузить его метки.
# Label manager loading text; shown inside the adaptive dialog.
labels-loading = Загрузка меток…
# Label manager offline text; shown inside the adaptive dialog.
labels-offline = Этот хост не в сети.
# Label manager unsupported text; shown inside the adaptive dialog.
labels-unsupported = Обновите этот хост для управления метками.
# Label manager load failed text; shown inside the adaptive dialog.
labels-load-failed = Не удалось загрузить метки. Попробуйте снова.
# Label manager pending text; shown inside the adaptive dialog.
labels-pending = Обновление меток…
# Label manager confirm text; shown inside the adaptive dialog.
labels-confirm = Удалить метку и убрать её из затронутых рабочих пространств?
# Advisory deletion inspection count; $count is the numeric workspace count.
labels-affected = { NUMBER($count) ->
    [one] Метка используется в { NUMBER($count) } рабочем пространстве.
    [few] Метка используется в { NUMBER($count) } рабочих пространствах.
    [many] Метка используется в { NUMBER($count) } рабочих пространствах.
   *[other] Метка используется в { NUMBER($count) } рабочих пространствах.
    }
# Label manager taken text; shown inside the adaptive dialog.
labels-taken = Метка с таким названием уже есть.
# Label manager missing text; shown inside the adaptive dialog.
labels-missing = Этой метки больше нет.
# Label manager failed text; shown inside the adaptive dialog.
labels-failed = Не удалось обновить метки. Попробуйте снова.
# Label manager invalid text; shown inside the adaptive dialog.
labels-invalid = Введите название метки.
# Name of the violet swatch in the label editor; keep short.
labels-color-violet = Фиолетовый
# Name of the sky swatch in the label editor; keep short.
labels-color-sky = Небесно-голубой
# Name of the emerald swatch in the label editor; keep short.
labels-color-emerald = Изумрудный
# Name of the orange swatch in the label editor; keep short.
labels-color-orange = Оранжевый
# Name of the pink swatch in the label editor; keep short.
labels-color-pink = Розовый
# Name of the indigo swatch in the label editor; keep short.
labels-color-indigo = Индиго
# Name of the teal swatch in the label editor; keep short.
labels-color-teal = Бирюзовый
# Name of the red swatch in the label editor; keep short.
labels-color-red = Красный
# Name of the amber swatch in the label editor; keep short.
labels-color-amber = Янтарный
# Name of the blue swatch in the label editor; keep short.
labels-color-blue = Синий

# Exact selected connection retired; never replay the old request on another admission.
labels-changed = Выбранное подключение изменилось. Попробуйте снова.

# Canonical workspace caller marks the registry target inactive or read-only; connecting cannot unlock it.
labels-read-only = В этом рабочем пространстве нельзя менять метки.

# Create label page (TRACKER 792): the row that creates it (Paseo's workspaceLabels.createConfirm).
labels-create-confirm = Создать
# Create label page: that row while the host answers (Paseo's workspaceLabels.creating).
labels-creating = Создание…
