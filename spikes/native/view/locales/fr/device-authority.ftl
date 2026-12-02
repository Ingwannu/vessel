## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = Vérification de l’accès de cette connexion

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = Vérifier l’accès

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = Cette connexion ne peut pas gérer les appareils associés. Utilisez une connexion avec les droits d’administration.


# Authority read failed because the selected admission was replaced.
device-authority-changed = Impossible de vérifier l’accès car la connexion à cette machine a changé. Vérifiez-le de nouveau.

# Authority read failed because its original transport closed.
device-authority-offline = Impossible de vérifier l’accès car la machine est déconnectée. Reconnectez-vous et vérifiez-le de nouveau.

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = Impossible de vérifier l’accès de façon sûre. Rouvrez l’application et réessayez.

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = Impossible de vérifier l’accès car la machine a renvoyé une réponse invalide. Réessayez.

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = Les droits d’administration de cette connexion ne sont pas confirmés. Vérifiez l’accès avant de réessayer.

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = Cette machine ne peut pas indiquer les droits de connexion. Mettez-y Vessel à jour et reconnectez-vous.

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = Impossible de vérifier l’accès de cette connexion. Reconnectez-vous à la machine et réessayez.

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = Impossible de vérifier l’accès de cette connexion pour le moment. Réessayez.

# Short settings row title above the known non-admin explanation.
device-authority-management = Gestion des appareils

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = Résultat non confirmé
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = Impossible de confirmer la création du lien d’association. Il ne peut pas être affiché de façon sûre. Créez un nouveau lien si nécessaire.
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = Impossible de confirmer la révocation de l’accès. Vérifiez les appareils associés avant de réessayer. Reconnectez-vous si nécessaire.
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = Impossible de confirmer la création du lien d’association ou la révocation de l’accès. Vérifiez les appareils associés avant de réessayer. Reconnectez-vous et créez un nouveau lien si nécessaire.
