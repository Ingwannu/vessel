## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = Crear solicitud
# The entry while the request runs. Keep short.
pulls-creating = Creando solicitud…
# Toast after the pull request was made. Keep short.
pulls-created = Solicitud creada
# Toast when one was already open for the branch. Keep short.
pulls-existing = Ya había una solicitud abierta para esta rama
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = Ver solicitud
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = Solicitud de incorporación
# Toast title when making it failed. Keep short.
pulls-failed = No se pudo crear la solicitud de incorporación

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = No se puede crear la solicitud porque esta rama aún no tiene commits nuevos
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = No se puede crear la solicitud porque no estás en una rama
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = No se puede crear la solicitud porque esta rama no tiene un repositorio remoto de GitHub
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = No se puede crear la solicitud ahora porque { $host } no está conectado
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = No se puede crear la solicitud porque este equipo no ha iniciado sesión en { $host }. Ejecuta gh auth login en el equipo.
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = No se puede crear la solicitud porque { $host } rechazó el inicio de sesión de este equipo
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = No se puede crear la solicitud ahora porque { $host } limita las peticiones. Inténtalo más tarde.
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = No se puede crear la solicitud ahora porque no se puede conectar con { $host }
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = No se puede crear la solicitud porque este equipo ya supervisa el máximo de solicitudes de incorporación
# Why Create PR is unavailable: the session ended.
pulls-ended = No se puede crear la solicitud porque esta sesión terminó
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = No se puede crear la solicitud en este momento

# The form's title. Keep short.
pulls-form-title = Crear solicitud de incorporación
# Title field label. Keep short.
pulls-field-title = Título
# Description field label. Keep short.
pulls-field-body = Descripción
# Base branch field label. Keep short.
pulls-field-base = Rama base
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = Rama predeterminada
# Draft check box label. Keep short.
pulls-field-draft = Crear como borrador
# Close the form without sending. Keep short.
pulls-cancel = Cancelar
# The title is empty.
pulls-title-blank = Escribe un título
# The title is too long.
pulls-title-long = Usa un título de hasta 256 caracteres
# The description is too long.
pulls-body-long = Usa una descripción de menos de 64 KB
# The wire refused the title or description for another rule.
pulls-not-accepted = No se puede enviar este título o esta descripción

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = Sube esta rama antes de crear la solicitud
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = Se rechazó la subida de esta rama
# Refused by the forge; its own message is shown under this.
pulls-rejected = Se rechazó la solicitud de incorporación
# Refused for a reason this app does not know.
pulls-refused-unknown = No se creó la solicitud de incorporación

# A pull request's state, beside its icon. Keep short.
pulls-state-open = Abierto
# A draft's state. Keep short.
pulls-state-draft = Borrador
# A merged one's state. Keep short.
pulls-state-merged = Fusionado
# A closed one's state. Keep short.
pulls-state-closed = Cerrado
# A state this app does not know. Keep short.
pulls-state-unknown = Desconocido

# Section title. Keep short.
pulls-checks = Comprobaciones
# Section title. Keep short.
pulls-activity = Actividad
# Checks headline: one failed.
pulls-checks-failure = Algunas comprobaciones no se superaron
# Checks headline: some still run.
pulls-checks-pending = Algunas comprobaciones aún no han terminado
# Checks headline: all passed.
pulls-checks-success = Todas las comprobaciones se superaron
# Checks headline: none reported.
pulls-checks-none = Sin comprobaciones
# Checks headline: not read yet.
pulls-checks-unknown = Aún no se han consultado las comprobaciones
# A count of failing checks. $count is a number.
pulls-count-failing = { NUMBER($count) } con errores
# A count of running checks. $count is a number.
pulls-count-pending = { NUMBER($count) } en curso
# A count of passed checks. $count is a number.
pulls-count-passed = { NUMBER($count) } correctas
# More failing checks than listed.
pulls-checks-more = Hay más comprobaciones con errores que no se muestran

# Review verdict. Keep short.
pulls-approved = Aprobó
# Review verdict. Keep short.
pulls-changes-requested = Se solicitaron cambios
# Review verdict. Keep short.
pulls-review-required = Se requiere una revisión
# Unresolved review threads. $count is a number.
pulls-unresolved = { NUMBER($count) ->
    [one] { $count } hilo sin resolver
   *[other] { $count } hilos sin resolver
    }

# Mergeability. Keep short.
pulls-merge-ready = Lista para fusionar
# Mergeability. Keep short.
pulls-merge-conflicts = Conflictos con la rama base
# Mergeability. Keep short.
pulls-merge-blocked = Bloqueada por una regla
# Mergeability. Keep short.
pulls-merge-unstable = Hay comprobaciones sin aprobar
# Mergeability. Keep short.
pulls-merge-behind = Retrasada respecto a la rama base
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = Aún se desconoce

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = Abrir en { $host }
# Read it from the forge now. Keep short.
pulls-refresh = Actualizar
# Empty view title.
pulls-empty-title = Aún no hay solicitud de incorporación
# Empty view description.
pulls-empty-description = Crea una solicitud para esta copia de trabajo y consulta aquí sus detalles.

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = correcta
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = con errores
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = en curso

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = Fusionar PR (squash)
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = Fusionar PR (merge)
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = Fusionar PR (rebase)
# A merge entry while the merge runs. Keep short.
pulls-merging = Fusionando solicitud…
# Toast after the merge. Keep short.
pulls-merged = Solicitud fusionada
# Toast title when the merge failed. Keep short.
pulls-merge-failed = No se pudo fusionar la solicitud
# Merge refused: the session has no pull request.
pulls-merge-missing = No se puede fusionar porque aún no hay una solicitud de incorporación
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = No se puede fusionar porque la solicitud de esta sesión ahora es la #{ $number }
# Merge refused: already merged.
pulls-merge-already = No se puede fusionar porque la solicitud ya se fusionó
# Merge refused: closed.
pulls-merge-closed = No se puede fusionar porque se cerró la solicitud
# Merge refused: a draft.
pulls-merge-draft = No se puede fusionar porque la solicitud sigue siendo un borrador
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = No se puede fusionar porque hay commits nuevos en la rama. Inténtalo de nuevo tras actualizar.
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = No se puede fusionar hasta que GitHub indique que la solicitud está lista
# Merge refused: the repository does not allow the method.
pulls-merge-method = No se puede fusionar porque el repositorio no admite este método de fusión
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = No se puede fusionar aquí porque el repositorio usa una cola de fusión
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = No se puede fusionar porque GitHub no puede fusionar con este método los mismos commits que revisaste
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = No se puede fusionar en este momento porque GitHub no está conectado
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = Se rechazó la fusión
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = No se fusionó la solicitud de incorporación
# Switch label in the pull request view. Keep it one line.
pulls-feedback = Enviar a la sesión los errores de comprobación y las revisiones
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = Ver
# The pane's words when the pull request could not be read.
pulls-pane-failed = No se pudo actualizar el estado de git.
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = Reintentar
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = { NUMBER($count) } omitidas
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = { $parts } { NUMBER($total) ->
    [one] comprobación
   *[other] comprobaciones
    }
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = { NUMBER($count) ->
    [one] { $count } comprobación con errores
   *[other] { $count } comprobaciones con errores
    }
# A group of checks still running. $count is a number.
pulls-group-pending = { NUMBER($count) ->
    [one] { $count } comprobación en curso
   *[other] { $count } comprobaciones en curso
    }
# A group of passed checks. $count is a number.
pulls-group-passed = { NUMBER($count) ->
    [one] { $count } comprobación correcta
   *[other] { $count } comprobaciones correctas
    }
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = { NUMBER($count) ->
    [one] { $count } comprobación omitida
   *[other] { $count } comprobaciones omitidas
    }
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = en curso desde hace { $duration }
# The pane's Activity when the pull request has none.
pulls-no-activity = Aún no hay actividad
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = Comentó
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = Aprobó
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = Solicitó cambios
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = Revisó
# A review thread with no file, in its header.
pulls-thread-discussion = Hilo de discusión
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = Resuelto
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = Desactualizado
# An activity card's age: under a minute.
pulls-age-now = ahora mismo
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = hace { NUMBER($count) } min
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = hace { NUMBER($count) } h
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = hace { NUMBER($count) } d
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = { NUMBER($count) ->
    [one] hace { NUMBER($count) } mes
   *[other] hace { NUMBER($count) } meses
    }
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = { NUMBER($count) ->
    [one] hace { NUMBER($count) } año
   *[other] hace { NUMBER($count) } años
    }
# A card whose author the forge did not name.
pulls-unknown-author = Desconocido
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = Añadir al chat
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = Añadiendo…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = Añadir todo al chat
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = Actualizar el estado de Git y { $forge }
# The refresh icon's name while it reads.
pulls-refreshing = Actualizando…
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = Copiar
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = Acciones del comentario
# The name of the button that opens a review thread's menu.
pulls-thread-actions = Acciones del hilo
