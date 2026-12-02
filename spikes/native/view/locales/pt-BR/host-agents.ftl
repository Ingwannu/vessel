## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = Ativar ferramentas do Vessel
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = Agentes poderão gerenciar worktrees, agentes e agendamentos
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = Adicionar as ferramentas do Vessel aos agentes
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = Não foi possível atualizar as ferramentas do Vessel.
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = Prompt do sistema
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = Adiciona uma instrução do sistema aos agentes Codex
# Button that opens the system prompt editor.
host-agents-prompt-edit = Editar
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = Acrescentar prompt do sistema
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = Lendo a instrução do sistema…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = Mantenha as respostas sempre concisas.
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = Redefinir
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = Salvar
# Status label while the selected machine processes the save.
host-agents-prompt-saving = Salvando...
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = Use até 16 KiB de texto. Evite caracteres de controle, exceto tabulações e quebras de linha.
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = Não foi possível ler a instrução do sistema.
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = Não foi possível salvar a instrução do sistema.
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = Este dispositivo precisa de acesso de administrador para ler ou alterar esta configuração.

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = Conecte-se a esta máquina para gerenciar os agentes

# Title of the idle agent cleanup switch.
host-agents-idle-title = Liberar agentes ociosos

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = Encerra o processo do agente e mantém a conversa. Envie uma mensagem para retomar.

    Trabalho ativo, notificações pendentes e verificações de segurança do provedor impedem a limpeza.

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = Libera memória após uma hora de inatividade.

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { NUMBER($minutes) ->
    [one] Libera memória após um minuto de inatividade.
   *[other] Libera memória após { $minutes } minutos de inatividade.
    }

# Node is too old to change this preference.
host-agents-idle-too-old = O nó desta máquina é antigo demais para alterar esta opção pelo aplicativo. Atualize o nó para alterá-la aqui.

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = Este dispositivo não tem permissão para alterar as configurações desta máquina.

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = A máquina não aceitou a alteração. Tente novamente.
