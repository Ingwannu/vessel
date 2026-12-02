## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = Forker la conversation à partir d’ici
# Our node's one fork target. Keep short.
fork-in-new-session = Créer une branche dans une nouvelle session
# Heading above a fork that never held a conversation.
fork-empty-heading = La nouvelle branche n’a pas démarré
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = L’agent n’a pas créé de branche au point choisi. Rien ne peut continuer dans cette session. Supprimez-la et réessayez.
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = Cet agent ne sait pas créer une branche de conversation. Cette session ne peut pas continuer.
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = Supprimer
# First line of a fork; title is the origin's session title.
fork-from-title = Branche de « { $title } »
# First line when the source's title is unknown or blank.
fork-from-other = Branche d’une autre session

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = Impossible de créer une branche au point sélectionné. Choisissez un autre tour et réessayez.

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = Cet appareil ne peut pas créer de branche de cette conversation.

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = Mettez Vessel à jour sur cet appareil et sur la machine avant de créer une branche.

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = Cette conversation n’est plus disponible.

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = Impossible de créer une branche de cette conversation pour le moment. Rouvrez-la avant de réessayer.

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = Cet agent ne sait pas créer de branche de conversation.

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = L’agent de cette conversation n’est pas installé sur la machine.

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = Impossible de démarrer l’agent pour créer la branche. Réessayez.

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = La machine ne peut pas créer de branche de cette conversation pour le moment. Réessayez plus tard.

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = Impossible de confirmer la création de la branche. Vérifiez la liste des sessions avant de réessayer.

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = La conversation d’origine a été supprimée.

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = Cet appareil ne peut pas lire la conversation d’origine.

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = Mettez Vessel à jour sur cet appareil et sur la machine pour lire la conversation d’origine.

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = La machine est indisponible. Rouvrez la session pour réessayer de lire la conversation d’origine.

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = Impossible de lire la conversation d’origine. Rouvrez la session pour réessayer.

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = L’agent n’a pas pu créer la branche. Rien ne peut continuer dans cette session. Supprimez-la et réessayez.
