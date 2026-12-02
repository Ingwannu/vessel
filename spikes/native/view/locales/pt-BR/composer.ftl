## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] O agente não pode fazer essa alteração agora.
    [not-offered] O agente não oferece mais essa opção. Escolha outra.
    [read-only] Este dispositivo só pode consultar a máquina e não pode alterar uma sessão.
    [gone] Esta sessão não está mais em execução na máquina.
    [unsupported] Este agente não pode mudar suas opções enquanto a sessão está em execução.
    [unavailable] Não foi possível enviar a alteração agora. Tente novamente em instantes.
   *[other] A alteração não foi aplicada. Tente novamente.
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = Não foi possível atualizar a lista. Ela pode estar desatualizada.

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = Nenhum comando encontrado

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = Os comandos do agente aparecem aqui depois que uma de suas sessões é executada.

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = Adicionar anexo
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = Adicionar imagem
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = Enviar arquivo
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = Arquivo
# A pill's second line: the session's agent takes no images.
composer-file-no-images = Este agente não aceita imagens
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = Este agente não aceita áudio
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = Arquivo grande demais para enviar
# A pill's second line: an empty file.
composer-file-empty = O arquivo está vazio
# A pill's second line: more files than one message may carry.
composer-file-too-many = Arquivos demais para uma mensagem
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = Imagens demais para uma mensagem
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = O tipo da imagem não corresponde ao nome
# A pill's second line: the file changed while it was sent.
composer-file-changed = O arquivo mudou durante o envio
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = Não foi possível ler o arquivo
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = Falha no envio. Clique para tentar novamente

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = Carregando imagem…
# Image viewer action or status; a complete label.
composer-image-failed = Não foi possível carregar a imagem
# Image viewer action or status; a complete label.
composer-image-close = Fechar imagem
# Image viewer action or status; a complete label.
composer-image-zoom-in = Aproximar
# Image viewer action or status; a complete label.
composer-image-zoom-out = Afastar
# Image viewer action or status; a complete label.
composer-image-reset = Redefinir zoom

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = Não foi possível abrir o seletor de arquivos

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = Não foi possível retomar a sessão. Seus anexos foram mantidos.

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = Carregando arquivos...

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = Nenhum arquivo encontrado

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = Não foi possível carregar os arquivos. Edite a menção para tentar novamente.

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = Elemento do navegador

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = Comentários de revisão

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = Histórico da conversa

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = Contexto da solicitação de pull

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = Problema

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = Recurso de plugin

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = Não foi possível consultar os tipos de anexo aceitos pelo agente. Clique para tentar novamente.

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = Colar imagem

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = Não há imagem na área de transferência

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = Ainda não é possível colar esse formato de imagem. Escolha uma imagem PNG, JPEG, GIF ou WebP.


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = Já há um envio de anexos pendente


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = Há anexos de contexto demais


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = Este anexo de contexto é inválido ou muito grande


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = Este anexo pertence a outro espaço de trabalho


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = Anexos de contexto estão indisponíveis no momento


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = Não foi possível salvar o anexo neste dispositivo. O arquivo original foi mantido.


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = Estes anexos preservados podem pertencer a uma mensagem enviada antes da reinicialização. O envio está bloqueado até que o estado da entrega seja confirmado.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = A mensagem não foi enviada. Os anexos preparados foram mantidos.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = Preparando anexos…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = A mensagem com anexos foi mantida porque a entrega não foi confirmada. Ela não será reenviada automaticamente.


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = Tentar reenviar esta mensagem


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = Enviando a mensagem preservada com anexos…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = Texto

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = Conversa anterior

# A sent message's review pill, its first line.
composer-sent-review = Revisão

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = Abrir anexo de revisão

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = Abrir anexo de elemento do navegador

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = Abrir anexo de contexto

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = Abrir anexo de histórico da conversa

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = { NUMBER($count) ->
    [one] { $count } comentário
   *[other] { $count } comentários
    }

# Retry the captured sent image after its download failed.
composer-image-retry = Carregar imagem novamente

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = Não foi possível preparar um anexo. A mensagem não foi enviada.

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = Editar rascunho

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = A mensagem não enviada e o rascunho atual são longos demais para serem combinados.
