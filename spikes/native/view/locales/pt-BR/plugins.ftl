## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = Plugins

# Warning title at the top of the page. No values.
plugins-trusted-title = Plugins exigem confiança

# Warning text under its title. No values.
plugins-trusted-description = Eles são executados nesta máquina sem isolamento. Instale apenas código em que você confia.

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = Ativar plugins

# Hint under the machine-wide switch. No values.
plugins-global-hint = Controle geral de todos os plugins configurados

# Label above the install field; keep short. No values.
plugins-source-label = Origem do plugin

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = Pasta nesta máquina, ~/… ou /…

# Button that installs the field's source; keep short. No values.
plugins-install = Instalar plugin

# The install button while it installs; keep short. No values.
plugins-installing = Instalando...

# Status badge of a running plugin; keep short. No values.
plugins-status-running = em execução

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = Desativado

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = falhou

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = Ações de { $id }

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }: ativar

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }: desativar

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = Recarregar

# The reload row while it reloads; keep short. No values.
plugins-reloading = Recarregando…

# Status and reload action for an open plugin settings document.
plugins-document-loading = Carregando configurações...

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = Salvando configurações…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = Não foi possível ler o documento de configurações.

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = Recarregar configurações

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = Remover

# The remove row while it removes; keep short. No values.
plugins-removing = Removendo...

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = Registros

# Note after an install. $id is the installation made.
plugins-installed = Plugin { $id } instalado

# Note after a reload.
plugins-reloaded = Plugin { $id } recarregado

# Note after a plugin's switch was turned on.
plugins-enabled = Plugin { $id } ativado

# Note after a plugin's switch was turned off.
plugins-disabled = Plugin { $id } desativado

# Note after a removal.
plugins-removed = Plugin { $id } removido

# Note after a removal was cancelled.
plugins-kept = Plugin { $id } mantido

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = Plugins ativados

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = Plugins desativados

# Title of the removal question.
plugins-remove-title = Remover { $id }?

# Text of the removal question. No values.
plugins-remove-message = A configuração será removida. A pasta de origem será mantida.

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = Cancelar

# Warning title while the machine is not connected. No values.
plugins-offline-title = A máquina dos plugins está desconectada

# Warning text under it. No values.
plugins-offline-description = Reconecte-se a esta máquina para gerenciar os plugins.

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = Atualize esta máquina para gerenciar plugins

# Shown while the list is first read. No values.
plugins-loading = Carregando plugins…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = Não foi possível carregar os plugins

# Button that reads the list again; keep short. No values.
plugins-retry = Tentar novamente

# Shown when nothing is installed. No values.
plugins-empty = Nenhum plugin configurado

# A row's source line. $path is the directory on the machine.
plugins-directory = Pasta: { $path }

# Title of a plugin's logs dialog.
plugins-logs-title = Registros: { $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = Carregando registros…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = Atualizar

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = Atualizando…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = Não foi possível carregar os registros do plugin

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = O plugin ainda não gerou saída

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = A máquina está desconectada. Confira se ela está ligada e se o Vessel está em execução.

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = A conexão caiu antes da resposta. A operação pode ter sido concluída.

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = A máquina não respondeu a tempo. A operação pode ter sido concluída.

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = Esta máquina usa uma versão mais antiga do Vessel. Atualize-a para usar o recurso.

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = A máquina recusou a operação ({ $code }).

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = A máquina do plugin está desconectada.

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = Esta tela do plugin está indisponível.

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = Fechar plugin

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = Fechar

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = Você precisa de acesso de administrador em { $machine } para mudar essa configuração.

plugins-paseo-installations-failed = Não foi possível carregar os plugins configurados

plugins-paseo-catalog-failed = Não foi possível carregar o catálogo de contribuições do daemon

plugins-paseo-empty = Nenhum plugin encontrado neste host

plugins-paseo-client-bundle = Pacote de cliente disponível no Electron

plugins-paseo-daemon-only = Plugin exclusivo do daemon

plugins-paseo-catalog-entry = Publicado pelo daemon

plugins-paseo-back = Voltar aos plugins

plugins-paseo-stdout = Saída padrão

plugins-paseo-stderr = Erro padrão

plugins-paseo-enable-action = Ativar

plugins-paseo-disable-action = Desativar

plugins-paseo-changing = Alterando o plugin…

plugins-paseo-change-refused = O daemon recusou a alteração do plugin.

plugins-paseo-change-unconfirmed = Não foi possível confirmar a alteração. Verifique o estado atual do plugin.

plugins-paseo-native-host-agents = Agentes do host

plugins-paseo-native-workspace-sidebar = Espaços de trabalho de exemplo

plugins-paseo-native-counter = Contador do plugin

plugins-paseo-native-list-agents = Listar agentes do host selecionado

plugins-paseo-native-agent-count = Agentes retornados por este host: { $count }

plugins-paseo-native-page-count = Agentes na primeira página: { $count }

plugins-paseo-native-increment = Contador RPC: { $value }

plugins-paseo-native-choose-workspace = Abra um espaço de trabalho para usar este painel do plugin.

plugins-paseo-native-request-pending = Aguardando a resposta do daemon…

plugins-paseo-native-read-failed = Não foi possível concluir a solicitação do plugin.

plugins-paseo-native-projects = Projetos

plugins-paseo-native-workspaces = Espaços de trabalho

plugins-paseo-native-choose-project = Selecione um projeto.

plugins-paseo-native-no-projects = Não há projetos neste host.

plugins-paseo-native-no-workspaces = Não há espaços de trabalho ativos neste projeto.

plugins-paseo-native-more = Carregar mais espaços de trabalho

plugins-paseo-market-absolute-path = Informe um diretório absoluto no host.

plugins-paseo-market-activated = Os plugins estão ativados neste host.

plugins-paseo-market-confirm-host = Confiar e ativar plugins

plugins-paseo-market-confirm-install = Confiar e instalar

plugins-paseo-market-conflict = As configurações mudaram no host. Recarregue-as antes de salvar novamente.

plugins-paseo-market-directory = Instalar de um diretório

plugins-paseo-market-display = Configurações de exibição

plugins-paseo-market-display-title = Título

plugins-paseo-market-electron = Abra as telas e configurações deste plugin no Electron.

plugins-paseo-market-empty = Não há plugins na galeria deste host.

plugins-paseo-market-failed = A solicitação do plugin falhou.

plugins-paseo-market-gallery = Galeria de plugins

plugins-paseo-market-group = Agrupar por

plugins-paseo-market-group-none = Sem agrupamento

plugins-paseo-market-hide-metadata = Ocultar metadados

plugins-paseo-market-host-off = Os plugins estão desativados neste host.

plugins-paseo-market-host-trust = A ativação permite que todas as instalações habilitadas executem código confiável neste host.

plugins-paseo-market-inspect = Inspecionar diretório

plugins-paseo-market-installed = O host confirmou a instalação.

plugins-paseo-market-invalid-display = Informe um título de 1 a 40 caracteres e confira as configurações de exibição.

plugins-paseo-market-open = Abrir

plugins-paseo-market-path = Diretório absoluto no host

plugins-paseo-market-pending = Aguardando a resposta do host…

plugins-paseo-market-permission = O host negou a permissão. Use uma conexão de administrador autorizada.

plugins-paseo-market-reload-failed = O plugin não entrou em execução. Confira os logs.

plugins-paseo-market-reloaded = O host recarregou o plugin.

plugins-paseo-market-reviewed = Data da revisão no registro

plugins-paseo-market-save = Salvar configurações

plugins-paseo-market-saved = Configurações salvas.

plugins-paseo-market-show-metadata = Mostrar metadados

plugins-paseo-market-unavailable = Este host não anuncia este recurso de plugins.

plugins-paseo-market-uncertain = O host não confirmou a alteração. Reconecte-se, se necessário, e atualize a lista de instalações antes de tentar novamente.
