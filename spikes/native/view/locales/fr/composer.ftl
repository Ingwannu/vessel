## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] L’agent ne peut pas effectuer cette modification pour le moment.
    [not-offered] L’agent ne propose plus cette option. Choisissez-en une autre.
    [read-only] Cet appareil peut seulement consulter la machine et ne peut pas modifier la session.
    [gone] Cette session n’est plus en cours sur sa machine.
    [unsupported] Cet agent ne peut pas modifier ses options pendant la session.
    [unavailable] Impossible d’envoyer la modification pour le moment. Réessayez dans un instant.
   *[other] La modification n’a pas été appliquée. Réessayez.
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = Cette liste n’a pas pu être actualisée. Elle est peut-être obsolète.

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = Aucune commande trouvée

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = Les commandes de cet agent apparaîtront ici après l’exécution d’une de ses sessions.

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = Ajouter une pièce jointe
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = Ajouter une image
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = Importer un fichier
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = Fichier
# A pill's second line: the session's agent takes no images.
composer-file-no-images = Cet agent n’accepte pas les images
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = Cet agent n’accepte pas l’audio
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = Le fichier est trop volumineux pour être envoyé
# A pill's second line: an empty file.
composer-file-empty = Le fichier est vide
# A pill's second line: more files than one message may carry.
composer-file-too-many = Trop de fichiers pour un seul message
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = Trop d’images pour un seul message
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = Le type d’image ne correspond pas à son extension
# A pill's second line: the file changed while it was sent.
composer-file-changed = Le fichier a changé pendant l’envoi
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = Impossible de lire le fichier
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = Échec de l’envoi. Cliquez pour réessayer

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = Chargement de l’image…
# Image viewer action or status; a complete label.
composer-image-failed = Impossible de charger l’image
# Image viewer action or status; a complete label.
composer-image-close = Fermer l’image
# Image viewer action or status; a complete label.
composer-image-zoom-in = Zoomer
# Image viewer action or status; a complete label.
composer-image-zoom-out = Dézoomer
# Image viewer action or status; a complete label.
composer-image-reset = Réinitialiser le zoom

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = Impossible d’ouvrir le sélecteur de fichiers

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = Impossible de reprendre la session. Vos pièces jointes ont été conservées.

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = Chargement des fichiers…

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = Aucun fichier trouvé

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = Impossible de charger les fichiers. Modifiez la mention pour réessayer.

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = Élément du navigateur

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = Commentaires de relecture

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = Historique de la conversation

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = Contexte de la demande de fusion

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = Ticket

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = Ressource d’une extension

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = Impossible de vérifier quelles pièces jointes l’agent accepte. Cliquez pour réessayer.

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = Coller une image

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = Le presse-papiers ne contient aucune image

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = Ce format d’image ne peut pas encore être collé. Choisissez une image PNG, JPEG, GIF ou WebP.


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = Un envoi de pièces jointes est déjà en attente


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = Trop de pièces jointes de contexte


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = Cette pièce jointe de contexte est invalide ou trop volumineuse


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = Cette pièce jointe appartient à un autre espace de travail


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = Les pièces jointes de contexte sont indisponibles pour le moment


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = Impossible d’enregistrer la pièce jointe sur cet appareil. Le fichier source est intact.


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = Ces pièces jointes conservées peuvent appartenir à un message envoyé avant le redémarrage. L’envoi est bloqué jusqu’à ce que son état soit établi.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = Le message n’a pas été envoyé. Ses pièces jointes préparées ont été conservées.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = Préparation des pièces jointes…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = Le message avec pièces jointes a été conservé car sa livraison n’est pas confirmée. Il ne sera pas renvoyé automatiquement.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = Réessayer d’envoyer ce message


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = Envoi du message conservé avec ses pièces jointes…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = Texte

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = Conversation précédente

# A sent message's review pill, its first line.
composer-sent-review = Revue

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = Ouvrir la revue jointe

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = Ouvrir l’élément de navigateur joint

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = Ouvrir la pièce jointe de contexte

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = Ouvrir l’historique de conversation joint

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = { NUMBER($count) ->
    [one] { $count } commentaire
   *[other] { $count } commentaires
    }

# Retry the captured sent image after its download failed.
composer-image-retry = Recharger l’image

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = Impossible de préparer une pièce jointe. Le message n’a pas été envoyé.

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = Modifier le brouillon

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = Le message non envoyé et le brouillon actuel sont trop longs pour être réunis.
