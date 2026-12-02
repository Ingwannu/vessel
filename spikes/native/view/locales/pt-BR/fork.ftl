## Forking a conversation. Reference: Paseo's assistant-fork-menu and
## use-fork-agent. Vessel creates a session beside the source, not a draft tab.

# Turn footer tooltip. Keep short.
fork-tooltip = Bifurcar mensagem
# Our node's one fork target. Keep short.
fork-in-new-session = Ramificar em uma nova sessão
# Heading above a fork that never held a conversation.
fork-empty-heading = A ramificação não foi iniciada
# The agent ignored the chosen point; nothing can be continued here.
fork-empty-not-at-point = O agente não criou a ramificação no ponto escolhido. Não é possível continuar nesta sessão. Remova-a e tente novamente.
# The agent cannot fork; nothing can be continued here.
fork-empty-cannot-fork = Este agente não sabe ramificar conversas. Não é possível continuar nesta sessão.
# Remove an empty fork, without deleting its origin. Keep short.
fork-remove = Remover
# First line of a fork; title is the origin's session title.
fork-from-title = Ramificação de “{ $title }”
# First line when the source's title is unknown or blank.
fork-from-other = Ramificação de outra sessão

# Fork refusal recovery: Point. Diagnostic detail stays in logs.
fork-problem-point = Não é possível ramificar a conversa no ponto selecionado. Escolha outro turno e tente novamente.

# Fork refusal recovery: Access. Diagnostic detail stays in logs.
fork-problem-access = Este dispositivo não tem permissão para ramificar esta conversa.

# Fork refusal recovery: Version. Diagnostic detail stays in logs.
fork-problem-version = Atualize o Vessel neste dispositivo e na máquina antes de ramificar.

# Fork refusal recovery: Missing. Diagnostic detail stays in logs.
fork-problem-missing = Esta conversa não está mais disponível.

# Fork refusal recovery: not ready. Diagnostic detail stays in logs.
fork-problem-not-ready = Não é possível ramificar esta conversa agora. Reabra-a antes de tentar novamente.

# Fork refusal recovery: Unsupported. Diagnostic detail stays in logs.
fork-problem-unsupported = Este agente não pode ramificar conversas.

# Fork refusal recovery: missing agent. Diagnostic detail stays in logs.
fork-problem-agent-missing = O agente desta conversa não está instalado na máquina.

# Fork refusal recovery: Start. Diagnostic detail stays in logs.
fork-problem-start = Não foi possível iniciar o agente para ramificar esta conversa. Tente novamente.

# Fork refusal recovery: Unavailable. Diagnostic detail stays in logs.
fork-problem-unavailable = A máquina não pode ramificar esta conversa agora. Tente novamente mais tarde.

# Fork refusal recovery: Failed. Diagnostic detail stays in logs.
fork-failed = Não foi possível confirmar a ramificação. Confira a lista de sessões antes de tentar novamente.

# Origin read recovery: Removed. Retrying never clears the fork.
fork-origin-removed = A conversa original foi removida.

# Origin read recovery: Access. Retrying never clears the fork.
fork-origin-access = Este dispositivo não tem permissão para ler a conversa original.

# Origin read recovery: Version. Retrying never clears the fork.
fork-origin-version = Atualize o Vessel neste dispositivo e na máquina para ler a conversa original.

# Origin read recovery: Unavailable. Retrying never clears the fork.
fork-origin-unavailable = A máquina está indisponível. Reabra a sessão para tentar ler a conversa original.

# Origin read recovery: Failed. Retrying never clears the fork.
fork-origin-failed = Não foi possível ler a conversa original. Reabra a sessão para tentar novamente.

# Unknown empty-fork failure. The original diagnostic stays in session state.
fork-empty-other = O agente não conseguiu iniciar a ramificação. Não é possível continuar nesta sessão. Remova-a e tente novamente.
