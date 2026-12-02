## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = Nueva pestaña
# Workspace tab or pane control; keep short.
layout-new-agent = Nuevo agente
# Workspace tab or pane control; keep short.
layout-files = Archivos
# Workspace tab or pane control; keep short.
layout-changes = Cambios
# Workspace tab or pane control; keep short.
layout-close = Cerrar
# Workspace tab or pane control; keep short.
layout-close-pane = Cerrar panel
# Workspace tab or pane control; keep short.
layout-close-others = Cerrar otras pestañas
# Workspace tab or pane control; keep short.
layout-close-left = Cerrar pestañas a la izquierda
# Workspace tab or pane control; keep short.
layout-close-right = Cerrar pestañas a la derecha
# Workspace tab or pane control; keep short.
layout-split-right = Dividir panel hacia la derecha
# Workspace tab or pane control; keep short.
layout-split-down = Dividir panel hacia abajo
# Workspace tab or pane control; keep short.
layout-copy-id = Copiar ID
# Workspace tab or pane control; keep short.
layout-copy-path = Copiar ruta
# Workspace tab or pane control; keep short.
layout-rename = Cambiar nombre
# Workspace tab or pane control; keep short.
layout-reload = Recargar agente
# Workspace tab or pane control; keep short.
layout-tabs = Pestañas
# Workspace tab or pane control; keep short.
layout-menu = Acciones de la pestaña
# Workspace tab or pane control; keep short.
layout-maximize = Maximizar panel
# Workspace tab or pane control; keep short.
layout-restore = Restaurar panel
# Workspace tab or pane control; keep short.
layout-promote = Abrir como pestaña
# Workspace tab or pane control; keep short.
layout-unavailable = No se pudo restaurar la disposición del espacio de trabajo.
# Workspace tab or pane control; keep short.
layout-modified = Guarda o descarta los cambios del archivo antes de cerrarlo.
# Workspace tab or pane control; keep short.
layout-refused = Esta acción de disposición no está disponible.

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = Este panel no está disponible en el equipo anfitrión.

# Tab rename modal label or failure; retain user input.
layout-rename-field = Título
# Tab rename modal label or failure; retain user input.
layout-rename-save = Cambiar nombre
# Tab rename modal label or failure; retain user input.
layout-cancel = Cancelar
# Tab rename modal label or failure; retain user input.
layout-rename-busy = Cambiando nombre…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = Conecta el equipo anfitrión antes de cambiar el nombre.
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = El equipo anfitrión no confirmó el cambio de nombre. Comprueba el título actual antes de volver a intentarlo.
# Tab rename modal label or failure; retain user input.
layout-rename-queue = La cola de solicitudes está ocupada. Inténtalo de nuevo.
# Tab rename modal label or failure; retain user input.
layout-rename-failed = El equipo anfitrión rechazó el cambio de nombre. Se conservó el título ingresado.
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = El equipo anfitrión devolvió un resultado inesperado al cambiar el nombre.
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = Cambió la identidad del equipo anfitrión. Vuelve a abrir la sesión original antes de cambiar el nombre.
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = Más acciones
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = Agente
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = Terminal
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = Diferencias
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = Navegador
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = Solicitud de incorporación de cambios
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = Cambiar de pestaña ({ $count } abiertas)
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = Pestañas del espacio de trabajo
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = Nueva terminal
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = Acciones del espacio de trabajo
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = Copiar ruta del espacio de trabajo
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = Copiar ID del agente
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = Cerrar pestañas arriba
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = Cerrar las pestañas de abajo
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = Abrir el menú de { $label }
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = Abrir la barra lateral del explorador
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = Cerrar la barra lateral del explorador
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = Cambiar nombre del agente
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = Copiar comando de reanudación
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = Copiar ID del terminal
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = Copiar ruta del archivo
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = Se copió: { $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = ID del agente
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = ID del terminal
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = Ruta del archivo
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = Comando de reanudación
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = Ruta del espacio de trabajo
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = El ID de reanudación no está disponible
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = Comando de reanudación no disponible
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = Recargar agente
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = Recarga el agente para actualizar sus habilidades, servidores MCP o estado de inicio de sesión.
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = Recargando agente…
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = Agente recargado
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = No se pudo recargar el agente
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = El equipo anfitrión no está conectado
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = El nombre es obligatorio
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = Guardando…
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = No se puede guardar
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = Perfiles de terminal
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = Editar perfiles

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = Cambiar nombre del espacio de trabajo
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = Restablecer al valor predeterminado
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = Nombre del espacio de trabajo
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = Se guardó el nombre del espacio de trabajo.
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = El equipo anfitrión no confirmó el cambio de nombre del espacio de trabajo.
