## New session/workspace creation, shown inline while the draft is pending.
# Provisioning progress. Keep the whole sentence together.
creation-preparing-workspace = Preparando o espaço de trabalho…
# Agent or shell registration progress.
creation-creating-resource = Iniciando a sessão…
# Registration succeeded; first-message delivery is a separate stage.
creation-sending-first-message = Enviando a primeira mensagem…
# No command was sent; retry is safe.
creation-queue-full = Ainda não foi possível enviar. Tente novamente quando o aplicativo estiver pronto.
# The node has no required creation capability.
creation-unsupported = Esta máquina ainda não permite criar sessões dessa forma.
# No side effect was sent to an offline node.
creation-offline = Conecte-se à máquina selecionada e tente novamente.
# An explicit node refusal; raw diagnostics are not interpolated here.
creation-refused = A máquina recusou esta etapa. Seu rascunho foi mantido.
# Side effect may have committed; never invite blind resubmission.
creation-outcome-unknown = A conexão terminou antes de confirmar o resultado. Verifique a sessão existente antes de iniciar outra.

# Registration is retained after a known first-message refusal.
creation-registered-retry = A sessão foi criada. Tente enviar a primeira mensagem nessa sessão.
# Retries delivery to the already-created session.
creation-retry-first-message = Reenviar primeira mensagem

# Workspace launch and primary action; empty Chat creates only a workspace.
creation-create-workspace = Criar workspace

# Launch target: a chat, or only a workspace when there is no payload.
creation-launch-chat = Conversa

# Launch target: the node configured shell, distinct from a stored profile.
creation-launch-shell = Terminal em branco
