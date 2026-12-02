## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = Включить инструменты Vessel
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = Агенты смогут управлять worktree, агентами и расписаниями.
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = Добавить инструменты Vessel агентам
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = Не удалось обновить инструменты Vessel.
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = Системный промпт
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = Добавляет системную инструкцию агентам Codex
# Button that opens the system prompt editor.
host-agents-prompt-edit = Изменить
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = Добавить системный промпт
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = Чтение системной инструкции…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = Всегда отвечайте кратко.
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = Сбросить
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = Сохранить
# Status label while the selected machine processes the save.
host-agents-prompt-saving = Сохранение...
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = Введите не более 16 КиБ текста. Допустимы только табуляция и переводы строк из управляющих символов.
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = Не удалось прочитать системную инструкцию.
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = Не удалось сохранить системную инструкцию.
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = Для чтения или изменения этой настройки нужны права администратора на устройстве.

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = Подключитесь к этой машине, чтобы управлять агентами

# Title of the idle agent cleanup switch.
host-agents-idle-title = Освобождать неактивных агентов

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = Останавливает процесс агента, сохраняя разговор. Отправьте сообщение, чтобы продолжить.

    Активная работа, ожидающие уведомления и проверки безопасности провайдера предотвращают очистку.

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = Освобождает память после часа бездействия.

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { NUMBER($minutes) ->
    [one] Освобождает память через { $minutes } минуту бездействия.
    [few] Освобождает память через { $minutes } минуты бездействия.
    [many] Освобождает память через { $minutes } минут бездействия.
   *[other] Освобождает память через { $minutes } минуты бездействия.
    }

# Node is too old to change this preference.
host-agents-idle-too-old = Узел на этой машине устарел. Обновите его, чтобы менять эту настройку в приложении.

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = У этого устройства нет прав на изменение настроек машины.

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = Машина отклонила изменение. Попробуйте ещё раз.
