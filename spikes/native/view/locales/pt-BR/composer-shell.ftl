## Composer shell, fullscreen and command menus. Reference: Paseo composer/input
## and agentAutocomplete. Keep button labels short; error sentences are complete.

# Expand control on a compact multi-line composer.
composer-shell-fullscreen = Tela cheia
# Collapse control in the fullscreen editor.
composer-shell-exit-fullscreen = Sair da tela cheia
# Accessible name of the ordinary chat editor.
composer-shell-chat-input = Enviar mensagem ao agente...
# Accessible name when the same editor becomes terminal input.
composer-shell-terminal-input = Entrada do terminal
# Built-in /exit description in autocomplete.
composer-shell-client-exit = Arquivar o agente atual
# Built-in /clear description in autocomplete.
composer-shell-client-clear = Arquivar este agente e iniciar um novo rascunho
# Draft menu before a workspace has been chosen.
composer-shell-choose-project = Escolha um projeto para ver os comandos
# Draft menu before a provider/model has been chosen.
composer-shell-choose-model = Selecione um modelo para ver os comandos
# Pending provider command discovery.
composer-shell-commands-loading = Carregando comandos...
# A failed discovery, before retry. No provider stderr is embedded here.
composer-shell-commands-failed = Não foi possível carregar os comandos
# Composer whose owning create flow preserves and locks its draft while submitting.
composer-shell-submit-locked = Enviando…
# Editor retained in a view-only context.
composer-shell-read-only = Esta conversa é somente para leitura.
# File/image link lookup did not find a target in the authorized workspace.
composer-shell-link-not-found = Nenhum arquivo correspondente foi encontrado neste espaço de trabalho.
# A file target belongs outside every root the Files area may open.
composer-shell-link-outside = O arquivo está fora das pastas disponíveis do espaço de trabalho.
# A provider error retains a typed reason for retranslation. $reason chooses
# a complete sentence and never contains a node error or an untrusted path.
composer-shell-command-problem = { $reason ->
    [unsupported] Este provedor não oferece um catálogo de comandos.
    [version] Atualize o Vessel neste dispositivo e na máquina para carregar os comandos.
    [access] Este dispositivo não tem permissão para carregar os comandos.
    [disconnected] Conecte-se a esta máquina para ver os comandos.
    [invalid] Não foi possível usar as configurações do rascunho para carregar os comandos.
   *[unavailable] Não foi possível carregar os comandos. Tente novamente.
    }

# Heading above the composer for a new conversation.
composer-shell-draft-welcome = Em que você quer trabalhar?

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-test = Corrija um teste que falha neste projeto

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-structure = Explique como este projeto está organizado

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-plan = Planeje a próxima etapa deste recurso

# Example instruction shown as a placeholder, never sent automatically.
composer-shell-draft-example-bug = Encontre e corrija um erro neste projeto

# Name of the machine’s home folder in the location picker.
composer-shell-draft-home = Pasta pessoal

# Empty new-session composer. $key is the displayed keyboard chord that starts a session.
composer-shell-draft-placeholder = O que o agente deve fazer? ({ $key } para começar)

# Empty existing-session composer. $key is the displayed keyboard chord that sends a message.
composer-shell-session-placeholder = Peça algo ao agente… ({ $key } para enviar)
