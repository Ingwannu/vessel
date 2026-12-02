## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = Colar link de pareamento
# Paste-link dialog help, above the link input.
pairing-helper = Cole o link de emparelhamento exibido pela máquina.
# Link input label. Keep short.
pairing-label = Link de pareamento
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = Trate o link de emparelhamento como uma senha. Qualquer pessoa que o tenha pode acessar a máquina.
# Cancel either pairing dialog. Keep short.
pairing-cancel = Cancelar
# Primary action after entering the link. Keep short.
pairing-pair = Parear
# Primary action while the request is running. Keep short.
pairing-busy = Pareando...
# Confirmation dialog title. Keep short.
pairing-confirm-title = Conectar a esta máquina?
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = Esta máquina poderá executar código no aplicativo e acessar suas outras máquinas conectadas. Só se conecte se você a reconhecer.
# Confirmation's machine identity row label. Keep short.
pairing-machine = Máquina
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = Impressão da chave
# Confirmation's relay row label. Keep short.
pairing-relay = Servidor de retransmissão
# Primary action after confirming the machine. Keep short.
pairing-connect = Conectar

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = Nome desta máquina

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = Use um nome curto que você reconheça, como pc-casa.

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = Esse valor é a chave. Digite um nome curto, como pc-casa.

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = Esse valor é o link de emparelhamento. Digite um nome curto ou deixe o campo vazio para usar o nome da máquina.

# Name field error when nothing was typed.
pairing-name-empty = Digite um nome curto, como pc-casa.

# Name field error for the node book naming rules.
pairing-name-invalid = Use letras, números, “.”, “_” e “-”, começando com uma letra ou um número.

# Name field error when another machine already has that name.
pairing-name-taken = Outra máquina já tem esse nome.

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = Cole um link de emparelhamento primeiro.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = Este não é um link de emparelhamento. Copie o link de emparelhamento da sua máquina e cole aqui.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = O link de emparelhamento está danificado. Copie novamente o link completo da máquina.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = Não foi possível ler o link de emparelhamento. Crie um novo na sua máquina e tente novamente.


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = Este nome não pode mais ser usado. Escolha outro e tente novamente.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = Não foi possível salvar a máquina. Confira se o aplicativo pode gravar na pasta de configuração. Depois, crie um novo link de emparelhamento e tente novamente.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = Não foi possível conectar à máquina. Confira se ela está em execução. Depois, crie um novo link de emparelhamento e tente novamente.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = O emparelhamento está indisponível neste navegador. Emparelhe a máquina pelo aplicativo para computadores.

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = Não foi possível enviar. Tente novamente.

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] Emparelhado com { $name } por conexão direta
   *[relay] Emparelhado com { $name } por um servidor de retransmissão
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = Deixe vazio para usar o nome da máquina
