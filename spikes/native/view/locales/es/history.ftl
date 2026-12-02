## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = Importar sesión
# The sheet's first page when no machine is in context: choose one.
history-choose-host = Importar desde un equipo anfitrión
# Placeholder of the first page's search over machines.
history-search-hosts = Buscar equipos anfitriones…
# The first page when no machine matches its search.
history-no-hosts = No hay equipos anfitriones que coincidan
# Shown when no machine is connected.
history-connect-host = Conéctate a un equipo anfitrión para importar sesiones
# Placeholder of the sheet's search over the listed sessions.
history-search = Buscar sesiones...
# The line under the title when the list covers the whole machine.
history-scope-host = Sesiones en { $host }
# The line under the title when the list covers the current folder only.
history-scope-workspace = Este espacio de trabajo
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = Mostrar todo
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = Todo
# Title of the provider filter's list on a phone.
history-filter-title = Filtrar por proveedor
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = Filtrar: { $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = Actualizar sesiones
# Shown while the first sessions are read.
history-loading = Cargando sesiones recientes...
# The machine has no agent that can list its sessions.
history-no-providers = No hay proveedores importables habilitados.
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = No se pudieron cargar las sesiones de { $provider }
# The button that reads one failed agent again. Keep short.
history-retry = Reintentar
# The pressed session could not be imported.
history-failed-import = No se pudo importar la sesión seleccionada.
# The button after the list that shows more sessions. Keep short.
history-more = Cargar más
# A listed session without a title.
history-untitled = Sesión sin título
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = Sin vista previa de la instrucción
# The pressed row while its session is imported. Keep short.
history-importing = Importando…
# Empty list: nothing on the machine to import.
history-empty-recent = No hay sesiones recientes para importar.
# Empty list: the search matches nothing.
history-empty-matches = Ninguna sesión coincide con tu búsqueda.
# Empty list: every listed session is already in the app.
history-empty-imported = Todas las sesiones recientes ya están importadas.
# Empty list: the filtered agent has no sessions.
history-empty-provider = No se encontraron sesiones de { $provider }.

# Import failure: the machine is not connected.
history-offline = Conéctate a este equipo para leer su historial.
# Import failure: the request could not be sent.
history-unsent = No se envió la solicitud. Inténtalo de nuevo.
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = Actualiza el equipo anfitrión para importar sesiones.
# Import failure: no answer in time.
history-timeout = Se agotó el tiempo de espera al leer el historial. Actualízalo para reintentar.
# Import failure: the import may have happened.
history-uncertain = La importación puede haberse completado. Actualiza el historial antes de volver a intentarlo.
# Import failure: the machine refused.
history-refused = El equipo rechazó la solicitud. Actualiza el historial para reintentar.
# Import failure: not allowed on this connection.
history-forbidden = Esta conexión no tiene permiso para importar conversaciones.
# Import failure: already open elsewhere.
history-conflict = Esta conversación ya está abierta en otro lugar. Actualiza el historial para encontrarla.
# Import failure: the machine answered nonsense.
history-invalid-reply = El equipo devolvió una respuesta no válida. Actualiza el historial antes de reintentar.
# Import failure: the app ran out of request numbers.
history-exhausted = Se agotaron los identificadores de solicitudes. Vuelve a abrir la aplicación.
# Import guard when a saved machine name points to a different node.
history-identity-changed = Cambió la identidad del equipo. Actualiza el historial antes de importar.
# A finite retained-history or batch admission limit.
history-capacity = Elige una carpeta más específica o importa menos conversaciones a la vez.
