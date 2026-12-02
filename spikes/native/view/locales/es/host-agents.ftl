## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = Activar herramientas de Vessel
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = Los agentes podrán gestionar árboles de trabajo, agentes y programaciones.
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = Inyectar herramientas de Vessel
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = No se pudieron actualizar las herramientas de Vessel.
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = Instrucción de sistema
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = Añade una instrucción de sistema a los agentes de Codex
# Button that opens the system prompt editor.
host-agents-prompt-edit = Editar
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = Añadir instrucción de sistema
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = Leyendo la instrucción de sistema…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = Mantén siempre las respuestas breves.
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = Restablecer
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = Guardar
# Status label while the selected machine processes the save.
host-agents-prompt-saving = Guardando…
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = Usa como máximo 16 KiB de texto. Evita los caracteres de control, salvo tabulaciones y saltos de línea.
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = No se pudo leer la instrucción de sistema.
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = No se pudo guardar la instrucción de sistema.
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = Este dispositivo necesita permisos de administración para leer o cambiar este ajuste.

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = Conéctate a este equipo para gestionar los agentes

# Title of the idle agent cleanup switch.
host-agents-idle-title = Liberar agentes inactivos

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = Detiene el proceso del agente y conserva la conversación. Envía un mensaje para reanudarla.

    El trabajo activo, las notificaciones pendientes y las comprobaciones de seguridad del proveedor impiden la limpieza.

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = Libera memoria tras una hora de inactividad.

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { NUMBER($minutes) ->
    [one] Libera memoria tras un minuto de inactividad.
   *[other] Libera memoria tras { $minutes } minutos de inactividad.
    }

# Node is too old to change this preference.
host-agents-idle-too-old = El nodo de este equipo es demasiado antiguo para cambiar esta opción desde la aplicación. Actualiza el nodo para cambiarla aquí.

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = Este dispositivo no tiene permiso para cambiar la configuración de este equipo.

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = El equipo no aceptó el cambio. Inténtalo de nuevo.
