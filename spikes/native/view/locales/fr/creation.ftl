## New session/workspace creation, shown inline while the draft is pending.
# Provisioning progress. Keep the whole sentence together.
creation-preparing-workspace = Préparation de l’espace de travail…
# Agent or shell registration progress.
creation-creating-resource = Démarrage de la session…
# Registration succeeded; first-message delivery is a separate stage.
creation-sending-first-message = Envoi du premier message…
# No command was sent; retry is safe.
creation-queue-full = L’envoi n’est pas encore possible. Réessayez lorsque l’application sera prête.
# The node has no required creation capability.
creation-unsupported = Cette machine ne permet pas encore de créer une session de cette façon.
# No side effect was sent to an offline node.
creation-offline = Connectez-vous à la machine sélectionnée et réessayez.
# An explicit node refusal; raw diagnostics are not interpolated here.
creation-refused = La machine a refusé cette étape. Votre brouillon a été conservé.
# Side effect may have committed; never invite blind resubmission.
creation-outcome-unknown = La connexion s’est terminée avant la confirmation du résultat. Vérifiez la session existante avant d’en démarrer une autre.

# Registration is retained after a known first-message refusal.
creation-registered-retry = La session a été créée. Réessayez d’y envoyer le premier message.
# Retries delivery to the already-created session.
creation-retry-first-message = Renvoyer le premier message

# Workspace launch and primary action; empty Chat creates only a workspace.
creation-create-workspace = Créer un espace de travail

# Launch target: a chat, or only a workspace when there is no payload.
creation-launch-chat = Discussion

# Launch target: the node configured shell, distinct from a stored profile.
creation-launch-shell = Terminal vide
