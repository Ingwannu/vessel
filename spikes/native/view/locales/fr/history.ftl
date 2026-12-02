## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = Importer une session
# The sheet's first page when no machine is in context: choose one.
history-choose-host = Importer depuis un hôte
# Placeholder of the first page's search over machines.
history-search-hosts = Rechercher des hôtes…
# The first page when no machine matches its search.
history-no-hosts = Aucun hôte correspondant
# Shown when no machine is connected.
history-connect-host = Connectez-vous à un hôte pour importer des sessions
# Placeholder of the sheet's search over the listed sessions.
history-search = Rechercher des sessions…
# The line under the title when the list covers the whole machine.
history-scope-host = Sessions sur { $host }
# The line under the title when the list covers the current folder only.
history-scope-workspace = Cet espace de travail
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = Tout afficher
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = Tous
# Title of the provider filter's list on a phone.
history-filter-title = Filtrer par fournisseur
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = Filtre : { $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = Actualiser les sessions
# Shown while the first sessions are read.
history-loading = Chargement des sessions récentes…
# The machine has no agent that can list its sessions.
history-no-providers = Aucun fournisseur importable n’est activé.
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = Impossible de charger les sessions de { $provider }
# The button that reads one failed agent again. Keep short.
history-retry = Réessayer
# The pressed session could not be imported.
history-failed-import = Impossible d’importer la session sélectionnée.
# The button after the list that shows more sessions. Keep short.
history-more = Charger plus
# A listed session without a title.
history-untitled = Session sans titre
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = Aucun aperçu du prompt
# The pressed row while its session is imported. Keep short.
history-importing = Importation…
# Empty list: nothing on the machine to import.
history-empty-recent = Aucune session récente à importer.
# Empty list: the search matches nothing.
history-empty-matches = Aucune session ne correspond à votre recherche.
# Empty list: every listed session is already in the app.
history-empty-imported = Toutes les sessions récentes sont déjà importées.
# Empty list: the filtered agent has no sessions.
history-empty-provider = Aucune session de { $provider } trouvée.

# Import failure: the machine is not connected.
history-offline = Connectez-vous à cette machine pour consulter son historique.
# Import failure: the request could not be sent.
history-unsent = La demande n’a pas été envoyée. Réessayez.
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = Mettez à jour l’hôte pour importer des sessions.
# Import failure: no answer in time.
history-timeout = Le délai de lecture de l’historique est dépassé. Actualisez pour réessayer.
# Import failure: the import may have happened.
history-uncertain = L’importation a peut-être abouti. Actualisez l’historique avant de réessayer.
# Import failure: the machine refused.
history-refused = La machine a refusé la demande. Actualisez pour réessayer.
# Import failure: not allowed on this connection.
history-forbidden = Cette connexion n’est pas autorisée à importer des conversations.
# Import failure: already open elsewhere.
history-conflict = Cette conversation est déjà ouverte ailleurs. Actualisez l’historique pour la retrouver.
# Import failure: the machine answered nonsense.
history-invalid-reply = La machine a renvoyé une réponse invalide. Actualisez avant de réessayer.
# Import failure: the app ran out of request numbers.
history-exhausted = Tous les identifiants de demandes ont été utilisés. Rouvrez l’application.
# Import guard when a saved machine name points to a different node.
history-identity-changed = L’identité de la machine a changé. Actualisez l’historique avant l’importation.
# A finite retained-history or batch admission limit.
history-capacity = Choisissez un dossier plus précis ou importez moins de conversations à la fois.
