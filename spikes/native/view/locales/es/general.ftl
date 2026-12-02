## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = General

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = Ancho del contenido en píxeles

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = Ancho completo

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = Restablecer ancho

# Heading over the send preference rows. Short.
general-sending = Envío

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = Atajo de envío

# Label of the default delivery-mode picker. Short.
general-default-send = Envío predeterminado

# Queue delivery-mode choice. Short.
general-queue = Poner en cola

# Steer delivery-mode choice. Short.
general-steer = Dirigir

# Interrupt delivery-mode choice. Short.
general-interrupt = Interrumpir

# Heading over local preference storage. Short.
general-kept = Almacenamiento

# Label of the preference storage row. Short.
general-preferences = Preferencias

# Status when preferences last only until this app quits. Short.
general-this-launch = Solo hasta cerrar Vessel

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = Si envías un mensaje mientras el agente trabaja, se pone en cola hasta que termine su turno. Si hay una solicitud de permiso pendiente, el mensaje interrumpe el turno.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = Si envías un mensaje mientras el agente trabaja, se incorpora al turno en curso cuando el agente lo admite. De lo contrario, interrumpe el turno e inicia el siguiente.

# Whole hint for interrupt delivery.
general-interrupt-hint = Si envías un mensaje mientras el agente trabaja, se interrumpe el turno en curso y comienza el siguiente.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    Vessel guarda las preferencias en este equipo y las carga cada vez que se abre.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = Las preferencias se conservan hasta que cierres Vessel: el equipo no ofrece un lugar donde guardarlas.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = Las preferencias se conservan hasta que cierres Vessel: no se encontró dónde guardarlas.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = Las preferencias se conservan hasta que cierres Vessel: { $path } se creó con una versión posterior de Vessel (versión { NUMBER($version, useGrouping: "false") }) y se deja intacto.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = La información sobre el almacenamiento de preferencias no está disponible.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = Ruta del archivo de preferencias

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = Las preferencias se conservan hasta que cierres Vessel: no se pudo leer { $path } ({ $problem ->
        [not-toml] el formato TOML no es válido (busca comillas o corchetes sin cerrar, o una línea sin `=`)
        [not-json] el formato JSON no es válido
        [unknown-key] hay una clave que el archivo no admite
        [duplicate-key] hay una clave repetida
        [missing-key] falta una clave obligatoria
        [wrong-token] `token` debe indicar el archivo que lo contiene, token = { "{" } file = "…" { "}" }, nunca el propio token
        [wrong-value] hay un valor de tipo incorrecto
       *[cannot-open] no se puede abrir (revisa el propietario y los permisos)
    }). Corrige o elimina el archivo y reinicia Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = Las preferencias se conservan hasta que cierres Vessel: no se pudo leer { $path } (`{ $field }` tiene un valor de tipo incorrecto). Corrige o elimina el archivo y reinicia Vessel.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = Las preferencias se conservan hasta que cierres Vessel: no se pudo leer { $path } (línea { NUMBER($line, useGrouping: "false") }, columna { NUMBER($column, useGrouping: "false") }: { $problem ->
        [not-toml] el formato TOML no es válido (busca comillas o corchetes sin cerrar, o una línea sin `=`)
        [not-json] el formato JSON no es válido
        [unknown-key] hay una clave que el archivo no admite
        [duplicate-key] hay una clave repetida
        [missing-key] falta una clave obligatoria
        [wrong-token] `token` debe indicar el archivo que lo contiene, token = { "{" } file = "…" { "}" }, nunca el propio token
        [wrong-value] hay un valor de tipo incorrecto
       *[cannot-open] no se puede abrir (revisa el propietario y los permisos)
    }). Corrige o elimina el archivo y reinicia Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = Las preferencias se conservan hasta que cierres Vessel: no se pudo leer { $path } (línea { NUMBER($line, useGrouping: "false") }, columna { NUMBER($column, useGrouping: "false") }: `{ $field }` tiene un valor de tipo incorrecto). Corrige o elimina el archivo y reinicia Vessel.

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = Configuración inicial

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = Revisa de nuevo la apariencia, los proveedores, los proyectos y el emparejamiento del teléfono.

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = Volver a mostrar la configuración

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = Reanudar configuración

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = Omitir configuración

# Wizard navigation to the previous step.
general-setup-back = Atrás

# Wizard primary action before the final step.
general-setup-continue = Continuar

# Wizard primary action on the final step, recording completion.
general-setup-finish = Finalizar

# Wizard step for choosing the visual theme.
general-setup-appearance = Apariencia

# Wizard step for connecting a Vessel host.
general-setup-machine = Equipo anfitrión

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = Empareja un equipo anfitrión de Vessel para usar sus proveedores y proyectos.

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = Emparejar un equipo

# Wizard step for reviewing the selected host's providers.
general-setup-providers = Proveedores

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = Consulta los proveedores disponibles y cómo iniciar sesión en cada uno.

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = Abrir ajustes de proveedores

# Wizard step for managing the selected host's projects.
general-setup-projects = Proyectos

# Explanation on the step that links to existing project management.
general-setup-projects-hint = Añade una carpeta de proyecto en tu equipo anfitrión o revisa los proyectos configurados.

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = Abrir ajustes de proyectos

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = Orquestación

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = Revisa las herramientas que tu equipo anfitrión ofrece a los agentes.

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = Abrir ajustes de agentes

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = Teléfono

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = Abre Dispositivos para invitar a tu teléfono a este equipo anfitrión.

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = Abrir ajustes de dispositivos

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Archivo de ajustes de Paseo

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = Valores predeterminados de la aplicación

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = Importar ajustes anteriores

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = Elige un archivo JSON de ajustes de Paseo para sustituir las preferencias de este equipo.

# Opens the confirmation and labels its destructive action.
general-restore-defaults = Restablecer valores predeterminados

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = ¿Restablecer todas las preferencias de la aplicación en este equipo? Se conservarán tus equipos anfitriones, proyectos y conversaciones.

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = Cancelar

# One of two app preference operations is still writing.
general-app-settings-saving = Guardando preferencias…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = Se guardaron las preferencias.

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = No se pudieron guardar las preferencias en este momento.

# The chooser or input file could not be opened.
general-app-settings-read-import = No se pudo leer el archivo de preferencias seleccionado.

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = Elige un archivo JSON válido de ajustes de Paseo de hasta 512 KiB.

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = No se pudo leer el archivo de preferencias actual y se dejó intacto.

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = No se pudieron escribir las preferencias. Tus ajustes anteriores siguen en uso.
