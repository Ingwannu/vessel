## Review comments on the Changes diff (ADR 0124). Reference: Paseo's
## review.comment words (review/surface.tsx, review/comment-sheet.tsx).

# The gutter button on a diff line. Keep short.
review-add = Ajouter un commentaire de revue
# A comment's pencil button.
review-edit = Modifier le commentaire de revue
# A comment's bin button.
review-delete = Supprimer le commentaire de revue
# The editor's name and the narrow sheet's title.
review-label = Commentaire de revue
# The empty editor.
review-placeholder = Laisser un commentaire
# The editor's Cancel button. Keep short.
review-cancel = Annuler
# Cancel's name for assistive technology.
review-cancel-accessibility = Annuler le commentaire de revue
# The inline editor's save button. Keep short.
review-save = Commenter
# The save button's name for assistive technology.
review-save-accessibility = Enregistrer le commentaire de revue
# The narrow sheet's save button. Keep short.
review-sheet-save = Enregistrer
# Under the editor when the comment is past its bound; the save button is off.
review-too-long = Un commentaire peut contenir au maximum 16 Kio.
# The button over the Changes list; count is the comments the review holds.
review-feedback-send = Envoyer les commentaires ({ NUMBER($count) })
# The button while the review is on its way.
review-feedback-sending = Envoi des commentaires ({ NUMBER($count) })
# The chooser's title when several agents could take the review.
review-feedback-choose = Choisir un agent
# The toast once the review was sent.
review-feedback-sent = Commentaires envoyés à { $recipient }
# Why the button is off: no agent in this workspace.
review-feedback-no-agents = Ouvrez un onglet d’agent dans cet espace de travail pour envoyer les commentaires.
# Why the button is off: the machine is not connected.
review-feedback-disconnected = Connectez-vous à l’hôte pour envoyer les commentaires.
# Why the button is off: no comment's line is in the diff.
review-feedback-no-context = Les commentaires enregistrés ne correspondent plus à ce diff.
# The send failed.
review-feedback-failed = Échec de l’envoi des commentaires. Réessayez.
# The words sent to the agent with the review.
review-feedback-prompt = Veuillez traiter cette revue de code.
