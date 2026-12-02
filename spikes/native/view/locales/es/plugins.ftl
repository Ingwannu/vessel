## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = Complementos

# Warning title at the top of the page. No values.
plugins-trusted-title = Los complementos son código de confianza

# Warning text under its title. No values.
plugins-trusted-description = Se ejecutan en este equipo sin aislamiento. Instala únicamente código en el que confíes.

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = Activar complementos

# Hint under the machine-wide switch. No values.
plugins-global-hint = Interruptor general para todos los complementos configurados

# Label above the install field; keep short. No values.
plugins-source-label = Origen del complemento

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = Carpeta en este equipo, ~/… o /…

# Button that installs the field's source; keep short. No values.
plugins-install = Instalar complemento

# The install button while it installs; keep short. No values.
plugins-installing = Instalando...

# Status badge of a running plugin; keep short. No values.
plugins-status-running = en ejecución

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = Desactivado

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = falló

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = Acciones de { $id }

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }: activar

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }: desactivar

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = Recargar

# The reload row while it reloads; keep short. No values.
plugins-reloading = Recargando…

# Status and reload action for an open plugin settings document.
plugins-document-loading = Cargando configuración...

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = Guardando ajustes…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = No se pudo leer el documento de ajustes.

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = Recargar ajustes

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = Eliminar

# The remove row while it removes; keep short. No values.
plugins-removing = Eliminando...

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = Registros

# Note after an install. $id is the installation made.
plugins-installed = Se instaló { $id }

# Note after a reload.
plugins-reloaded = Se recargó { $id }

# Note after a plugin's switch was turned on.
plugins-enabled = Se activó { $id }

# Note after a plugin's switch was turned off.
plugins-disabled = Se desactivó { $id }

# Note after a removal.
plugins-removed = Se quitó { $id }

# Note after a removal was cancelled.
plugins-kept = Se conservó { $id }

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = Complementos activados

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = Complementos desactivados

# Title of the removal question.
plugins-remove-title = ¿Quitar { $id }?

# Text of the removal question. No values.
plugins-remove-message = Se quitará la configuración y se conservará la carpeta de origen.

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = Cancelar

# Warning title while the machine is not connected. No values.
plugins-offline-title = El equipo de los complementos está desconectado

# Warning text under it. No values.
plugins-offline-description = Vuelve a conectarte a este equipo para administrar sus complementos.

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = Actualiza este equipo para administrar complementos

# Shown while the list is first read. No values.
plugins-loading = Cargando complementos…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = No se pudieron cargar los complementos

# Button that reads the list again; keep short. No values.
plugins-retry = Reintentar

# Shown when nothing is installed. No values.
plugins-empty = No hay complementos configurados

# A row's source line. $path is the directory on the machine.
plugins-directory = Carpeta: { $path }

# Title of a plugin's logs dialog.
plugins-logs-title = Registros: { $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = Cargando registros…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = Actualizar

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = Actualizando…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = No se pudieron cargar los registros del complemento

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = El complemento aún no ha generado registros

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = El equipo no está conectado. Comprueba que esté encendido y que Vessel se ejecute en él.

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = Se perdió la conexión antes de recibir respuesta. Es posible que la operación se haya completado.

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = El equipo no respondió a tiempo. Es posible que la operación se haya completado.

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = Ese equipo ejecuta una versión anterior de Vessel. Actualízala para usar esta función.

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = El equipo rechazó la operación ({ $code }).

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = El equipo del complemento está desconectado.

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = Esta vista del complemento no está disponible.

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = Cerrar complemento

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = Cerrar

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = Para cambiar esto necesitas permisos de administración en { $machine }.

plugins-paseo-installations-failed = No se pudieron cargar los complementos configurados

plugins-paseo-catalog-failed = No se pudo cargar el catálogo de contribuciones del daemon

plugins-paseo-empty = No se encontraron complementos en este equipo

plugins-paseo-client-bundle = Paquete de cliente disponible en Electron

plugins-paseo-daemon-only = Complemento solo para el daemon

plugins-paseo-catalog-entry = Publicado por el daemon

plugins-paseo-back = Volver a los complementos

plugins-paseo-stdout = Salida estándar

plugins-paseo-stderr = Error estándar

plugins-paseo-enable-action = Activar

plugins-paseo-disable-action = Desactivar

plugins-paseo-changing = Cambiando el complemento…

plugins-paseo-change-refused = El daemon rechazó el cambio del complemento.

plugins-paseo-change-unconfirmed = No se pudo confirmar el cambio. Comprueba el estado actual del complemento.

plugins-paseo-native-host-agents = Agentes del host

plugins-paseo-native-workspace-sidebar = Espacios de trabajo de ejemplo

plugins-paseo-native-counter = Contador del complemento

plugins-paseo-native-list-agents = Listar agentes del host seleccionado

plugins-paseo-native-agent-count = Agentes devueltos por este host: { $count }

plugins-paseo-native-page-count = Agentes en la primera página: { $count }

plugins-paseo-native-increment = Contador RPC: { $value }

plugins-paseo-native-choose-workspace = Abre un espacio de trabajo para usar este panel del complemento.

plugins-paseo-native-request-pending = Esperando la respuesta del daemon…

plugins-paseo-native-read-failed = No se pudo completar la solicitud del complemento.

plugins-paseo-native-projects = Proyectos

plugins-paseo-native-workspaces = Espacios de trabajo

plugins-paseo-native-choose-project = Selecciona un proyecto.

plugins-paseo-native-no-projects = No hay proyectos en este host.

plugins-paseo-native-no-workspaces = No hay espacios de trabajo activos en este proyecto.

plugins-paseo-native-more = Cargar más espacios de trabajo

plugins-paseo-market-absolute-path = Introduce un directorio absoluto del host.

plugins-paseo-market-activated = Los complementos están activados en este host.

plugins-paseo-market-confirm-host = Confiar y activar complementos

plugins-paseo-market-confirm-install = Confiar e instalar

plugins-paseo-market-conflict = La configuración cambió en el host. Vuelve a cargarla antes de guardar.

plugins-paseo-market-directory = Instalar desde un directorio

plugins-paseo-market-display = Configuración de visualización

plugins-paseo-market-display-title = Título

plugins-paseo-market-electron = Abre las pantallas y la configuración del complemento en Electron.

plugins-paseo-market-empty = No hay complementos en la galería de este host.

plugins-paseo-market-failed = Falló la solicitud del complemento.

plugins-paseo-market-gallery = Galería de complementos

plugins-paseo-market-group = Agrupar por

plugins-paseo-market-group-none = Sin agrupar

plugins-paseo-market-hide-metadata = Ocultar metadatos

plugins-paseo-market-host-off = Los complementos están desactivados en este host.

plugins-paseo-market-host-trust = Al activar los complementos, todas las instalaciones activadas podrán ejecutar código de confianza en este host.

plugins-paseo-market-inspect = Inspeccionar directorio

plugins-paseo-market-installed = El host confirmó la instalación.

plugins-paseo-market-invalid-display = Introduce un título de 1 a 40 caracteres y revisa la configuración de visualización.

plugins-paseo-market-open = Abrir

plugins-paseo-market-path = Directorio absoluto del host

plugins-paseo-market-pending = Esperando la respuesta del host…

plugins-paseo-market-permission = El host denegó el permiso. Usa una conexión de administrador autorizada.

plugins-paseo-market-reload-failed = El complemento no llegó a ejecutarse. Consulta sus registros.

plugins-paseo-market-reloaded = El host volvió a cargar el complemento.

plugins-paseo-market-reviewed = Fecha de revisión del registro

plugins-paseo-market-save = Guardar configuración

plugins-paseo-market-saved = Configuración guardada.

plugins-paseo-market-show-metadata = Mostrar metadatos

plugins-paseo-market-unavailable = Este host no anuncia esta función de complementos.

plugins-paseo-market-uncertain = El host no confirmó el cambio. Vuelve a conectarte si hace falta y actualiza la lista de instalaciones antes de intentarlo de nuevo.
