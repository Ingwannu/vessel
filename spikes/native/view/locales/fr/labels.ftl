## Host-local workspace labels. Session metadata is a separate domain.
# Label manager title text; shown inside the adaptive dialog.
labels-title = Étiquettes
# Label manager manage text; shown inside the adaptive dialog.
labels-manage = Gérer les étiquettes
# Header for a retained name/color draft, including pending save/inspection.
labels-edit = Modifier l’étiquette
# The pencil's accessible name on a label row (Paseo's workspaceLabels.manage.editLabel); $name is the label.
labels-edit-named = Modifier { $name }
# Destructive confirmation target; $name is the original host label, never the unsaved replacement.
labels-delete-title = Supprimer « { $name } » ?
# Label manager search text; shown inside the adaptive dialog.
labels-search = Rechercher des étiquettes
# Label manager name text; shown inside the adaptive dialog.
labels-name = Nom de l’étiquette
# Label manager edit view: the name field's label (Paseo's "Name").
labels-field-name = Nom
# Label manager edit view: the colour swatch row's label (Paseo's "Color").
labels-field-color = Couleur
# Label manager create text; shown inside the adaptive dialog.
labels-create = Créer une étiquette
# Label manager save text; shown inside the adaptive dialog.
labels-save = Enregistrer
# Label manager delete text; shown inside the adaptive dialog.
labels-delete = Supprimer
# Label manager cancel text; shown inside the adaptive dialog.
labels-cancel = Annuler
# Label manager back text; shown inside the adaptive dialog.
labels-back = Retour
# Label manager host text; shown inside the adaptive dialog.
labels-host = Hôte
# Label manager empty line, for no labels and for no match alike (Paseo's `manage.empty`).
labels-empty = Aucune étiquette sur cet hôte.
# Label manager no matches text; shown inside the adaptive dialog.
labels-no-matches = Aucune étiquette correspondante
# Label manager no hosts text; shown inside the adaptive dialog.
labels-no-hosts = Ajoutez un hôte pour gérer ses étiquettes.
# A book alias has not yet answered with a verified node identity.
labels-connect = Connectez-vous à un hôte pour charger ses étiquettes.
# Label manager loading text; shown inside the adaptive dialog.
labels-loading = Chargement des étiquettes…
# Label manager offline text; shown inside the adaptive dialog.
labels-offline = Cet hôte est hors ligne.
# Label manager unsupported text; shown inside the adaptive dialog.
labels-unsupported = Mettez à jour cet hôte pour gérer les étiquettes.
# Label manager load failed text; shown inside the adaptive dialog.
labels-load-failed = Impossible de charger les étiquettes. Réessayez.
# Label manager pending text; shown inside the adaptive dialog.
labels-pending = Mise à jour des étiquettes…
# Label manager confirm text; shown inside the adaptive dialog.
labels-confirm = Supprimer cette étiquette et la retirer des espaces de travail concernés ?
# Advisory deletion inspection count; $count is the numeric workspace count.
labels-affected = { NUMBER($count) ->
    [one] Cette étiquette est utilisée dans un espace de travail.
   *[other] Cette étiquette est utilisée dans { NUMBER($count) } espaces de travail.
    }
# Label manager taken text; shown inside the adaptive dialog.
labels-taken = Une étiquette porte déjà ce nom.
# Label manager missing text; shown inside the adaptive dialog.
labels-missing = Cette étiquette n’existe plus.
# Label manager failed text; shown inside the adaptive dialog.
labels-failed = Impossible de mettre à jour les étiquettes. Réessayez.
# Label manager invalid text; shown inside the adaptive dialog.
labels-invalid = Saisissez un nom pour l’étiquette.
# Name of the violet swatch in the label editor; keep short.
labels-color-violet = Violet
# Name of the sky swatch in the label editor; keep short.
labels-color-sky = Bleu ciel
# Name of the emerald swatch in the label editor; keep short.
labels-color-emerald = Émeraude
# Name of the orange swatch in the label editor; keep short.
labels-color-orange = Orange
# Name of the pink swatch in the label editor; keep short.
labels-color-pink = Rose
# Name of the indigo swatch in the label editor; keep short.
labels-color-indigo = Indigo
# Name of the teal swatch in the label editor; keep short.
labels-color-teal = Bleu canard
# Name of the red swatch in the label editor; keep short.
labels-color-red = Rouge
# Name of the amber swatch in the label editor; keep short.
labels-color-amber = Ambre
# Name of the blue swatch in the label editor; keep short.
labels-color-blue = Bleu

# Exact selected connection retired; never replay the old request on another admission.
labels-changed = La connexion sélectionnée a changé. Réessayez.

# Canonical workspace caller marks the registry target inactive or read-only; connecting cannot unlock it.
labels-read-only = Les étiquettes ne sont pas modifiables dans cet espace de travail.

# Create label page (TRACKER 792): the row that creates it (Paseo's workspaceLabels.createConfirm).
labels-create-confirm = Créer
# Create label page: that row while the host answers (Paseo's workspaceLabels.creating).
labels-creating = Création…
