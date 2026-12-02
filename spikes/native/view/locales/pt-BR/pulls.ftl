## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = Criar PR
# The entry while the request runs. Keep short.
pulls-creating = Criando PR...
# Toast after the pull request was made. Keep short.
pulls-created = PR criada
# Toast when one was already open for the branch. Keep short.
pulls-existing = Já havia uma solicitação de pull aberta para este ramo
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = Ver PR
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = Solicitação de pull
# Toast title when making it failed. Keep short.
pulls-failed = Falha ao criar PR

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = Criar PR não está disponível porque esta branch ainda não tem commits novos
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = Não é possível criar a solicitação porque nenhum ramo está selecionado
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = Não é possível criar a solicitação porque o ramo não tem um repositório remoto no GitHub
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = Não é possível criar a solicitação agora porque { $host } está desconectado
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = Não é possível criar a solicitação porque esta máquina não está autenticada em { $host }. Execute gh auth login na máquina.
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = Não é possível criar a solicitação porque { $host } recusou a autenticação da máquina
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = Não é possível criar a solicitação agora porque { $host } está limitando as solicitações. Tente novamente mais tarde.
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = Não é possível criar a solicitação agora porque { $host } está inacessível
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = Não é possível criar a solicitação porque esta máquina já acompanha o número máximo de solicitações de pull
# Why Create PR is unavailable: the session ended.
pulls-ended = Não é possível criar a solicitação porque esta sessão terminou
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = Não é possível criar a solicitação agora

# The form's title. Keep short.
pulls-form-title = Criar solicitação de pull
# Title field label. Keep short.
pulls-field-title = Título
# Description field label. Keep short.
pulls-field-body = Descrição
# Base branch field label. Keep short.
pulls-field-base = Ramo base
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = Ramo padrão
# Draft check box label. Keep short.
pulls-field-draft = Criar como rascunho
# Close the form without sending. Keep short.
pulls-cancel = Cancelar
# The title is empty.
pulls-title-blank = Digite um título
# The title is too long.
pulls-title-long = Use um título de até 256 caracteres
# The description is too long.
pulls-body-long = A descrição precisa ter menos de 64 KB
# The wire refused the title or description for another rule.
pulls-not-accepted = Não é possível enviar este título ou descrição

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = Envie este ramo antes de abrir uma solicitação para ele
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = O envio deste ramo foi recusado
# Refused by the forge; its own message is shown under this.
pulls-rejected = A solicitação de pull foi recusada
# Refused for a reason this app does not know.
pulls-refused-unknown = A solicitação de pull não foi criada

# A pull request's state, beside its icon. Keep short.
pulls-state-open = Aberta
# A draft's state. Keep short.
pulls-state-draft = Rascunho
# A merged one's state. Keep short.
pulls-state-merged = Mergeada
# A closed one's state. Keep short.
pulls-state-closed = Fechada
# A state this app does not know. Keep short.
pulls-state-unknown = Desconhecido

# Section title. Keep short.
pulls-checks = Verificações
# Section title. Keep short.
pulls-activity = Atividade
# Checks headline: one failed.
pulls-checks-failure = Algumas verificações não foram bem-sucedidas
# Checks headline: some still run.
pulls-checks-pending = Algumas verificações ainda não terminaram
# Checks headline: all passed.
pulls-checks-success = Todas as verificações foram aprovadas
# Checks headline: none reported.
pulls-checks-none = Nenhuma verificação
# Checks headline: not read yet.
pulls-checks-unknown = As verificações ainda não foram consultadas
# A count of failing checks. $count is a number.
pulls-count-failing = { NUMBER($count) } com falha
# A count of running checks. $count is a number.
pulls-count-pending = { NUMBER($count) } em andamento
# A count of passed checks. $count is a number.
pulls-count-passed = { NUMBER($count) } bem-sucedidas
# More failing checks than listed.
pulls-checks-more = Há outras verificações com falha que não são exibidas

# Review verdict. Keep short.
pulls-approved = Aprovou
# Review verdict. Keep short.
pulls-changes-requested = Alterações solicitadas
# Review verdict. Keep short.
pulls-review-required = Revisão obrigatória
# Unresolved review threads. $count is a number.
pulls-unresolved = { NUMBER($count) ->
    [one] { $count } discussão não resolvida
   *[other] { $count } discussões não resolvidas
    }

# Mergeability. Keep short.
pulls-merge-ready = Pronta para mesclar
# Mergeability. Keep short.
pulls-merge-conflicts = Conflitos com o ramo base
# Mergeability. Keep short.
pulls-merge-blocked = Bloqueada por uma regra
# Mergeability. Keep short.
pulls-merge-unstable = Há verificações com falha
# Mergeability. Keep short.
pulls-merge-behind = Atrás do ramo base
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = Estado ainda desconhecido

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = Abrir em { $host }
# Read it from the forge now. Keep short.
pulls-refresh = Atualizar
# Empty view title.
pulls-empty-title = Ainda não há pull request
# Empty view description.
pulls-empty-description = Crie um pull request para este checkout para ver os detalhes aqui.

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = bem-sucedida
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = com falha
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = em andamento

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = Merge
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = Merge
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = Merge
# A merge entry while the merge runs. Keep short.
pulls-merging = Fazendo merge da PR...
# Toast after the merge. Keep short.
pulls-merged = PR mergeada
# Toast title when the merge failed. Keep short.
pulls-merge-failed = Falha ao fazer merge da PR
# Merge refused: the session has no pull request.
pulls-merge-missing = Merge da PR não está disponível porque ainda não há uma pull request
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = Não é possível mesclar porque a solicitação desta sessão agora é a #{ $number }
# Merge refused: already merged.
pulls-merge-already = Merge da PR não está disponível porque a pull request já foi mergeada
# Merge refused: closed.
pulls-merge-closed = Merge da PR não está disponível porque a pull request está fechada
# Merge refused: a draft.
pulls-merge-draft = Merge da PR não está disponível porque a pull request ainda é um rascunho
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = O ramo recebeu novos commits desde a última consulta. Tente mesclar novamente após atualizar.
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = A mesclagem fica indisponível até o GitHub informar que a solicitação está pronta
# Merge refused: the repository does not allow the method.
pulls-merge-method = Não é possível mesclar porque o repositório não permite esse método
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = Merge da PR não está disponível aqui porque este repositório usa uma merge queue
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = Não é possível mesclar porque o GitHub não consegue mesclar exatamente os commits revisados com esse método
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = Merge da PR não está disponível agora porque o GitHub não está conectado
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = A mesclagem foi recusada
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = A solicitação de pull não foi mesclada
# Switch label in the pull request view. Keep it one line.
pulls-feedback = Enviar as verificações com falha e as revisões para a sessão
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = Ver
# The pane's words when the pull request could not be read.
pulls-pane-failed = Falha ao atualizar estado do git.
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = Tentar novamente
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = { NUMBER($count) } ignoradas
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = { $parts } { NUMBER($total) ->
    [one] verificação
   *[other] verificações
    }
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = { NUMBER($count) ->
    [one] { $count } verificação com falha
   *[other] { $count } verificações com falha
    }
# A group of checks still running. $count is a number.
pulls-group-pending = { NUMBER($count) ->
    [one] { $count } verificação em andamento
   *[other] { $count } verificações em andamento
    }
# A group of passed checks. $count is a number.
pulls-group-passed = { NUMBER($count) ->
    [one] { $count } verificação bem-sucedida
   *[other] { $count } verificações bem-sucedidas
    }
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = { NUMBER($count) ->
    [one] { $count } verificação ignorada
   *[other] { $count } verificações ignoradas
    }
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = em andamento há { $duration }
# The pane's Activity when the pull request has none.
pulls-no-activity = Nenhuma atividade ainda
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = Comentou
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = Aprovou
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = Solicitou alterações
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = Revisou
# A review thread with no file, in its header.
pulls-thread-discussion = Tópico de discussão
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = Resolvido
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = Desatualizado
# An activity card's age: under a minute.
pulls-age-now = agora mesmo
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = há { NUMBER($count) } min
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = há { NUMBER($count) } h
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = há { NUMBER($count) } d
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = { NUMBER($count) ->
    [one] há { NUMBER($count) } mês
   *[other] há { NUMBER($count) } meses
    }
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = { NUMBER($count) ->
    [one] há { NUMBER($count) } ano
   *[other] há { NUMBER($count) } anos
    }
# A card whose author the forge did not name.
pulls-unknown-author = Desconhecido
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = Adicionar ao chat
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = Adicionando…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = Adicionar tudo ao chat
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = Atualizar o estado do Git e de { $forge }
# The refresh icon's name while it reads.
pulls-refreshing = Atualizando…
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = Copiar
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = Ações do comentário
# The name of the button that opens a review thread's menu.
pulls-thread-actions = Ações da conversa
