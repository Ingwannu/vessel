## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = 粘贴配对链接
# Paste-link dialog help, above the link input.
pairing-helper = 请粘贴机器上显示的配对链接。
# Link input label. Keep short.
pairing-label = 配对链接
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = 请像对待密码一样保管配对链接。持有链接的人可以访问此机器。
# Cancel either pairing dialog. Keep short.
pairing-cancel = 取消
# Primary action after entering the link. Keep short.
pairing-pair = 配对
# Primary action while the request is running. Keep short.
pairing-busy = 正在配对...
# Confirmation dialog title. Keep short.
pairing-confirm-title = 连接到这台机器？
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = 此机器可以在应用中执行代码并访问其他已连接的机器。请只连接你认识的机器。
# Confirmation's machine identity row label. Keep short.
pairing-machine = 机器
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = 密钥指纹
# Confirmation's relay row label. Keep short.
pairing-relay = 中继
# Primary action after confirming the machine. Keep short.
pairing-connect = 连接

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = 此机器的名称

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = 请输入易于识别的简短名称，例如 home-pc。

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = 你输入的是密钥。请改为输入简短名称，例如 home-pc。

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = 你输入的是配对链接。请输入简短名称，或留空以使用机器原有的名称。

# Name field error when nothing was typed.
pairing-name-empty = 请输入简短名称，例如 home-pc。

# Name field error for the node book naming rules.
pairing-name-invalid = 请使用字母、数字、“.”、“_”和“-”，并以字母或数字开头。

# Name field error when another machine already has that name.
pairing-name-taken = 已有另一台机器使用此名称。

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = 请先粘贴配对链接。

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = 此链接不用于配对。请从机器复制配对链接并粘贴到这里。

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = 配对链接已损坏。请从机器重新复制完整链接。

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = 无法读取配对链接。请在机器上创建新链接后重试。


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = 此名称已无法使用。请选择其他名称后重试。

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = 无法保存机器。请确认应用可写入配置文件夹，然后创建新配对链接并重试。

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = 无法连接机器。请确认机器正在运行，然后创建新配对链接并重试。

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = 此浏览器不支持配对。请使用桌面应用为此机器配对。

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = 无法发送。请重试。

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] 已与 { $name } 配对，并直接连接
   *[relay] 已与 { $name } 配对，并通过中继连接
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = 留空以使用机器原有的名称
