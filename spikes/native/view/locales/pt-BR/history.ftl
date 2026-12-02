## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = Importar sessão
# The sheet's first page when no machine is in context: choose one.
history-choose-host = Importar de uma máquina anfitriã
# Placeholder of the first page's search over machines.
history-search-hosts = Buscar hosts...
# The first page when no machine matches its search.
history-no-hosts = Nenhuma máquina anfitriã correspondente
# Shown when no machine is connected.
history-connect-host = Conecte-se a um host para importar sessões
# Placeholder of the sheet's search over the listed sessions.
history-search = Buscar sessões...
# The line under the title when the list covers the whole machine.
history-scope-host = Sessões em { $host }
# The line under the title when the list covers the current folder only.
history-scope-workspace = Este workspace
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = Mostrar tudo
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = Tudo
# Title of the provider filter's list on a phone.
history-filter-title = Filtrar por provedor
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = Filtro: { $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = Atualizar sessões
# Shown while the first sessions are read.
history-loading = Carregando sessões recentes...
# The machine has no agent that can list its sessions.
history-no-providers = Nenhum provedor importável está ativado.
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = Não foi possível carregar as sessões de { $provider }
# The button that reads one failed agent again. Keep short.
history-retry = Tentar novamente
# The pressed session could not be imported.
history-failed-import = Não foi possível importar a sessão selecionada.
# The button after the list that shows more sessions. Keep short.
history-more = Carregar mais
# A listed session without a title.
history-untitled = Sessão sem título
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = Nenhuma prévia de prompt
# The pressed row while its session is imported. Keep short.
history-importing = Importando...
# Empty list: nothing on the machine to import.
history-empty-recent = Nenhuma sessão recente para importar.
# Empty list: the search matches nothing.
history-empty-matches = Nenhuma sessão corresponde à sua busca.
# Empty list: every listed session is already in the app.
history-empty-imported = Todas as sessões recentes já foram importadas.
# Empty list: the filtered agent has no sessions.
history-empty-provider = Nenhuma sessão de { $provider } encontrada.

# Import failure: the machine is not connected.
history-offline = Conecte-se a esta máquina para ler seu histórico.
# Import failure: the request could not be sent.
history-unsent = A solicitação não foi enviada. Tente novamente.
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = Atualize o host para importar sessões.
# Import failure: no answer in time.
history-timeout = O tempo de leitura do histórico se esgotou. Atualize para tentar novamente.
# Import failure: the import may have happened.
history-uncertain = A importação pode ter sido concluída. Atualize o histórico antes de tentar novamente.
# Import failure: the machine refused.
history-refused = A máquina recusou a solicitação. Atualize para tentar novamente.
# Import failure: not allowed on this connection.
history-forbidden = Esta conexão não tem permissão para importar conversas.
# Import failure: already open elsewhere.
history-conflict = Esta conversa já está aberta em outro local. Atualize o histórico para encontrá-la.
# Import failure: the machine answered nonsense.
history-invalid-reply = A máquina respondeu com dados inválidos. Atualize antes de tentar novamente.
# Import failure: the app ran out of request numbers.
history-exhausted = Os identificadores de solicitações se esgotaram. Reabra o aplicativo.
# Import guard when a saved machine name points to a different node.
history-identity-changed = A identidade da máquina mudou. Atualize o histórico antes de importar.
# A finite retained-history or batch admission limit.
history-capacity = Escolha uma pasta mais específica ou importe menos conversas por vez.
