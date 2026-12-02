## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = Nouvel onglet
# Workspace tab or pane control; keep short.
layout-new-agent = Nouvel agent
# Workspace tab or pane control; keep short.
layout-files = Fichiers
# Workspace tab or pane control; keep short.
layout-changes = Modifications
# Workspace tab or pane control; keep short.
layout-close = Fermer
# Workspace tab or pane control; keep short.
layout-close-pane = Fermer le panneau
# Workspace tab or pane control; keep short.
layout-close-others = Fermer les autres onglets
# Workspace tab or pane control; keep short.
layout-close-left = Fermer les onglets à gauche
# Workspace tab or pane control; keep short.
layout-close-right = Fermer les onglets à droite
# Workspace tab or pane control; keep short.
layout-split-right = Diviser le panneau vers la droite
# Workspace tab or pane control; keep short.
layout-split-down = Diviser le panneau vers le bas
# Workspace tab or pane control; keep short.
layout-copy-id = Copier l’identifiant
# Workspace tab or pane control; keep short.
layout-copy-path = Copier le chemin
# Workspace tab or pane control; keep short.
layout-rename = Renommer
# Workspace tab or pane control; keep short.
layout-reload = Recharger l’agent
# Workspace tab or pane control; keep short.
layout-tabs = Onglets
# Workspace tab or pane control; keep short.
layout-menu = Actions de l’onglet
# Workspace tab or pane control; keep short.
layout-maximize = Agrandir le panneau
# Workspace tab or pane control; keep short.
layout-restore = Restaurer le panneau
# Workspace tab or pane control; keep short.
layout-promote = Ouvrir dans un onglet
# Workspace tab or pane control; keep short.
layout-unavailable = Impossible de restaurer la disposition de l’espace de travail.
# Workspace tab or pane control; keep short.
layout-modified = Enregistrez ou annulez les modifications du fichier avant de le fermer.
# Workspace tab or pane control; keep short.
layout-refused = Cette action de disposition est indisponible.

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = Ce panneau est indisponible sur cet hôte.

# Tab rename modal label or failure; retain user input.
layout-rename-field = Titre
# Tab rename modal label or failure; retain user input.
layout-rename-save = Renommer
# Tab rename modal label or failure; retain user input.
layout-cancel = Annuler
# Tab rename modal label or failure; retain user input.
layout-rename-busy = Changement de nom…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = Connectez-vous à cet hôte avant de changer le nom.
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = L’hôte n’a pas confirmé le changement de nom. Vérifiez le titre actuel avant de réessayer.
# Tab rename modal label or failure; retain user input.
layout-rename-queue = La file des demandes est occupée. Réessayez.
# Tab rename modal label or failure; retain user input.
layout-rename-failed = L’hôte a refusé le changement de nom. Votre titre a été conservé.
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = L’hôte a renvoyé un résultat inattendu lors du changement de nom.
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = L’identité de cet hôte a changé. Rouvrez la session d’origine avant de changer le nom.
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = Plus d’actions
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = Agent
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = Terminal
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = Différences
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = Navigateur
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = Demande de fusion
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = Changer d’onglet ({ $count } ouverts)
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = Onglets de l’espace de travail
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = Nouveau terminal
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = Actions de l’espace de travail
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = Copier le chemin de l’espace de travail
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = Copier l’ID de l’agent
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = Fermer les onglets au-dessus
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = Fermer les onglets en dessous
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = Ouvrir le menu de { $label }
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = Ouvrir la barre latérale de l’explorateur
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = Fermer la barre latérale de l’explorateur
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = Renommer l’agent
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = Copier la commande de reprise
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = Copier l’ID du terminal
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = Copier le chemin du fichier
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = Copié : { $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = ID de l’agent
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = ID du terminal
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = Chemin du fichier
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = Commande de reprise
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = Chemin de l’espace de travail
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = ID de reprise indisponible
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = Commande de reprise indisponible
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = Recharger l’agent
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = Rechargez l’agent pour mettre à jour les skills, les MCP ou l’état de connexion.
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = Rechargement de l’agent…
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = Agent rechargé
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = Impossible de recharger l’agent
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = L’hôte n’est pas connecté
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = Le nom est obligatoire
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = Enregistrement…
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = Impossible d’enregistrer
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = Profils de terminal
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = Modifier les profils

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = Renommer l’espace de travail
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = Rétablir la valeur par défaut
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = Nom de l’espace de travail
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = Le nom de l’espace de travail a été enregistré.
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = L’hôte n’a pas confirmé le changement de nom de l’espace de travail.
