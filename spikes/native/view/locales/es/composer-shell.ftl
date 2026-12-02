## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = Pantalla completa
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = Salir de pantalla completa
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = Escribir al agente…
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = Entrada de la terminal
# Built-in /exit description in autocomplete.
composer-shell-client-exit = Archivar el agente actual
# Built-in /clear description in autocomplete.
composer-shell-client-clear = Archivar este agente e iniciar un borrador nuevo
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = Elige un proyecto para ver los comandos
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = Selecciona un modelo para ver los comandos
# Pending provider command discovery.
composer-shell-commands-loading = Cargando comandos…
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = No se pudieron cargar los comandos
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = Enviando…
# Editor retained in a view-only context.
composer-shell-read-only = Esta conversación es de solo lectura.
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = No se encontró un archivo que coincida en este espacio de trabajo.
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = Este archivo está fuera de las carpetas disponibles del espacio de trabajo.
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] Este proveedor no ofrece un catálogo de comandos.
    [version] Actualiza Vessel en este dispositivo y en el equipo para cargar los comandos.
    [access] Este dispositivo no tiene permiso para cargar comandos.
    [disconnected] Conéctate a este equipo para ver los comandos.
    [invalid] No se pudieron cargar los comandos con los ajustes del borrador.
   *[unavailable] No se pudieron cargar los comandos. Inténtalo de nuevo.
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = ¿En qué quieres trabajar?

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = Corrige una prueba que falla en este proyecto

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = Explica cómo está organizado este proyecto

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = Planifica el próximo paso de esta función

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = Encuentra y corrige un error en este proyecto

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = Carpeta personal

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = ¿Qué debe hacer el agente? ({ $key } para iniciar)

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = Pídele algo al agente… ({ $key } para enviar)
