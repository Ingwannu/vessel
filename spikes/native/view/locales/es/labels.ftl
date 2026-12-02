## Host-local workspace labels. Session metadata is a separate domain.
# Label manager title text; shown inside the adaptive dialog.
labels-title = Etiquetas
# Label manager manage text; shown inside the adaptive dialog.
labels-manage = Administrar etiquetas
# Header for a retained name/color draft, including pending save/inspection.
labels-edit = Editar etiqueta
# The pencil's accessible name on a label row (Paseo's workspaceLabels.manage.editLabel); $name is the label.
labels-edit-named = Editar { $name }
# Destructive confirmation target; $name is the original host label, never the unsaved replacement.
labels-delete-title = ¿Eliminar «{ $name }»?
# Label manager search text; shown inside the adaptive dialog.
labels-search = Buscar etiquetas
# Label manager name text; shown inside the adaptive dialog.
labels-name = Nombre de la etiqueta
# Label manager edit view: the name field's label (Paseo's "Name").
labels-field-name = Nombre
# Label manager edit view: the colour swatch row's label (Paseo's "Color").
labels-field-color = Color
# Label manager create text; shown inside the adaptive dialog.
labels-create = Crear etiqueta
# Label manager save text; shown inside the adaptive dialog.
labels-save = Guardar
# Label manager delete text; shown inside the adaptive dialog.
labels-delete = Eliminar
# Label manager cancel text; shown inside the adaptive dialog.
labels-cancel = Cancelar
# Label manager back text; shown inside the adaptive dialog.
labels-back = Atrás
# Label manager host text; shown inside the adaptive dialog.
labels-host = Equipo anfitrión
# Label manager empty line, for no labels and for no match alike (Paseo's `manage.empty`).
labels-empty = No hay etiquetas en este equipo anfitrión.
# Label manager no matches text; shown inside the adaptive dialog.
labels-no-matches = No hay etiquetas que coincidan
# Label manager no hosts text; shown inside the adaptive dialog.
labels-no-hosts = Añade un equipo anfitrión para administrar sus etiquetas.
# A book alias has not yet answered with a verified node identity.
labels-connect = Conéctate a un equipo anfitrión para cargar sus etiquetas.
# Label manager loading text; shown inside the adaptive dialog.
labels-loading = Cargando etiquetas…
# Label manager offline text; shown inside the adaptive dialog.
labels-offline = Este equipo anfitrión está desconectado.
# Label manager unsupported text; shown inside the adaptive dialog.
labels-unsupported = Actualiza este equipo anfitrión para administrar etiquetas.
# Label manager load failed text; shown inside the adaptive dialog.
labels-load-failed = No se pudieron cargar las etiquetas. Inténtalo de nuevo.
# Label manager pending text; shown inside the adaptive dialog.
labels-pending = Actualizando etiquetas…
# Label manager confirm text; shown inside the adaptive dialog.
labels-confirm = ¿Eliminar esta etiqueta y quitarla de los espacios de trabajo afectados?
# Advisory deletion inspection count; $count is the numeric workspace count.
labels-affected = { NUMBER($count) ->
    [one] Esta etiqueta se usa en un espacio de trabajo.
   *[other] Esta etiqueta se usa en { NUMBER($count) } espacios de trabajo.
    }
# Label manager taken text; shown inside the adaptive dialog.
labels-taken = Ya hay una etiqueta con este nombre.
# Label manager missing text; shown inside the adaptive dialog.
labels-missing = Esta etiqueta ya no existe.
# Label manager failed text; shown inside the adaptive dialog.
labels-failed = No se pudieron actualizar las etiquetas. Inténtalo de nuevo.
# Label manager invalid text; shown inside the adaptive dialog.
labels-invalid = Escribe un nombre para la etiqueta.
# Name of the violet swatch in the label editor; keep short.
labels-color-violet = Violeta
# Name of the sky swatch in the label editor; keep short.
labels-color-sky = Celeste
# Name of the emerald swatch in the label editor; keep short.
labels-color-emerald = Esmeralda
# Name of the orange swatch in the label editor; keep short.
labels-color-orange = Naranja
# Name of the pink swatch in the label editor; keep short.
labels-color-pink = Rosa
# Name of the indigo swatch in the label editor; keep short.
labels-color-indigo = Índigo
# Name of the teal swatch in the label editor; keep short.
labels-color-teal = Verde azulado
# Name of the red swatch in the label editor; keep short.
labels-color-red = Rojo
# Name of the amber swatch in the label editor; keep short.
labels-color-amber = Ámbar
# Name of the blue swatch in the label editor; keep short.
labels-color-blue = Azul

# Exact selected connection retired; never replay the old request on another admission.
labels-changed = Cambió la conexión seleccionada. Inténtalo de nuevo.

# Canonical workspace caller marks the registry target inactive or read-only; connecting cannot unlock it.
labels-read-only = No se pueden cambiar las etiquetas en este espacio de trabajo.

# Create label page (TRACKER 792): the row that creates it (Paseo's workspaceLabels.createConfirm).
labels-create-confirm = Crear
# Create label page: that row while the host answers (Paseo's workspaceLabels.creating).
labels-creating = Creando…
