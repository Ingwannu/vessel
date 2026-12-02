## Workspace tabs and pane controls. Labels are shared by wide and compact views.
# Workspace tab or pane control; keep short.
layout-new-tab = Новая вкладка
# Workspace tab or pane control; keep short.
layout-new-agent = Новый агент
# Workspace tab or pane control; keep short.
layout-files = Файлы
# Workspace tab or pane control; keep short.
layout-changes = Изменения
# Workspace tab or pane control; keep short.
layout-close = Закрыть
# Workspace tab or pane control; keep short.
layout-close-pane = Закрыть панель
# Workspace tab or pane control; keep short.
layout-close-others = Закрыть другие вкладки
# Workspace tab or pane control; keep short.
layout-close-left = Закрыть вкладки слева
# Workspace tab or pane control; keep short.
layout-close-right = Закрыть вкладки справа
# Workspace tab or pane control; keep short.
layout-split-right = Разделить панель справа
# Workspace tab or pane control; keep short.
layout-split-down = Разделить панель вниз
# Workspace tab or pane control; keep short.
layout-copy-id = Скопировать идентификатор
# Workspace tab or pane control; keep short.
layout-copy-path = Копировать путь
# Workspace tab or pane control; keep short.
layout-rename = Переименовать
# Workspace tab or pane control; keep short.
layout-reload = Перезагрузить агента
# Workspace tab or pane control; keep short.
layout-tabs = Вкладки
# Workspace tab or pane control; keep short.
layout-menu = Действия с вкладкой
# Workspace tab or pane control; keep short.
layout-maximize = Развернуть панель
# Workspace tab or pane control; keep short.
layout-restore = Восстановить панель
# Workspace tab or pane control; keep short.
layout-promote = Открыть во вкладке
# Workspace tab or pane control; keep short.
layout-unavailable = Не удалось восстановить расположение рабочего пространства.
# Workspace tab or pane control; keep short.
layout-modified = Перед закрытием сохраните или отмените изменения файла.
# Workspace tab or pane control; keep short.
layout-refused = Это действие с расположением недоступно.

# Missing panel capability notice in a retained tab.
layout-panel-unavailable = Эта панель недоступна на данном хосте.

# Tab rename modal label or failure; retain user input.
layout-rename-field = Заголовок
# Tab rename modal label or failure; retain user input.
layout-rename-save = Переименовать
# Tab rename modal label or failure; retain user input.
layout-cancel = Отмена
# Tab rename modal label or failure; retain user input.
layout-rename-busy = Переименование…
# Tab rename modal label or failure; retain user input.
layout-rename-offline = Подключитесь к хосту перед переименованием.
# Tab rename modal label or failure; retain user input.
layout-rename-timeout = Хост не подтвердил переименование. Проверьте текущее название перед повторной попыткой.
# Tab rename modal label or failure; retain user input.
layout-rename-queue = Очередь запросов занята. Попробуйте снова.
# Tab rename modal label or failure; retain user input.
layout-rename-failed = Хост отклонил переименование. Введённое название сохранено.
# Tab rename modal label or failure; retain user input.
layout-rename-malformed = Хост вернул неожиданный результат переименования.
# Rename refusal when the captured authenticated owner no longer matches.
layout-rename-node-changed = Идентификатор хоста изменился. Откройте исходную сессию снова перед переименованием.
# The pane header's "…" menu button (Paseo's workspace.git.actions.moreActions).
layout-more-actions = Дополнительные действия
# New-tab menu item: a new agent (Paseo's workspace.tabs.fallback.agent).
layout-launch-agent = Агент
# New-tab menu item: a new terminal (Paseo's workspace.tabs.fallback.terminal).
layout-launch-terminal = Терминал
# New-tab menu item: the working diff (Paseo's panels.diff.diffLabel).
layout-launch-diff = Различия
# New-tab menu item: a browser (Paseo's workspace.tabs.fallback.browser).
layout-launch-browser = Браузер
# New-tab menu item: the workspace's pull request (Paseo's panels.pullRequest.label).
layout-launch-pull-request = Запрос на слияние
# Compact header: the tab switcher's accessible name (Paseo's workspace.tabs.switcher.trigger).
layout-switch-tabs = Переключить вкладку (открыто: { $count })
# Compact header: the tab switcher sheet's title (Paseo's workspace.tabs.switcher.title).
layout-workspace-tabs = Вкладки рабочего пространства
# Tab switcher footer: a new terminal tab (Paseo's workspace.header.actions.newTerminal).
layout-new-terminal = Новый терминал
# Compact header: the workspace "…" menu (Paseo's workspace.header.actions.workspaceActions).
layout-workspace-actions = Действия с рабочим пространством
# Workspace actions: copy the session's folder (Paseo's workspace.header.actions.copyPath).
layout-copy-workspace-path = Скопировать путь к рабочему пространству
# Tab switcher row menu: copy the agent's id (Paseo's workspace.tabs.menu.copyAgentId).
layout-copy-agent-id = Скопировать идентификатор агента
# Tab switcher row menu: close the tabs listed above this one (Paseo's closeAbove).
layout-close-above = Закрыть вкладки выше
# Tab switcher row menu: close the tabs listed below this one (Paseo's closeBelow).
layout-close-below = Закрыть вкладки ниже
# Tab switcher row: the accessible name of its "…" (Paseo's workspace.tabs.menu.openFor).
layout-tab-menu-for = Открыть меню { $label }
# Compact header: the code panel toggle while the panel is closed (Paseo's explorerSidebar.open).
layout-explorer-open = Открыть боковую панель
# Compact header: the code panel toggle while the panel is open (Paseo's explorerSidebar.close).
layout-explorer-close = Закрыть боковую панель
# Rename dialog title for a session (Paseo's workspace.tabs.menu.renameAgent).
layout-rename-agent = Переименовать агента
# Tab menu: copy the command that resumes the agent in its own CLI (Paseo's workspace.tabs.menu.copyResumeCommand).
layout-copy-resume-command = Копировать команду продолжения
# Tab menu: copy the terminal's id (Paseo's workspace.tabs.menu.copyTerminalId).
layout-copy-terminal-id = Скопировать идентификатор терминала
# Tab menu: copy the file's path (Paseo's workspace.tabs.menu.copyFilePath).
layout-copy-file-path = Скопировать путь к файлу
# The copied toast (Paseo's common.states.copiedLabel); $label is a copied-* label here or another area's (sessions, general, diagnostics).
layout-copied = Скопировано: { $label }
# The copied-toast label for an agent's id (Paseo's workspace.tabs.toasts.agentIdCopiedLabel).
layout-copied-agent-id = ID агента
# The copied-toast label for a terminal's id (Paseo's terminalIdCopiedLabel).
layout-copied-terminal-id = Идентификатор терминала
# The copied-toast label for a file's path (Paseo's filePathCopiedLabel).
layout-copied-file-path = Путь к файлу
# The copied-toast label for a resume command, lower case after "Copied" (Paseo's resumeCommandCopiedLabel).
layout-copied-resume-command = команда продолжения
# The copied-toast label for the workspace's path (Paseo's workspace.header.toasts.workspacePathCopiedLabel).
layout-copied-workspace-path = Путь к рабочему пространству
# Toast: the agent has not named its own session yet (Paseo's workspace.tabs.toasts.resumeIdUnavailable).
layout-resume-id-unavailable = ID возобновления недоступен
# Toast: the agent's CLI has no known resume command (Paseo's resumeCommandUnavailable).
layout-resume-command-unavailable = Команда возобновления недоступна
# Tab menu: start the agent again on its conversation, picking up skills, MCPs and login (Paseo's workspace.tabs.menu.reloadAgent).
layout-reload-agent = Перезагрузить агента
# Tab menu: Reload agent's tooltip (Paseo's workspace.tabs.menu.reloadAgentTooltip).
layout-reload-agent-tooltip = Перезагрузите агента, чтобы обновить навыки, MCP или статус входа.
# Toast while the host reloads the agent, until its answer (Paseo's workspace.tabs.toasts.reloadingAgent).
layout-reloading-agent = Перезагрузка агента...
# Toast: the agent was reloaded (Paseo's workspace.tabs.toasts.reloadedAgent).
layout-reloaded-agent = Агент перезагружен
# Toast: the reload failed and the host gave no words (Paseo's workspace.tabs.toasts.failedToReloadAgent).
layout-failed-to-reload-agent = Не удалось перезагрузить агента
# Toast: Reload agent pressed while the session's host is not connected (Paseo's workspace.terminal.hostDisconnected).
layout-host-disconnected = Хост не подключён
# Rename dialog: the title is empty (Paseo's common.errors.nameRequired).
layout-name-required = Укажите название
# Rename dialog: Rename's label while the rename waits for the host (Paseo's renameModal.saving).
layout-rename-saving = Сохранение...
# Rename dialog: a rename failed without the host's words (Paseo's common.errors.unableToSave).
layout-unable-to-save = Не удалось сохранить
# New tab panel: the terminal profiles group's label (Paseo's
# workspace.tabs.actions.terminalProfilesMenu).
layout-terminal-profiles = Профили терминала
# New tab panel: the terminal profiles group's pencil, its accessible name
# (Paseo's workspace.tabs.actions.editTerminalProfiles).
layout-edit-profiles = Изменить профили

# Workspace actions menu item and title of the workspace display-name dialog.
layout-rename-workspace = Переименовать рабочее пространство
# Button in the rename dialog that clears the custom name and restores the default.
layout-reset-workspace-name = Восстановить значение по умолчанию
# Placeholder for the workspace display-name input in the rename dialog.
layout-workspace-name-field = Название рабочего пространства
# Success toast after the host confirms a workspace rename or reset.
layout-workspace-name-saved = Название рабочего пространства сохранено.
# Inline error when the host has not confirmed the rename or reset. The input stays editable.
layout-workspace-name-unconfirmed = Хост не подтвердил изменение названия рабочего пространства.
