## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = Основные

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = Ширина содержимого в пикселях

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = На всю ширину

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = Сбросить ширину

# Heading over the send preference rows. Short.
general-sending = Отправка

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = Сочетание клавиш для отправки

# Label of the default delivery-mode picker. Short.
general-default-send = Отправка по умолчанию

# Queue delivery-mode choice. Short.
general-queue = Поставить в очередь

# Steer delivery-mode choice. Short.
general-steer = Добавить в текущий ход

# Interrupt delivery-mode choice. Short.
general-interrupt = Прервать ход

# Heading over local preference storage. Short.
general-kept = Хранение

# Label of the preference storage row. Short.
general-preferences = Настройки

# Status when preferences last only until this app quits. Short.
general-this-launch = До закрытия Vessel

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = Сообщение, отправленное во время работы агента, ждёт завершения текущего хода. Если ожидается разрешение, сообщение сразу прерывает ход.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = Сообщение, отправленное во время работы агента, добавляется в текущий ход, если агент это поддерживает. Иначе сообщение прерывает текущий ход и начинает следующий.

# Whole hint for interrupt delivery.
general-interrupt-hint = Сообщение, отправленное во время работы агента, прерывает текущий ход и начинает следующий.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    Vessel сохраняет настройки на этом компьютере и загружает их при каждом запуске.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = Настройки сохраняются до закрытия Vessel: на этом компьютере нет места, где их можно сохранить.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = Настройки сохраняются до закрытия Vessel: не удалось определить путь для их сохранения.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = Настройки сохраняются до закрытия Vessel: файл { $path } записан более новой версией Vessel ({ NUMBER($version, useGrouping: "false") }). Файл останется без изменений.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = Информация о хранении настроек недоступна.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = Путь к файлу настроек

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = Настройки сохраняются до закрытия Vessel: не удалось прочитать { $path } ({ $problem ->
        [not-toml] неверный формат TOML. Проверьте незакрытые кавычки и скобки или строки без `=`
        [not-json] неверный формат JSON
        [unknown-key] в файле есть неподдерживаемый ключ
        [duplicate-key] ключ указан дважды
        [missing-key] отсутствует обязательный ключ
        [wrong-token] в `token` нужно указать файл, где хранится токен, в формате token = { "{" } file = "…" { "}" }, а не сам токен
        [wrong-value] неверный тип значения
       *[cannot-open] не удалось открыть файл. Проверьте его владельца и права доступа
    }). Исправьте или удалите файл, затем перезапустите Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = Настройки сохраняются до закрытия Vessel: не удалось прочитать { $path } (у значения `{ $field }` неверный тип). Исправьте или удалите файл, затем перезапустите Vessel.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = Настройки сохраняются до закрытия Vessel: не удалось прочитать { $path } (строка { NUMBER($line, useGrouping: "false") }, столбец { NUMBER($column, useGrouping: "false") }: { $problem ->
        [not-toml] неверный формат TOML. Проверьте незакрытые кавычки и скобки или строки без `=`
        [not-json] неверный формат JSON
        [unknown-key] в файле есть неподдерживаемый ключ
        [duplicate-key] ключ указан дважды
        [missing-key] отсутствует обязательный ключ
        [wrong-token] в `token` нужно указать файл, где хранится токен, в формате token = { "{" } file = "…" { "}" }, а не сам токен
        [wrong-value] неверный тип значения
       *[cannot-open] не удалось открыть файл. Проверьте его владельца и права доступа
    }). Исправьте или удалите файл, затем перезапустите Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = Настройки сохраняются до закрытия Vessel: не удалось прочитать { $path } (строка { NUMBER($line, useGrouping: "false") }, столбец { NUMBER($column, useGrouping: "false") }: у значения `{ $field }` неверный тип). Исправьте или удалите файл, затем перезапустите Vessel.

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = Первоначальная настройка

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = Снова пройти оформление, провайдеры, проекты и привязку телефона

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = Показать настройку снова

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = Продолжить настройку

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = Пропустить настройку

# Wizard navigation to the previous step.
general-setup-back = Назад

# Wizard primary action before the final step.
general-setup-continue = Продолжить

# Wizard primary action on the final step, recording completion.
general-setup-finish = Готово

# Wizard step for choosing the visual theme.
general-setup-appearance = Оформление

# Wizard step for connecting a Vessel host.
general-setup-machine = Хост

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = Подключитесь к хосту Vessel, чтобы использовать его провайдеров и проекты.

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = Подключить хост

# Wizard step for reviewing the selected host's providers.
general-setup-providers = Провайдеры

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = Посмотрите, какие провайдеры доступны и как в них войти.

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = Открыть настройки провайдеров

# Wizard step for managing the selected host's projects.
general-setup-projects = Проекты

# Explanation on the step that links to existing project management.
general-setup-projects-hint = Добавьте папку проекта на хосте или просмотрите уже настроенные проекты.

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = Открыть настройки проектов

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = Оркестрация

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = Просмотрите инструменты, которые хост предоставляет агентам.

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = Открыть настройки агентов

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = Телефон

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = Откройте «Устройства», чтобы пригласить телефон на этот хост.

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = Открыть настройки устройств

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Файл настроек Paseo

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = Настройки приложения по умолчанию

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = Импортировать прежние настройки

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = Выберите JSON-файл настроек Paseo, чтобы заменить настройки на этом компьютере.

# Opens the confirmation and labels its destructive action.
general-restore-defaults = Восстановить настройки по умолчанию

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = Восстановить все настройки приложения по умолчанию на этом компьютере? Хосты, проекты и беседы сохранятся.

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = Отмена

# One of two app preference operations is still writing.
general-app-settings-saving = Сохранение настроек…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = Настройки сохранены.

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = Сейчас не удалось сохранить настройки.

# The chooser or input file could not be opened.
general-app-settings-read-import = Не удалось прочитать выбранный файл настроек.

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = Выберите действительный JSON-файл настроек Paseo размером до 512 КиБ.

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = Не удалось прочитать текущий файл настроек. Он остался без изменений.

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = Не удалось записать настройки. Продолжают действовать прежние настройки.
