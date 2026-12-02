## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = Plein écran
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = Quitter le plein écran
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = Écrire à l’agent…
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = Prompt du terminal
# Built-in /exit description in autocomplete.
composer-shell-client-exit = Archiver l’agent actuel
# Built-in /clear description in autocomplete.
composer-shell-client-clear = Archiver cet agent et démarrer un nouveau brouillon
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = Choisissez un projet pour afficher les commandes
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = Sélectionnez un modèle pour afficher les commandes
# Pending provider command discovery.
composer-shell-commands-loading = Chargement des commandes…
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = Impossible de charger les commandes
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = Envoi…
# Editor retained in a view-only context.
composer-shell-read-only = Cette conversation est en lecture seule.
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = Aucun fichier correspondant n’a été trouvé dans cet espace de travail.
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = Ce fichier se trouve en dehors des dossiers accessibles de l’espace de travail.
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] Ce fournisseur ne propose pas de catalogue de commandes.
    [version] Mettez Vessel à jour sur cet appareil et sur la machine pour charger les commandes.
    [access] Cet appareil ne peut pas charger les commandes.
    [disconnected] Connectez-vous à cette machine pour voir les commandes.
    [invalid] Les paramètres du brouillon n’ont pas permis de charger les commandes.
   *[unavailable] Impossible de charger les commandes. Réessayez.
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = Sur quoi voulez-vous travailler ?

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = Corrigez un test qui échoue dans ce projet

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = Expliquez la structure de ce projet

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = Planifiez la prochaine étape de cette fonctionnalité

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = Trouvez et corrigez un bug dans ce projet

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = Dossier personnel

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = Que doit faire l’agent ? ({ $key } pour démarrer)

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = Écrivez à l’agent… ({ $key } pour envoyer)
