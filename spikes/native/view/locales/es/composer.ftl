## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] El agente no puede hacer este cambio ahora.
    [not-offered] El agente ya no ofrece esta opción. Elige otra.
    [read-only] Este dispositivo solo puede consultar el equipo y no puede cambiar una sesión.
    [gone] Esta sesión ya no se ejecuta en su equipo.
    [unsupported] Este agente no puede cambiar sus opciones mientras la sesión está activa.
    [unavailable] No se pudo enviar el cambio. Inténtalo de nuevo en un momento.
   *[other] No se aplicó el cambio. Inténtalo de nuevo.
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = No se pudo actualizar esta lista. Puede estar desactualizada.

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = No se encontraron comandos

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = Los comandos de este agente aparecerán aquí después de que se ejecute una de sus sesiones.

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = Agregar archivo adjunto
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = Agregar imagen
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = Subir archivo
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = Archivo
# A pill's second line: the session's agent takes no images.
composer-file-no-images = Este agente no admite imágenes
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = Este agente no admite audio
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = El archivo es demasiado grande para enviarlo
# A pill's second line: an empty file.
composer-file-empty = El archivo está vacío
# A pill's second line: more files than one message may carry.
composer-file-too-many = Demasiados archivos para un solo mensaje
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = Demasiadas imágenes para un solo mensaje
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = El tipo de imagen no coincide con su extensión
# A pill's second line: the file changed while it was sent.
composer-file-changed = El archivo cambió durante el envío
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = No se pudo leer el archivo
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = No se pudo subir el archivo. Haz clic para reintentar

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = Cargando imagen…
# Image viewer action or status; a complete label.
composer-image-failed = No se pudo cargar la imagen
# Image viewer action or status; a complete label.
composer-image-close = Cerrar imagen
# Image viewer action or status; a complete label.
composer-image-zoom-in = Acercar
# Image viewer action or status; a complete label.
composer-image-zoom-out = Alejar
# Image viewer action or status; a complete label.
composer-image-reset = Restablecer zoom

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = No se pudo abrir el selector de archivos

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = No se pudo reanudar la sesión. Se conservaron los adjuntos.

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = Cargando archivos...

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = No se encontraron archivos

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = No se pudieron cargar los archivos. Edita la mención para reintentar.

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = Elemento del navegador

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = Comentarios de revisión

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = Historial del chat

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = Contexto de la solicitud de incorporación

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = Incidencia

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = Recurso de un complemento

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = No se pudo comprobar qué adjuntos admite el agente. Haz clic para reintentar.

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = Pegar imagen

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = No hay ninguna imagen en el portapapeles

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = Aún no se puede pegar este formato de imagen. Elige una imagen PNG, JPEG, GIF o WebP.


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = Ya hay un envío de adjuntos pendiente


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = Hay demasiados adjuntos de contexto


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = Este adjunto de contexto no es válido o es demasiado grande


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = Este adjunto pertenece a otro espacio de trabajo


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = Los adjuntos de contexto no están disponibles en este momento


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = No se pudo guardar el adjunto en este dispositivo. El archivo original no cambió.


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = Estos adjuntos conservados pueden pertenecer a un mensaje enviado antes del reinicio. No se pueden enviar hasta aclarar el estado de la entrega.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = No se envió el mensaje. Se conservaron los adjuntos preparados.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = Preparando adjuntos…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = Se conservó el mensaje con adjuntos porque no se confirmó su entrega. No se volverá a enviar automáticamente.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = Reintentar este mensaje


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = Enviando el mensaje conservado con adjuntos…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = Texto

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = Conversación anterior

# A sent message's review pill, its first line.
composer-sent-review = Revisión

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = Abrir adjunto de revisión

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = Abrir el elemento del navegador

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = Abrir adjunto de contexto

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = Abrir adjunto del historial del chat

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = { NUMBER($count) ->
    [one] { $count } comentario
   *[other] { $count } comentarios
    }

# Retry the captured sent image after its download failed.
composer-image-retry = Volver a cargar la imagen

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = No se pudo preparar un archivo adjunto. El mensaje no se ha enviado.

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = Editar borrador

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = El mensaje sin enviar y el borrador actual son demasiado largos para combinarlos.
