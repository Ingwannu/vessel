## Settings › Terminals: a machine's terminal profiles (ADR 0117), after
## Paseo's settings.host.terminalProfiles strings, "machine" where Paseo says
## "host". Short labels are buttons.

# The section's title (Paseo's sectionTitle).
terminal-profiles-title = Perfis de terminal

# The one card while the machine is not connected (Paseo's unavailable).
terminal-profiles-unavailable = Conecte-se a esta máquina para gerenciar perfis de terminal

# The one card while the machine's node predates terminal profiles; Paseo shows nothing then.
terminal-profiles-too-old = O nó desta máquina é antigo demais para oferecer perfis de terminal. Atualize-o para gerenciá-los aqui.

# The card when the list has no rows (Paseo's emptyState).
terminal-profiles-empty = Nenhum perfil ainda. Adicione um para abrir terminais com um comando específico.

# The section heading's plus button, its accessible name (Paseo's addProfileTitle). Keep short.
terminal-profiles-add = Adicionar perfil de terminal

# A row's Move up button, its accessible name (Paseo's moveUp). Keep short.
terminal-profiles-move-up = Mover para cima

# A row's Move down button, its accessible name (Paseo's moveDown). Keep short.
terminal-profiles-move-down = Mover para baixo

# A row's Edit button, its accessible name (Paseo's editProfile). Keep short.
terminal-profiles-edit = Editar perfil

# A row's Remove button, its accessible name, and the remove confirmation's destructive button (Paseo's remove). Keep short.
terminal-profiles-remove = Remover

# The edit dialog's title when it adds a row (Paseo's addProfileTitle).
terminal-profiles-add-title = Adicionar perfil de terminal

# The edit dialog's title when it changes a row (Paseo's editProfileTitle).
terminal-profiles-edit-title = Editar perfil de terminal

# The edit dialog's Name field label (Paseo's nameLabel). Keep short.
terminal-profiles-name-label = Nome

# The edit dialog's Command field label (Paseo's commandLabel). Keep short.
terminal-profiles-command-label = Comando

# The edit dialog's Arguments field label (Paseo's argsLabel). Keep short.
terminal-profiles-args-label = Argumentos

# The Name field's placeholder (Paseo's namePlaceholder): a product name, not translated.
terminal-profiles-name-placeholder = Claude Code

# The Command field's placeholder (Paseo's commandPlaceholder): a program's name, not translated.
terminal-profiles-command-placeholder = claude

# The Arguments field's placeholder (Paseo's argsPlaceholder): a program's option, not translated.
terminal-profiles-args-placeholder = --dangerously-skip-permissions

# Under the Arguments field (Paseo's argsHint).
terminal-profiles-args-hint = Argumentos separados por espaço passados para o comando

# Under an empty Name field after Save (Paseo's nameRequired).
terminal-profiles-name-required = O nome é obrigatório

# Under an empty Command field after Save (Paseo's commandRequired).
terminal-profiles-command-required = O comando é obrigatório

# The edit dialog's Save button (Paseo's save). Keep short.
terminal-profiles-save = Salvar

# The Save button's words while the save waits for the machine (Paseo's saving). Keep short.
terminal-profiles-saving = Salvando...

# The dialogs' Cancel button (Paseo's common.actions.cancel). Keep short.
terminal-profiles-cancel = Cancelar

# The remove confirmation's title (Paseo's removeConfirmTitle).
terminal-profiles-remove-title = Remover perfil?

# The remove confirmation's message (Paseo's removeConfirmMessage); $name is the profile's name.
terminal-profiles-remove-message = Remover “{ $name }”?

# Over the list when a move or removal was not kept (Paseo's common.errors.unableToSave).
terminal-profiles-unable-to-save = Não foi possível salvar

# Why a change was not kept: this device may read the machine's settings but not change them.
terminal-profiles-forbidden = Este dispositivo não pode alterar as configurações desta máquina.

# Why a change was not kept: the machine refused it or did not answer.
terminal-profiles-refused = A máquina não aceitou a alteração. Tente novamente.

# Why a draft cannot be kept: a field, or the command with its arguments, is longer than a profile may be.
terminal-profiles-too-long = Este perfil é longo demais para salvar.

# Why a draft cannot be kept: a field holds a character a profile may not have (a control character).
terminal-profiles-character = Este perfil contém um caractere não permitido.

# Why a draft cannot be kept: the machine already keeps the most profiles it may.
terminal-profiles-too-many = A máquina já atingiu o limite de perfis.

# Title and assistive label of the selected machine's hook policy switch.
terminal-profiles-hooks-title = Ativar ganchos dos agentes de terminal

# Explains the notifications and that enabling the switch edits agent config files.
terminal-profiles-hooks-hint = Receba o estado e as notificações dos agentes de terminal. Isso instala ganchos nos arquivos de configuração dos agentes.

# Failure shown after the machine cannot read or save the hook policy.
terminal-profiles-hooks-refused = Não foi possível ler ou alterar os ganchos dos agentes de terminal.

# Retry button after the hook policy could not be read.
terminal-profiles-hooks-retry = Tentar novamente
