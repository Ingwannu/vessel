## Host-local workspace labels. Session metadata is a separate domain.
# Label manager title text; shown inside the adaptive dialog.
labels-title = Etiquetas
# Label manager manage text; shown inside the adaptive dialog.
labels-manage = Gerenciar etiquetas
# Header for a retained name/color draft, including pending save/inspection.
labels-edit = Editar etiqueta
# The pencil's accessible name on a label row (Paseo's workspaceLabels.manage.editLabel); $name is the label.
labels-edit-named = Editar { $name }
# Destructive confirmation target; $name is the original host label, never the unsaved replacement.
labels-delete-title = Excluir “{ $name }”?
# Label manager search text; shown inside the adaptive dialog.
labels-search = Buscar etiquetas
# Label manager name text; shown inside the adaptive dialog.
labels-name = Nome da etiqueta
# Label manager edit view: the name field's label (Paseo's "Name").
labels-field-name = Nome
# Label manager edit view: the colour swatch row's label (Paseo's "Color").
labels-field-color = Cor
# Label manager create text; shown inside the adaptive dialog.
labels-create = Criar etiqueta
# Label manager save text; shown inside the adaptive dialog.
labels-save = Salvar
# Label manager delete text; shown inside the adaptive dialog.
labels-delete = Excluir
# Label manager cancel text; shown inside the adaptive dialog.
labels-cancel = Cancelar
# Label manager back text; shown inside the adaptive dialog.
labels-back = Voltar
# Label manager host text; shown inside the adaptive dialog.
labels-host = Máquina anfitriã
# Label manager empty line, for no labels and for no match alike (Paseo's `manage.empty`).
labels-empty = Não há etiquetas neste host.
# Label manager no matches text; shown inside the adaptive dialog.
labels-no-matches = Nenhuma etiqueta correspondente
# Label manager no hosts text; shown inside the adaptive dialog.
labels-no-hosts = Adicione uma máquina anfitriã para gerenciar etiquetas.
# A book alias has not yet answered with a verified node identity.
labels-connect = Conecte-se a uma máquina anfitriã para carregar suas etiquetas.
# Label manager loading text; shown inside the adaptive dialog.
labels-loading = Carregando etiquetas…
# Label manager offline text; shown inside the adaptive dialog.
labels-offline = Este host está offline.
# Label manager unsupported text; shown inside the adaptive dialog.
labels-unsupported = Atualize este host para gerenciar etiquetas.
# Label manager load failed text; shown inside the adaptive dialog.
labels-load-failed = Não foi possível carregar as etiquetas. Tente novamente.
# Label manager pending text; shown inside the adaptive dialog.
labels-pending = Atualizando etiquetas…
# Label manager confirm text; shown inside the adaptive dialog.
labels-confirm = Excluir esta etiqueta e removê-la dos espaços de trabalho afetados?
# Advisory deletion inspection count; $count is the numeric workspace count.
labels-affected = { NUMBER($count) ->
    [one] Esta etiqueta é usada em um espaço de trabalho.
   *[other] Esta etiqueta é usada em { NUMBER($count) } espaços de trabalho.
    }
# Label manager taken text; shown inside the adaptive dialog.
labels-taken = Já existe uma etiqueta com este nome.
# Label manager missing text; shown inside the adaptive dialog.
labels-missing = Esta etiqueta não existe mais.
# Label manager failed text; shown inside the adaptive dialog.
labels-failed = Não foi possível atualizar as etiquetas. Tente novamente.
# Label manager invalid text; shown inside the adaptive dialog.
labels-invalid = Digite um nome para a etiqueta.
# Name of the violet swatch in the label editor; keep short.
labels-color-violet = Violeta
# Name of the sky swatch in the label editor; keep short.
labels-color-sky = Azul-celeste
# Name of the emerald swatch in the label editor; keep short.
labels-color-emerald = Esmeralda
# Name of the orange swatch in the label editor; keep short.
labels-color-orange = Laranja
# Name of the pink swatch in the label editor; keep short.
labels-color-pink = Rosa
# Name of the indigo swatch in the label editor; keep short.
labels-color-indigo = Índigo
# Name of the teal swatch in the label editor; keep short.
labels-color-teal = Verde-azulado
# Name of the red swatch in the label editor; keep short.
labels-color-red = Vermelho
# Name of the amber swatch in the label editor; keep short.
labels-color-amber = Âmbar
# Name of the blue swatch in the label editor; keep short.
labels-color-blue = Azul

# Exact selected connection retired; never replay the old request on another admission.
labels-changed = A conexão selecionada mudou. Tente novamente.

# Canonical workspace caller marks the registry target inactive or read-only; connecting cannot unlock it.
labels-read-only = Não é possível alterar etiquetas neste espaço de trabalho.

# Create label page (TRACKER 792): the row that creates it (Paseo's workspaceLabels.createConfirm).
labels-create-confirm = Criar
# Create label page: that row while the host answers (Paseo's workspaceLabels.creating).
labels-creating = Criando…
