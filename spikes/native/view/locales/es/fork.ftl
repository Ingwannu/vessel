## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = Abrir una rama a partir de este mensaje
# Our node's one fork target. Keep short.
fork-in-new-session = Crear una rama en una nueva sesión
# Heading above a fork that never held a conversation.
fork-empty-heading = No se inició la rama
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = El agente no abrió una rama en el punto elegido. Esta sesión no se puede continuar. Elimínala e inténtalo de nuevo.
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = Este agente no puede abrir ramas de una conversación. Esta sesión no se puede continuar.
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = Eliminar
# First line of a fork; title is the origin's session title.
fork-from-title = Rama de «{ $title }»
# First line when the source's title is unknown or blank.
fork-from-other = Rama de otra sesión

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = No se puede abrir una rama en el punto seleccionado. Elige otro turno e inténtalo de nuevo.

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = Este dispositivo no tiene permiso para abrir una rama de esta conversación.

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = Actualiza Vessel en este dispositivo y en el equipo antes de abrir una rama.

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = Esta conversación ya no está disponible.

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = No se puede abrir una rama de esta conversación en este momento. Vuelve a abrirla antes de reintentar.

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = Este agente no puede abrir ramas de una conversación.

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = El agente de esta conversación no está instalado en el equipo.

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = No se pudo iniciar el agente para abrir una rama de esta conversación. Inténtalo de nuevo.

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = El equipo no puede abrir una rama de esta conversación ahora. Inténtalo más tarde.

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = No se pudo confirmar la creación de la rama. Revisa la lista de sesiones antes de reintentar.

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = La conversación de origen se eliminó.

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = Este dispositivo no tiene permiso para leer la conversación de origen.

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = Actualiza Vessel en este dispositivo y en el equipo para leer la conversación de origen.

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = El equipo no está disponible. Vuelve a abrir la sesión para reintentar la lectura de la conversación de origen.

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = No se pudo leer la conversación de origen. Vuelve a abrir la sesión para intentarlo de nuevo.

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = El agente no pudo abrir la rama. Esta sesión no se puede continuar. Elimínala e inténtalo de nuevo.
