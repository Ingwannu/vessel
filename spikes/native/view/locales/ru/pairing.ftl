## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = Вставить ссылку для сопряжения
# Paste-link dialog help, above the link input.
pairing-helper = Вставьте ссылку для сопряжения, которую вывела машина.
# Link input label. Keep short.
pairing-label = Ссылка на сопряжение
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = Храните ссылку для сопряжения как пароль. Она даёт доступ к этой машине любому, у кого она есть.
# Cancel either pairing dialog. Keep short.
pairing-cancel = Отмена
# Primary action after entering the link. Keep short.
pairing-pair = Подключить
# Primary action while the request is running. Keep short.
pairing-busy = Сопряжение...
# Confirmation dialog title. Keep short.
pairing-confirm-title = Подключиться к этой машине?
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = Машина сможет запускать код в приложении и обращаться к другим подключённым машинам. Подключайтесь только к знакомой машине.
# Confirmation's machine identity row label. Keep short.
pairing-machine = Машина
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = Отпечаток ключа
# Confirmation's relay row label. Keep short.
pairing-relay = Ретранслятор
# Primary action after confirming the machine. Keep short.
pairing-connect = Подключиться

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = Имя этой машины

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = Введите короткое, узнаваемое имя, например home-pc.

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = Это ключ. Вместо него введите короткое имя, например home-pc.

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = Это ссылка для сопряжения. Введите короткое имя или оставьте поле пустым, чтобы использовать имя машины.

# Name field error when nothing was typed.
pairing-name-empty = Введите короткое имя, например home-pc.

# Name field error for the node book naming rules.
pairing-name-invalid = Используйте буквы, цифры, «.», «_» и «-». Начните с буквы или цифры.

# Name field error when another machine already has that name.
pairing-name-taken = Другая машина уже использует это имя.

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = Сначала вставьте ссылку для сопряжения.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = Ссылка не предназначена для сопряжения. Скопируйте ссылку для сопряжения с машины и вставьте её сюда.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = Ссылка для сопряжения повреждена. Скопируйте с машины всю ссылку ещё раз.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = Не удалось прочитать ссылку для сопряжения. Создайте новую ссылку на машине и попробуйте снова.


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = Это имя больше нельзя использовать. Выберите другое и попробуйте снова.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = Не удалось сохранить машину. Убедитесь, что приложение может писать в папку настроек, создайте новую ссылку для сопряжения и попробуйте снова.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = Не удалось подключиться к машине. Убедитесь, что она запущена, создайте новую ссылку для сопряжения и попробуйте снова.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = Сопряжение недоступно в этом браузере. Выполните его в настольном приложении.

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = Не удалось отправить запрос. Попробуйте снова.

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] Сопряжено с { $name }, прямое подключение
   *[relay] Сопряжено с { $name }, подключение через ретранслятор
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = Оставьте пустым, чтобы использовать имя машины
