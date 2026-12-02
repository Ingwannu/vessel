## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = Comprobando el acceso de esta conexión

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = Comprobar acceso

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = Esta conexión no puede administrar dispositivos emparejados. Usa una conexión con permisos de administración.


# Authority read failed because the selected admission was replaced.
device-authority-changed = No se pudo comprobar el acceso porque cambió la conexión con el equipo. Vuelve a comprobarlo.

# Authority read failed because its original transport closed.
device-authority-offline = No se pudo comprobar el acceso porque el equipo se desconectó. Vuelve a conectarte y compruébalo.

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = No se pudo comprobar el acceso de forma segura. Vuelve a abrir la aplicación e inténtalo de nuevo.

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = No se pudo comprobar el acceso porque el equipo devolvió una respuesta no válida. Inténtalo de nuevo.

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = El acceso de administración no está confirmado para esta conexión. Comprueba el acceso antes de volver a intentarlo.

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = Este equipo no puede indicar los permisos de conexión. Actualiza Vessel en ese equipo y vuelve a conectarte.

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = No se pudo comprobar el acceso de esta conexión. Vuelve a conectarte al equipo e inténtalo de nuevo.

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = No se pudo comprobar el acceso de esta conexión en este momento. Inténtalo de nuevo.

# Short settings row title above the known non-admin explanation.
device-authority-management = Administración de dispositivos

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = Resultado sin confirmar
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = No se pudo confirmar si se creó un enlace de emparejamiento. No es seguro mostrarlo. Crea otro enlace cuando lo necesites.
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = No se pudo confirmar si se revocó el acceso. Revisa los dispositivos emparejados antes de intentarlo de nuevo. Vuelve a conectarte si hace falta.
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = No se pudo confirmar si se creó el enlace de emparejamiento ni si se revocó el acceso. Revisa los dispositivos emparejados antes de intentarlo de nuevo. Vuelve a conectarte y crea otro enlace si hace falta.
