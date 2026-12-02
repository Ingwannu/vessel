## Updates in the title bar, About and the updated-on-start banner.
## About follows Paseo settings.about, desktop.updates.status and desktop.daemon.logs.
## Title-bar wording keeps the existing Zed-inspired labels. Values are data,
## and every dynamic message is formatted before a frame is drawn.

# Title bar while checking for a build. Keep short.
update-checking = Buscando actualizaciones…

# Title-bar action once a build is ready. Keep short.
update-restart = Reiniciar para actualizar

# Title-bar status when an attempt fails. Keep short.
update-failed = Falló la actualización

# Title-bar retry action. Keep short.
update-try-again = Inténtalo de nuevo

# Settings page title. Keep short.
update-about = Acerca de

# About: running app's version row title. Keep short.
update-app-version = Versión de la aplicación

# About: hint below the running version's row title. Keep short.
update-this-device = Este dispositivo

# About: update status row title. Keep short.
update-app-updates = Actualizaciones de la aplicación

# About: check now action. Keep short.
update-check = Buscar actualizaciones

# About: check action while waiting. Keep short.
update-checking-short = Comprobando…

# About: install action before a newer build is ready. Keep short.
update-update = Actualizar

# About: a check is running.
update-status-checking = Buscando actualizaciones de la aplicación…

# About: the running build is the newest.
update-status-up-to-date = La aplicación está actualizada.

# About: the attempt failed; the safe explanation is shown below.
update-status-failed = No se pudo actualizar la aplicación.

# About: no check has been made this run.
update-status-idle = El estado de la actualización aún no se ha comprobado.

# About: application log row title. Keep short.
update-log-file = Archivo de registro

# About: open the log folder. Keep short.
update-open-logs = Abrir registros

# About and General: copy a folder's path. Keep short.
update-copy-path = Copiar ruta

# Frame notice after the log folder path was copied.
update-log-path-copied = Ruta de registro copiada.

# About: no log folder path is known.
update-log-unavailable = Ruta de registro no disponible

# About: open this build's release notes. Keep short.
update-whats-new = Novedades

# About: hint below the release-notes action.
update-whats-new-hint = Notas de esta versión

# Install confirmation dialog title. Keep short.
update-install-title = Instalar actualización de escritorio

# Install confirmation: this app on this computer will be replaced.
update-install-message = Vessel se actualizará en este equipo

# Install confirmation action. Keep short.
update-install-confirm = Instalar actualización

# Close install confirmation without installing. Keep short.
update-cancel = Cancelar

# About: automatic-update switch label. Keep short.
update-automatic = Actualizar automáticamente

# About: effect of disabling automatic checks.
update-automatic-note = Si lo desactivas, Vessel solo buscará una versión nueva cuando se lo pidas.

# About: the development build has no updater.
update-no-updates = Esta compilación de desarrollo no se actualiza automáticamente.

# Dismiss the updated-on-start banner. Keep short.
update-dismiss = Descartar

# Title-bar progress. $percent is a numeric percentage. Keep short.
update-downloading = Descargando actualización… { NUMBER($percent) } %

# Banner after restarting into a build. $label is its raw release label.
update-updated-to = Actualizado a { $label }

# Numbered build display. $label is the release label without v; words such as dev stay data.
update-version = v{ $label }

# About install action for a ready numbered build. $label has no v prefix. Keep short.
# $kind selects a numbered release or a build word such as dev.
update-update-to = { $kind ->
    [numbered] Actualizar a v{ $label }
   *[word] Actualizar a { $label }
    }

# About: a numbered build is downloading. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-downloading = { $kind ->
    [numbered] Actualización disponible: v{ $label }. Descargando…
   *[word] Actualización disponible: { $label }. Descargando…
    }

# About: a numbered build is ready. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-ready = { $kind ->
    [numbered] Actualización lista: v{ $label }
   *[word] Actualización lista: { $label }
    }

# Safe fallback only if message preparation itself fails; diagnostics stay in logs.
update-details-unavailable = No hay información sobre la actualización.

# Update failure recovery: check. Diagnostics stay in logs.
update-problem-check = No se pudo completar la búsqueda de actualizaciones. Inténtalo más tarde.

# Update failure recovery: feed too large. Diagnostics stay in logs.
update-problem-feed-too-large = La información de actualización es demasiado grande para esta aplicación. Inténtalo más tarde.

# Update failure recovery: feed invalid. Diagnostics stay in logs.
update-problem-feed-invalid = No se pudo leer la información de actualización. Inténtalo más tarde.

# Update failure recovery: feed unverified. Diagnostics stay in logs.
update-problem-feed-unverified = No se pudo verificar la información de actualización. La aplicación no cambió.

# Update failure recovery: feed new format. Diagnostics stay in logs.
update-problem-feed-new-format = Esta aplicación no puede leer el nuevo formato de actualización. Instala la última versión manualmente.

# Update failure recovery: no build. Diagnostics stay in logs.
update-problem-no-build = Esta actualización no ofrece una versión para este dispositivo.

# Update failure recovery: download. Diagnostics stay in logs.
update-problem-download = No se pudo descargar la actualización. Comprueba tu conexión e inténtalo de nuevo.

# Update failure recovery: download write. Diagnostics stay in logs.
update-problem-download-write = No se pudo guardar la actualización junto a la aplicación. Comprueba los permisos de escritura de la carpeta e inténtalo de nuevo.

# Update failure recovery: download integrity. Diagnostics stay in logs.
update-problem-download-integrity = No se pudo verificar la descarga y no se instaló. Inténtalo de nuevo.

# Update failure recovery: install write. Diagnostics stay in logs.
update-problem-install-write = La actualización no pudo sustituir la aplicación. Comprueba los permisos de escritura de la carpeta e inténtalo de nuevo.

# Update failure recovery: unsupported. Diagnostics stay in logs.
update-problem-unsupported = Esta compilación no puede actualizarse por sí sola. Instala la última versión manualmente.

# Update failure recovery: interrupted. Diagnostics stay in logs.
update-problem-interrupted = Se interrumpió la actualización. Inténtalo de nuevo.

# Update failure recovery: restart. Diagnostics stay in logs.
update-problem-restart = No se pudo iniciar la aplicación actualizada. Vessel sigue abierto. Intenta reiniciarlo.
