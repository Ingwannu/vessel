## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = Nova aba
# Workspace tab or pane control; keep short.
layout-new-agent = Novo agente
# Workspace tab or pane control; keep short.
layout-files = Arquivos
# Workspace tab or pane control; keep short.
layout-changes = Alterações
# Workspace tab or pane control; keep short.
layout-close = Fechar
# Workspace tab or pane control; keep short.
layout-close-pane = Fechar painel
# Workspace tab or pane control; keep short.
layout-close-others = Fechar outras abas
# Workspace tab or pane control; keep short.
layout-close-left = Fechar à esquerda
# Workspace tab or pane control; keep short.
layout-close-right = Fechar à direita
# Workspace tab or pane control; keep short.
layout-split-right = Dividir painel à direita
# Workspace tab or pane control; keep short.
layout-split-down = Dividir painel abaixo
# Workspace tab or pane control; keep short.
layout-copy-id = Copiar ID
# Workspace tab or pane control; keep short.
layout-copy-path = Copiar caminho
# Workspace tab or pane control; keep short.
layout-rename = Renomear
# Workspace tab or pane control; keep short.
layout-reload = Recarregar agente
# Workspace tab or pane control; keep short.
layout-tabs = Abas
# Workspace tab or pane control; keep short.
layout-menu = Ações da aba
# Workspace tab or pane control; keep short.
layout-maximize = Maximizar painel
# Workspace tab or pane control; keep short.
layout-restore = Restaurar painel
# Workspace tab or pane control; keep short.
layout-promote = Abrir como aba
# Workspace tab or pane control; keep short.
layout-unavailable = Não foi possível restaurar a disposição do espaço de trabalho.
# Workspace tab or pane control; keep short.
layout-modified = Salve ou descarte as mudanças no arquivo antes de fechá-lo.
# Workspace tab or pane control; keep short.
layout-refused = Esta ação de disposição não está disponível.

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = Este painel está indisponível nesta máquina anfitriã.

# Tab rename modal label or failure; retain user input.
layout-rename-field = Título
# Tab rename modal label or failure; retain user input.
layout-rename-save = Renomear
# Tab rename modal label or failure; retain user input.
layout-cancel = Cancelar
# Tab rename modal label or failure; retain user input.
layout-rename-busy = Renomeando…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = Conecte-se à máquina anfitriã antes de renomear.
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = A máquina anfitriã não confirmou a alteração do nome. Confira o título atual antes de tentar novamente.
# Tab rename modal label or failure; retain user input.
layout-rename-queue = A fila de solicitações está ocupada. Tente novamente.
# Tab rename modal label or failure; retain user input.
layout-rename-failed = A máquina anfitriã recusou a alteração do nome. O título informado foi mantido.
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = A máquina anfitriã retornou um resultado inesperado ao renomear.
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = A identidade da máquina anfitriã mudou. Reabra a sessão original antes de renomear.
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = Mais ações
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = Agente
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = Terminal
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = Diferenças
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = Navegador
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = Solicitação de pull
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = Alternar abas ({ $count } abertas)
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = Abas do workspace
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = Novo terminal
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = Ações do workspace
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = Copiar caminho do workspace
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = Copiar ID do agente
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = Fechar abas acima
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = Fechar abas abaixo
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = Abrir menu de { $label }
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = Abrir painel lateral
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = Fechar painel lateral
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = Renomear agente
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = Copiar comando de retomada
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = Copiar ID do terminal
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = Copiar caminho do arquivo
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = Copiado: { $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = ID do agente
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = ID do terminal
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = Caminho do arquivo
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = comando de retomada
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = Caminho do workspace
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = ID de retomada indisponível
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = Comando de retomada indisponível
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = Recarregar agente
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = Recarregue o agente para atualizar skills, MCPs ou status de login.
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = Recarregando agente...
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = Agente recarregado
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = Falha ao recarregar agente
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = Host não está conectado
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = O nome é obrigatório
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = Salvando...
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = Não foi possível salvar
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = Perfis de terminal
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = Editar perfis

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = Renomear workspace
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = Redefinir para o padrão
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = Nome do espaço de trabalho
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = Nome do espaço de trabalho salvo.
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = A máquina anfitriã não confirmou a alteração do nome do espaço de trabalho.
