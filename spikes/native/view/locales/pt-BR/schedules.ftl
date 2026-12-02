## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = Todas as máquinas

# Active filter empty title; centred, short.
schedules-empty-active = Nenhuma tarefa agendada ativa

# Ended filter empty title; centred, short.
schedules-empty-ended = Nenhuma tarefa agendada encerrada

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = Nenhuma tarefa agendada em outro estado

# Active empty description below the calendar-clock glyph.
schedules-empty-description = As tarefas agendadas executam agentes em intervalos regulares.

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = Não foi possível carregar as tarefas agendadas

# Ghost load-error retry and safe host retry action; short.
schedules-retry = Tentar novamente

# Cancel schedule deletion; short.
schedules-cancel = Cancelar

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = Pausando…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = Retomando…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = Iniciando…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = Excluindo…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = Conversa sem título

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = Detalhes da conversa indisponíveis

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = Detalhes do projeto indisponíveis

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = Detalhes da árvore de trabalho indisponíveis

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = Pasta padrão do agente

# History clause when the node reports no past run; short.
schedules-never-run = Nunca executada

# List unavailable because the peer has no schedule method.
schedules-failed-older = Atualize esta máquina para usar tarefas agendadas.

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = Não foi possível acessar a máquina. Confira a conexão e tente novamente.

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = Outras solicitações de agendamento ainda estão em andamento. Tente novamente em instantes.

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = A máquina retornou uma resposta inesperada. Atualize antes de tentar novamente.

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = Reabra o aplicativo para enviar outras solicitações de agendamento.

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = Este dispositivo não pode ver as tarefas agendadas da máquina.

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = A máquina não pôde aceitar esta tarefa agendada. Atualize a lista e confira suas configurações.

# Device credential no longer accepted.
schedules-failed-unauthorized = Emparelhe este dispositivo com a máquina novamente.

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = Atualize o aplicativo e esta máquina para que eles possam se conectar.

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = A tarefa agendada ou seu destino não está mais disponível. Atualize a lista.

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = A tarefa mudou ou não pode ser executada no estado atual. Atualize a lista.

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = Esta máquina não pode realizar essa ação de agendamento.

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = Instale na máquina o agente da tarefa antes de executá-la.

# Node could not start the scheduled agent.
schedules-failed-spawn = A máquina não pôde iniciar o agente. Confira sua instalação e pasta.

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = A máquina está ocupada ou sendo desligada. Tente novamente em instantes.

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = A máquina não conseguiu concluir a solicitação. Atualize antes de tentar novamente.

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = Não é possível exibir alguns detalhes da tarefa. Atualize o aplicativo e tente novamente.

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = agora mesmo

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = há { NUMBER($count, useGrouping: "false") } min

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = há { NUMBER($count, useGrouping: "false") } h

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = há { NUMBER($count, useGrouping: "false") } d

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { NUMBER($day, useGrouping: "false") } de { formats-month }

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = Criação: { $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = em breve

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = em { NUMBER($count, useGrouping: "false") } min

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = em { NUMBER($count, useGrouping: "false") } h

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = em { NUMBER($count, useGrouping: "false") } d

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = Excluir “{ $title }”? Esta ação não pode ser desfeita.

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = Excluir

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = Não foi possível confirmar a ação. Ela pode ter sido concluída. Confira o estado atual antes de tentar novamente.

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = Nenhuma máquina correspondente

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = Ações da tarefa agendada

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = Ações da verificação periódica

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = As tarefas agendadas estão indisponíveis nesta versão para navegador.

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = Filtrar por máquina

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = Este recurso de agendamento está indisponível nesta versão.

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = A conexão com esta máquina mudou. Atualize antes de tentar novamente.

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = A máquina não respondeu a tempo. Confira a conexão e tente novamente.

# Runnable bucket label and active status badge.
schedules-active = Ativa

# Filter for schedules that have finished.
schedules-ended = Encerrada

# A newer node reported a status this app does not recognize.
schedules-unknown = Desconhecido

# Status badge for an explicitly paused schedule.
schedules-paused = Pausada

# Status badge when a schedule has used its run allowance.
schedules-finished = Concluída

# Status badge when the schedule reached its expiry time.
schedules-expired = Expirada

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = Quem a criou não tem mais acesso

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = Destino indisponível

# Row notice when the paired device cannot change the schedule.
schedules-read-only = Este dispositivo só pode consultar as tarefas agendadas da máquina.

# Row menu action to stop future automatic runs.
schedules-pause = Pausar tarefa agendada

# Row menu action to allow automatic runs again.
schedules-resume = Retomar tarefa agendada

# Row menu action to request one run outside the cadence.
schedules-run-now = Executar agora

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = Excluir tarefa agendada

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = Excluir verificação periódica

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = Requer uma versão mais recente do aplicativo

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = Última execução: { $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = Próxima execução: { $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host }: a máquina já possui o máximo de { NUMBER($count) } tarefas agendadas por pessoas.

# Cadence label for once per minute.
schedules-every-minute = A cada minuto

# Cadence label for once on each hour boundary.
schedules-every-hour = A cada hora

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = No minuto { $minute } de cada hora

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } às { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = A cada { $duration }

# Cadence label for an elapsed interval of one day.
schedules-every-day = Todos os dias

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { $count ->
    [one] { NUMBER($count) } dia
   *[other] { NUMBER($count) } dias
    }

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { $count ->
    [one] { NUMBER($count) } hora
   *[other] { NUMBER($count) } horas
    }

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { $count ->
    [one] { NUMBER($count) } minuto
   *[other] { NUMBER($count) } minutos
    }

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { $count ->
    [one] { NUMBER($count) } segundo
   *[other] { NUMBER($count) } segundos
    }

# Day group in a fixed-time cron description.
schedules-daily = Diariamente

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = Dias úteis

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = Fins de semana

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = Segundas-feiras

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = Terças-feiras

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = Quartas-feiras

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = Quintas-feiras

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = Sextas-feiras

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = Sábados

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = Domingos

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = agendamentos tarefas agendadas automação recorrente

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = A cada minuto

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = A cada hora

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = Todos os dias às 9h

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = Dias úteis às 9h

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = Segundas-feiras às 9h

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = Use um nome curto, em uma linha, sem caracteres de controle.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = Digite uma instrução de até { NUMBER($maximum, useGrouping: "false") } bytes em UTF-8, sem caracteres de controle além de tabulações e quebras de linha.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = Digite um número inteiro de 1 a { NUMBER($maximum, useGrouping: "false") } ou deixe vazio para permitir execuções ilimitadas.

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = A máquina retornou uma prévia diferente ou incompleta. Nenhum horário de execução é exibido.

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = A máquina não consegue visualizar esta regra. Você pode salvá-la sem prévia.

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = Nova tarefa agendada

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = Editar tarefa agendada

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = Criar tarefa agendada

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = Salvar alterações

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = Nome

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = Instrução

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = Máquina anfitriã

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = Projeto

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = Modelo

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = Raciocínio

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = Modo

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = Arquivar ao terminar

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = Máximo de execuções

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = Opcional

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = O que o agente deve fazer em cada execução?

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = Sem limite

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = Frequência

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = Fuso horário

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = Selecione um projeto

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = Selecionar modelo

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = Escolha um fuso horário

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = Cron personalizado

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = Pesquisar projetos…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = Pesquisar modelos…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = Pesquisar opções de raciocínio…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = Buscar modos...
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = Pesquisar fusos horários…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = Nenhum projeto encontrado
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = Nenhum modelo encontrado
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = Nenhuma opção de raciocínio encontrada
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = Nenhum modo encontrado
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = Nenhum fuso horário encontrado
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = Nenhuma opção correspondente
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = Carregando
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = Tentar novamente
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = Tentando novamente…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = Nenhum modelo corresponde à sua busca

# Schedule form control or status.
schedules-form-zone-invalid = Digite um fuso horário IANA, como Asia/Seoul.

# Schedule form control or status.
schedules-form-cron-invalid = Digite uma expressão cron válida de cinco campos.

# Schedule form control or status.
schedules-form-ownership = As próximas execuções usarão a identidade de quem salvar estas alterações.

# Schedule form control or status.
schedules-form-default-model = Modelo padrão

# Schedule form control or status.
schedules-form-default-choice = Padrão

# Schedule form control or status.
schedules-form-saving = Salvando...

# Schedule form control or status.
schedules-form-script = Expressão cron

# Schedule form control or status.
schedules-form-no-machine = Conecte-se a uma máquina para criar uma tarefa agendada.

# Accessible name of the row that opens the editor.
schedules-form-edit-row = Editar tarefa agendada { $title }

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · Próxima execução: { DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · Prévia indisponível nesta máquina

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = Batimento
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = Ver verificação periódica { $title }
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = Destino
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = Fechar
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = Mudar a frequência da verificação exige um nó mais recente.

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = Editar verificação periódica
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = Editar verificação periódica { $title }
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = Ver execuções

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = Histórico de execuções · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = Ainda não há execuções

# Close the read-only history dialog; short.
schedules-history-close = Fechar

# Explicit history reload; short.
schedules-history-refresh = Atualizar

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = Abrir conversa

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = Execução { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = A execução anterior ainda está ativa.

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = A instrução anterior ainda está na fila.

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = A conversa foi interrompida e não reiniciou automaticamente.

# Typed missed slots; $count numeric from node.
schedules-history-missed = { NUMBER($count, useGrouping: "false") ->
    [one] { NUMBER($count, useGrouping: "false") } execução agendada não ocorreu enquanto a máquina estava indisponível.
   *[other] { NUMBER($count, useGrouping: "false") } execuções agendadas não ocorreram enquanto a máquina estava indisponível.
    }

# Forward-compatible reason in run history.
schedules-history-reason-unknown = Atualize o aplicativo para ler o motivo desta execução.

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = A máquina rejeitou os dados de entrada da execução.

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = A credencial usada nesta execução não foi aceita.

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = A identidade que criou a tarefa agendada não tinha permissão para executá-la.

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = A execução usou um protocolo incompatível.

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = Um recurso necessário à execução não foi encontrado.

# Historical Conflict.
schedules-history-run-conflict = Outra operação impediu o início da execução.

# Historical Unsupported.
schedules-history-run-unsupported = A máquina não oferecia uma operação necessária à execução.

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = O agente necessário não estava instalado.

# Historical `SpawnFailed`.
schedules-history-run-spawn = Não foi possível iniciar o agente.

# Historical Unavailable.
schedules-history-run-unavailable = Um serviço necessário à execução estava indisponível.

# Historical Internal; no private diagnostic.
schedules-history-run-internal = A máquina não conseguiu concluir a execução.

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = Histórico de execuções

# Visible session identifier from a run outcome.
schedules-history-session = Sessão { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = Preparando
# Status of the scheduled session's active first turn.
schedules-history-running = Em execução
# Status of a run waiting for a permission answer.
schedules-history-waiting = Aguardando permissão
# Status of a first turn that ended normally.
schedules-history-finished = Concluída
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = Instrução enviada
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = Adicionada ao turno
# Status of a prompt still in the existing session's queue.
schedules-history-queued = Na fila
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = Ignorado
# Status of a failed run, turn, or session.
schedules-history-failed = Falhou
# Status of a turn stopped by a person.
schedules-history-cancelled = Cancelado
# Status of a turn that reached a token or request limit.
schedules-history-limited = Limite atingido
# Status of a turn that the provider refused.
schedules-history-refused = Recusada
# Status of a session that exited before its turn completed.
schedules-history-session-ended = Sessão encerrada
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = Interrompida
# Status for a run outcome this client does not recognize.
schedules-history-unknown = Resultado desconhecido

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = Detalhes da execução { NUMBER($number, useGrouping: "false") }

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = Voltar às execuções

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = A execução { NUMBER($number, useGrouping: "false") } não está mais no histórico disponível.

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = Prevista para { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = Execução agendada

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = Execução de recuperação · { NUMBER($count, useGrouping: "false") } agendamentos perdidos

# A person or device asked for this run.
schedules-history-trigger-manual = Execução solicitada manualmente

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = Motivo da execução desconhecido

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = Resultado da execução
