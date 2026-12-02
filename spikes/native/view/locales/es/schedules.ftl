## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = Todos los equipos

# Active filter empty title; centred, short.
schedules-empty-active = No hay programaciones activas

# Ended filter empty title; centred, short.
schedules-empty-ended = No hay programaciones finalizadas

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = No hay programaciones en otros estados

# Active empty description below the calendar-clock glyph.
schedules-empty-description = Las programaciones ejecutan agentes a intervalos regulares.

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = No se pudieron cargar las programaciones

# Ghost load-error retry and safe host retry action; short.
schedules-retry = Inténtalo de nuevo

# Cancel schedule deletion; short.
schedules-cancel = Cancelar

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = Pausando…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = Reanudando…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = Iniciando…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = Eliminando…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = Chat sin título

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = Detalles del chat no disponibles

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = Detalles del proyecto no disponibles

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = Detalles del árbol de trabajo no disponibles

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = Carpeta predeterminada del agente

# History clause when the node reports no past run; short.
schedules-never-run = Nunca ejecutado

# List unavailable because the peer has no schedule method.
schedules-failed-older = Actualiza este equipo para usar las programaciones.

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = No se puede conectar con este equipo. Comprueba la conexión e inténtalo de nuevo.

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = Aún se procesan otras solicitudes de programación. Inténtalo de nuevo en un momento.

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = El equipo devolvió una respuesta inesperada. Actualiza la lista antes de reintentar.

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = Vuelve a abrir la aplicación para enviar más solicitudes de programación.

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = Este dispositivo no puede ver las programaciones de este equipo.

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = El equipo no pudo aceptar esta programación. Actualiza la lista y revisa sus ajustes.

# Device credential no longer accepted.
schedules-failed-unauthorized = Vuelve a emparejar este dispositivo con el equipo.

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = Actualiza la aplicación y este equipo para que puedan conectarse.

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = La programación o su destino ya no están disponibles. Actualiza la lista.

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = La programación cambió o no puede ejecutarse en su estado actual. Actualiza la lista.

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = Este equipo no puede realizar esa acción de programación.

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = Instala en el equipo el agente de esta programación antes de ejecutarla.

# Node could not start the scheduled agent.
schedules-failed-spawn = El equipo no pudo iniciar el agente. Revisa su instalación y su carpeta.

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = El equipo está ocupado o se está apagando. Inténtalo de nuevo en un momento.

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = El equipo no pudo completar la solicitud. Actualiza la lista antes de reintentar.

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = Algunos detalles no se pueden mostrar. Actualiza la aplicación e inténtalo de nuevo.

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = ahora mismo

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = hace { NUMBER($count, useGrouping: "false") } min

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = hace { NUMBER($count, useGrouping: "false") } h

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = hace { NUMBER($count, useGrouping: "false") } d

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { NUMBER($day, useGrouping: "false") } de { formats-month }

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = Creación: { $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = en breve

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = en { NUMBER($count, useGrouping: "false") } min

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = en { NUMBER($count, useGrouping: "false") } h

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = en { NUMBER($count, useGrouping: "false") } d

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = ¿Eliminar «{ $title }»? Esta acción no se puede deshacer.

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = Eliminar

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = No se pudo confirmar esta acción. Es posible que se haya completado. Comprueba el estado actual antes de reintentar.

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = No hay equipos que coincidan

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = Acciones de la programación

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = Acciones de la comprobación periódica

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = Las programaciones no están disponibles en esta versión para navegador.

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = Filtrar por equipo

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = Esta función de programación no está disponible en esta versión.

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = Cambió la conexión con este equipo. Actualiza la lista antes de reintentar.

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = El equipo no respondió a tiempo. Comprueba la conexión e inténtalo de nuevo.

# Runnable bucket label and active status badge.
schedules-active = Activa

# Filter for schedules that have finished.
schedules-ended = Finalizada

# A newer node reported a status this app does not recognize.
schedules-unknown = Desconocido

# Status badge for an explicitly paused schedule.
schedules-paused = En pausa

# Status badge when a schedule has used its run allowance.
schedules-finished = Completada

# Status badge when the schedule reached its expiry time.
schedules-expired = Vencida

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = El usuario que la creó ya no está

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = El destino ya no está disponible

# Row notice when the paired device cannot change the schedule.
schedules-read-only = Este dispositivo solo puede consultar las programaciones de este equipo.

# Row menu action to stop future automatic runs.
schedules-pause = Pausar programación

# Row menu action to allow automatic runs again.
schedules-resume = Reanudar programación

# Row menu action to request one run outside the cadence.
schedules-run-now = Ejecutar ahora

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = Eliminar programación

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = Eliminar comprobación periódica

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = Requiere una versión más reciente de la aplicación

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = Última ejecución: { $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = Próxima ejecución: { $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }: este equipo ha alcanzado el máximo de { NUMBER($count) } programaciones creadas por usuarios.

# Cadence label for once per minute.
schedules-every-minute = Cada minuto

# Cadence label for once on each hour boundary.
schedules-every-hour = Cada hora

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = Al minuto { $minute } de cada hora

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } a las { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = Cada { $duration }

# Cadence label for an elapsed interval of one day.
schedules-every-day = Cada día

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { $count ->
    [one] { NUMBER($count) } día
   *[other] { NUMBER($count) } días
    }

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { $count ->
    [one] { NUMBER($count) } hora
   *[other] { NUMBER($count) } horas
    }

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { $count ->
    [one] { NUMBER($count) } minuto
   *[other] { NUMBER($count) } minutos
    }

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { $count ->
    [one] { NUMBER($count) } segundo
   *[other] { NUMBER($count) } segundos
    }

# Day group in a fixed-time cron description.
schedules-daily = A diario

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = Días laborables

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = Fines de semana

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = Lunes

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = Martes

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = Miércoles

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = Jueves

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = Viernes

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = Sábados

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = Domingos

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = programaciones tareas programadas automatización recurrente

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = Cada minuto

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = Cada hora

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = A diario a las 9:00

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = Días laborables a las 9:00

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = Lunes a las 9:00

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = Usa un nombre corto en una línea, sin caracteres de control.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = Escribe una instrucción de hasta { NUMBER($maximum, useGrouping: "false") } bytes en UTF-8, sin caracteres de control salvo tabulaciones y saltos de línea.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = Escribe un entero entre 1 y { NUMBER($maximum, useGrouping: "false") } o deja el campo vacío para permitir ejecuciones ilimitadas.

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = El equipo devolvió una vista previa distinta o incompleta. No se muestran horas de ejecución.

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = Este equipo no puede mostrar una vista previa de la regla. Puedes guardarla sin vista previa.

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = Nueva programación

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = Editar programación

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = Crear programación

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = Guardar cambios

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = Nombre

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = Instrucción

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = Equipo anfitrión

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = Proyecto

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = Modelo

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = Razonamiento

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = Modo

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = Archivar al terminar

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = Máximo de ejecuciones

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = Opcional

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = ¿Qué debe hacer el agente en cada ejecución?

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = Sin límite

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = Frecuencia

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = Zona horaria

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = Selecciona un proyecto

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = Seleccionar modelo

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = Elige una zona horaria

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = Cron personalizado

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = Buscar proyectos…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = Buscar modelos…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = Buscar opciones de razonamiento…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = Buscar modos…
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = Buscar zonas horarias…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = No se encontraron proyectos
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = No se encontraron modelos
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = No se encontraron opciones de razonamiento
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = No se encontraron modos
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = No se encontraron zonas horarias
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = No hay opciones que coincidan
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = Cargando
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = Reintentar
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = Reintentando…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = Ningún modelo coincide con tu búsqueda

# Schedule form control or status.
schedules-form-zone-invalid = Escribe una zona horaria IANA, por ejemplo Asia/Seoul.

# Schedule form control or status.
schedules-form-cron-invalid = Escribe una expresión cron válida de cinco campos.

# Schedule form control or status.
schedules-form-ownership = Las próximas ejecuciones actuarán con la identidad de quien guarde estos cambios.

# Schedule form control or status.
schedules-form-default-model = Modelo predeterminado

# Schedule form control or status.
schedules-form-default-choice = Predeterminado

# Schedule form control or status.
schedules-form-saving = Guardando...

# Schedule form control or status.
schedules-form-script = Expresión cron

# Schedule form control or status.
schedules-form-no-machine = Conéctate a un equipo para crear una programación.

# Accessible name of the row that opens the editor.
schedules-form-edit-row = Editar programación { $title }

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · Próxima ejecución: { DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · El equipo no ofrece vista previa

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = Comprobación periódica
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = Ver comprobación periódica { $title }
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = Destino
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = Cerrar
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = Para cambiar la frecuencia de la comprobación se necesita un nodo más reciente.

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = Editar comprobación periódica
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = Editar comprobación periódica { $title }
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = Ver ejecuciones

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = Historial de ejecuciones · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = Aún no hay ejecuciones

# Close the read-only history dialog; short.
schedules-history-close = Cerrar

# Explicit history reload; short.
schedules-history-refresh = Actualizar

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = Abrir chat

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = Ejecución { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = La ejecución anterior sigue activa.

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = La instrucción anterior sigue en cola.

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = El chat se detuvo y no se reinició automáticamente.

# Typed missed slots; $count numeric from node.
schedules-history-missed = { NUMBER($count, useGrouping: "false") ->
    [one] Se omitió { NUMBER($count, useGrouping: "false") } ejecución programada mientras el equipo no estaba disponible.
   *[other] Se omitieron { NUMBER($count, useGrouping: "false") } ejecuciones programadas mientras el equipo no estaba disponible.
    }

# Forward-compatible reason in run history.
schedules-history-reason-unknown = Actualiza la aplicación para ver el motivo de esta ejecución.

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = El equipo rechazó los datos de entrada de la ejecución.

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = No se aceptó la credencial usada en esta ejecución.

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = La identidad que creó la programación no tenía permiso para ejecutarla.

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = La ejecución usó un protocolo incompatible.

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = No se encontró un recurso necesario para esta ejecución.

# Historical Conflict.
schedules-history-run-conflict = Otra operación impidió iniciar la ejecución.

# Historical Unsupported.
schedules-history-run-unsupported = El equipo no admitía una operación necesaria para esta ejecución.

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = El agente requerido no estaba instalado.

# Historical `SpawnFailed`.
schedules-history-run-spawn = No se pudo iniciar el agente.

# Historical Unavailable.
schedules-history-run-unavailable = Un servicio necesario para la ejecución no estaba disponible.

# Historical Internal; no private diagnostic.
schedules-history-run-internal = El equipo no pudo completar la ejecución.

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = Historial de ejecuciones

# Visible session identifier from a run outcome.
schedules-history-session = Sesión { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = Preparando
# Status of the scheduled session's active first turn.
schedules-history-running = En curso
# Status of a run waiting for a permission answer.
schedules-history-waiting = Esperando permiso
# Status of a first turn that ended normally.
schedules-history-finished = Completada
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = Instrucción enviada
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = Incorporada al turno
# Status of a prompt still in the existing session's queue.
schedules-history-queued = En cola
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = Omitida
# Status of a failed run, turn, or session.
schedules-history-failed = Fallida
# Status of a turn stopped by a person.
schedules-history-cancelled = Cancelada
# Status of a turn that reached a token or request limit.
schedules-history-limited = Límite alcanzado
# Status of a turn that the provider refused.
schedules-history-refused = Rechazada
# Status of a session that exited before its turn completed.
schedules-history-session-ended = Sesión terminada
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = Interrumpida
# Status for a run outcome this client does not recognize.
schedules-history-unknown = Resultado desconocido

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = Detalles de la ejecución { NUMBER($number, useGrouping: "false") }

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = Volver a las ejecuciones

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = La ejecución { NUMBER($number, useGrouping: "false") } ya no está en el historial disponible.

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = Prevista para { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = Ejecución programada

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = Ejecución de recuperación · { NUMBER($count, useGrouping: "false") } sin ejecutar

# A person or device asked for this run.
schedules-history-trigger-manual = Ejecución solicitada manualmente

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = Motivo de ejecución desconocido

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = Resultado de la ejecución
