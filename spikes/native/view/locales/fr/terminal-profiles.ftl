## Settings › Terminals: a machine's terminal profiles (ADR 0117), after
## Paseo's settings.host.terminalProfiles strings, "machine" where Paseo says
## "host". Short labels are buttons.

# The section's title (Paseo's sectionTitle).
terminal-profiles-title = Profils de terminal

# The one card while the machine is not connected (Paseo's unavailable).
terminal-profiles-unavailable = Connectez-vous à cette machine pour gérer les profils de terminal

# The one card while the machine's node predates terminal profiles; Paseo shows nothing then.
terminal-profiles-too-old = Le nœud de cette machine est trop ancien pour les profils de terminal. Mettez-le à jour pour les gérer ici.

# The card when the list has no rows (Paseo's emptyState).
terminal-profiles-empty = Aucun profil pour le moment. Ajoutez-en un pour lancer des terminaux avec une commande précise.

# The section heading's plus button, its accessible name (Paseo's addProfileTitle). Keep short.
terminal-profiles-add = Ajouter un profil de terminal

# A row's Move up button, its accessible name (Paseo's moveUp). Keep short.
terminal-profiles-move-up = Monter

# A row's Move down button, its accessible name (Paseo's moveDown). Keep short.
terminal-profiles-move-down = Descendre

# A row's Edit button, its accessible name (Paseo's editProfile). Keep short.
terminal-profiles-edit = Modifier le profil

# A row's Remove button, its accessible name, and the remove confirmation's destructive button (Paseo's remove). Keep short.
terminal-profiles-remove = Retirer

# The edit dialog's title when it adds a row (Paseo's addProfileTitle).
terminal-profiles-add-title = Ajouter un profil de terminal

# The edit dialog's title when it changes a row (Paseo's editProfileTitle).
terminal-profiles-edit-title = Modifier le profil de terminal

# The edit dialog's Name field label (Paseo's nameLabel). Keep short.
terminal-profiles-name-label = Nom

# The edit dialog's Command field label (Paseo's commandLabel). Keep short.
terminal-profiles-command-label = Commande

# The edit dialog's Arguments field label (Paseo's argsLabel). Keep short.
terminal-profiles-args-label = Arguments

# The Name field's placeholder (Paseo's namePlaceholder): a product name, not translated.
terminal-profiles-name-placeholder = Claude Code

# The Command field's placeholder (Paseo's commandPlaceholder): a program's name, not translated.
terminal-profiles-command-placeholder = claude

# The Arguments field's placeholder (Paseo's argsPlaceholder): a program's option, not translated.
terminal-profiles-args-placeholder = --dangerously-skip-permissions

# Under the Arguments field (Paseo's argsHint).
terminal-profiles-args-hint = Arguments séparés par des espaces, transmis à la commande

# Under an empty Name field after Save (Paseo's nameRequired).
terminal-profiles-name-required = Le nom est obligatoire

# Under an empty Command field after Save (Paseo's commandRequired).
terminal-profiles-command-required = La commande est obligatoire

# The edit dialog's Save button (Paseo's save). Keep short.
terminal-profiles-save = Enregistrer

# The Save button's words while the save waits for the machine (Paseo's saving). Keep short.
terminal-profiles-saving = Enregistrement…

# The dialogs' Cancel button (Paseo's common.actions.cancel). Keep short.
terminal-profiles-cancel = Annuler

# The remove confirmation's title (Paseo's removeConfirmTitle).
terminal-profiles-remove-title = Supprimer le profil ?

# The remove confirmation's message (Paseo's removeConfirmMessage); $name is the profile's name.
terminal-profiles-remove-message = Retirer « { $name } » ?

# Over the list when a move or removal was not kept (Paseo's common.errors.unableToSave).
terminal-profiles-unable-to-save = Impossible d’enregistrer

# Why a change was not kept: this device may read the machine's settings but not change them.
terminal-profiles-forbidden = Cet appareil n’est pas autorisé à modifier les paramètres de cette machine.

# Why a change was not kept: the machine refused it or did not answer.
terminal-profiles-refused = La machine a refusé la modification. Réessayez.

# Why a draft cannot be kept: a field, or the command with its arguments, is longer than a profile may be.
terminal-profiles-too-long = Ce profil est trop long pour être enregistré.

# Why a draft cannot be kept: a field holds a character a profile may not have (a control character).
terminal-profiles-character = Ce profil contient un caractère interdit.

# Why a draft cannot be kept: the machine already keeps the most profiles it may.
terminal-profiles-too-many = Cette machine a atteint le nombre maximal de profils.

# Title and assistive label of the selected machine's hook policy switch.
terminal-profiles-hooks-title = Activer les scripts de liaison des agents du terminal

# Explains the notifications and that enabling the switch edits agent config files.
terminal-profiles-hooks-hint = Recevez l’état et les notifications des agents du terminal. Des scripts de liaison sont installés dans leurs fichiers de configuration.

# Failure shown after the machine cannot read or save the hook policy.
terminal-profiles-hooks-refused = Impossible de lire ou de modifier les scripts de liaison des agents du terminal.

# Retry button after the hook policy could not be read.
terminal-profiles-hooks-retry = Réessayer
