## A session's pull request: the git menu's entry, the Create PR form and
## the facts. Reference: Paseo i18n/resources/{en,ko}.ts:
## workspace.git.actions (createPr, viewPr, unavailable.createPrNoCommits,
## unavailable.createPrNoForge, toasts.failedCreatePr), workspace.git.pr
## (states, sections, checksOverview) and panels.pullRequest.
## Paseo says PR in actions and pull request in panels; so does Vessel.
## $host is a forge's host name, such as github.com.

# Menu entry and the form's send button. Keep short.
pulls-create = Créer une PR
# The entry while the request runs. Keep short.
pulls-creating = Création de la PR…
# Toast after the pull request was made. Keep short.
pulls-created = PR créée
# Toast when one was already open for the branch. Keep short.
pulls-existing = Une demande de fusion était déjà ouverte pour cette branche
# Menu entry and the git row's link tooltip action. Keep short.
pulls-view = Voir la PR
# Name of the thing, on the git row's link tooltip. Keep short.
pulls-label = Demande de fusion
# Toast title when making it failed. Keep short.
pulls-failed = Impossible de créer la PR

# Why Create PR is unavailable: nothing new on the branch.
pulls-no-commits = Impossible de créer une PR : cette branche n’a pas encore de nouveau commit
# Why Create PR is unavailable: a detached HEAD.
pulls-no-branch = Impossible de créer la demande de fusion car aucune branche n’est sélectionnée
# Why Create PR is unavailable: the branch has no remote, or its remote is a
# path or a host that is not a forge (the node says the same for both).
pulls-no-remote = Impossible de créer la demande de fusion car cette branche n’a pas de dépôt distant GitHub
# Why Create PR is unavailable: the machine reads no forge at $host.
pulls-no-forge = Impossible de créer la demande pour le moment car { $host } est déconnecté
# Why Create PR is unavailable: the machine is not signed in to $host.
pulls-signed-out = Impossible de créer la demande car cette machine n’est pas connectée à { $host }. Exécutez gh auth login sur la machine.
# Why Create PR is unavailable: $host refused the machine's sign-in.
pulls-refused = Impossible de créer la demande car { $host } a refusé la connexion de cette machine
# Why Create PR is unavailable: $host's rate limit.
pulls-rate-limited = Impossible de créer la demande pour le moment car { $host } limite les requêtes. Réessayez plus tard.
# Why Create PR is unavailable: $host can't be reached.
pulls-unreachable = Impossible de créer la demande pour le moment car { $host } est injoignable
# Why Create PR is unavailable: the machine watches its maximum.
pulls-limit = Impossible de créer la demande car cette machine suit déjà le nombre maximal de demandes de fusion
# Why Create PR is unavailable: the session ended.
pulls-ended = Impossible de créer la demande car cette session est terminée
# Why Create PR is unavailable, for a reason this app does not know.
pulls-unavailable = Impossible de créer la demande pour le moment

# The form's title. Keep short.
pulls-form-title = Créer une demande de fusion
# Title field label. Keep short.
pulls-field-title = Titre
# Description field label. Keep short.
pulls-field-body = Description
# Base branch field label. Keep short.
pulls-field-base = Branche cible
# The base choice that leaves it to the machine. Keep short.
pulls-default-base = Branche par défaut
# Draft check box label. Keep short.
pulls-field-draft = Créer comme brouillon
# Close the form without sending. Keep short.
pulls-cancel = Annuler
# The title is empty.
pulls-title-blank = Saisissez un titre
# The title is too long.
pulls-title-long = Le titre doit contenir au plus 256 caractères
# The description is too long.
pulls-body-long = La description doit faire moins de 64 Ko
# The wire refused the title or description for another rule.
pulls-not-accepted = Ce titre ou cette description ne peut pas être envoyé

# Refused: an agent's branch is not on the remote.
pulls-not-pushed = Poussez cette branche avant de créer sa demande de fusion
# Refused: pushing the branch first was refused; the git reason follows.
pulls-push-refused = L’envoi de cette branche a été refusé
# Refused by the forge; its own message is shown under this.
pulls-rejected = La demande de fusion a été refusée
# Refused for a reason this app does not know.
pulls-refused-unknown = La demande de fusion n’a pas été créée

# A pull request's state, beside its icon. Keep short.
pulls-state-open = Ouverte
# A draft's state. Keep short.
pulls-state-draft = Brouillon
# A merged one's state. Keep short.
pulls-state-merged = Fusionnée
# A closed one's state. Keep short.
pulls-state-closed = Fermée
# A state this app does not know. Keep short.
pulls-state-unknown = Inconnu

# Section title. Keep short.
pulls-checks = Vérifications
# Section title. Keep short.
pulls-activity = Activité
# Checks headline: one failed.
pulls-checks-failure = Certaines vérifications ont échoué
# Checks headline: some still run.
pulls-checks-pending = Certaines vérifications ne sont pas terminées
# Checks headline: all passed.
pulls-checks-success = Toutes les vérifications ont réussi
# Checks headline: none reported.
pulls-checks-none = Aucune vérification
# Checks headline: not read yet.
pulls-checks-unknown = Les vérifications n’ont pas encore été consultées
# A count of failing checks. $count is a number.
pulls-count-failing = { NUMBER($count) } en échec
# A count of running checks. $count is a number.
pulls-count-pending = { NUMBER($count) } en cours
# A count of passed checks. $count is a number.
pulls-count-passed = { NUMBER($count) } réussies
# More failing checks than listed.
pulls-checks-more = D’autres vérifications en échec ne sont pas affichées

# Review verdict. Keep short.
pulls-approved = A approuvé
# Review verdict. Keep short.
pulls-changes-requested = Modifications demandées
# Review verdict. Keep short.
pulls-review-required = Relecture requise
# Unresolved review threads. $count is a number.
pulls-unresolved = { NUMBER($count) ->
    [one] { $count } fil non résolu
   *[other] { $count } fils non résolus
    }

# Mergeability. Keep short.
pulls-merge-ready = Prête à fusionner
# Mergeability. Keep short.
pulls-merge-conflicts = Conflits avec la branche cible
# Mergeability. Keep short.
pulls-merge-blocked = Bloquée par une règle
# Mergeability. Keep short.
pulls-merge-unstable = Certaines vérifications échouent
# Mergeability. Keep short.
pulls-merge-behind = En retard sur la branche cible
# Mergeability not computed yet. Keep short.
pulls-merge-unknown = État encore inconnu

# Open the page on the forge. $host names it. Keep short.
pulls-open-on = Ouvrir sur { $host }
# Read it from the forge now. Keep short.
pulls-refresh = Actualiser
# Empty view title.
pulls-empty-title = Aucune pull request pour l’instant
# Empty view description.
pulls-empty-description = Créez une pull request pour cette copie de travail afin d’en voir les détails ici.

# A card's checks outcome after its glyph. Keep to one word.
pulls-card-passed = réussie
# A card's checks outcome after its glyph. Keep to one word.
pulls-card-failed = en échec
# A card's checks outcome after its glyph. Keep to one or two words.
pulls-card-running = en cours

# Menu entry: merge with a squash commit. Keep short.
pulls-merge-squash = Fusionner la PR (squash)
# Menu entry: merge with a merge commit. Keep short.
pulls-merge-merge = Fusionner la PR (merge)
# Menu entry: merge by rebasing. Keep short.
pulls-merge-rebase = Fusionner la PR (rebase)
# A merge entry while the merge runs. Keep short.
pulls-merging = Fusion de la PR…
# Toast after the merge. Keep short.
pulls-merged = PR fusionnée
# Toast title when the merge failed. Keep short.
pulls-merge-failed = Impossible de fusionner la PR
# Merge refused: the session has no pull request.
pulls-merge-missing = Impossible de fusionner la PR : il n’y a pas encore de pull request
# Merge refused: the session's pull request changed. $number is its number, as text.
pulls-merge-other = Impossible de fusionner car la demande de cette session porte désormais le numéro { $number }
# Merge refused: already merged.
pulls-merge-already = Impossible de fusionner la PR : la pull request est déjà fusionnée
# Merge refused: closed.
pulls-merge-closed = Impossible de fusionner la PR : la pull request est fermée
# Merge refused: a draft.
pulls-merge-draft = Impossible de fusionner la PR : la pull request est encore un brouillon
# Merge refused: the branch moved since the person looked.
pulls-merge-moved = Impossible de fusionner car de nouveaux commits ont été ajoutés à la branche. Réessayez après l’actualisation.
# Merge refused: the forge does not say it is ready.
pulls-merge-not-ready = La fusion est indisponible tant que GitHub n’indique pas que la demande est prête
# Merge refused: the repository does not allow the method.
pulls-merge-method = Impossible de fusionner car ce dépôt n’autorise pas cette méthode
# Merge refused: the repository uses a merge queue.
pulls-merge-queue = Impossible de fusionner la PR ici : ce dépôt utilise une file d’attente de fusion
# Merge refused: the forge cannot merge exactly the commits seen with this method.
pulls-merge-pin = Impossible de fusionner car GitHub ne peut pas fusionner exactement les commits consultés avec cette méthode
# Merge refused: the machine cannot reach the forge.
pulls-merge-no-github = Impossible de fusionner la PR pour l’instant : GitHub n’est pas connecté
# Merge refused by the forge; its own message is shown under this.
pulls-merge-rejected = La fusion a été refusée
# Merge refused for a reason this app does not know.
pulls-merge-refused-unknown = La demande de fusion n’a pas été fusionnée
# Switch label in the pull request view. Keep it one line.
pulls-feedback = Envoyer à la session les échecs de vérification et les relectures
# The pull request pane (an Explorer tab). Its toolbar's button that opens the pull request on the forge. Keep short.
pulls-pane-view = Afficher
# The pane's words when the pull request could not be read.
pulls-pane-failed = Impossible d’actualiser l’état git.
# Read the pull request again after a failure. Keep short.
pulls-pane-retry = Réessayer
# A count of skipped or cancelled checks. $count is a number.
pulls-count-skipped = { NUMBER($count) } ignorées
# The checks' detail line. $parts is the counts joined with commas, such as "2 failing, 4 in progress"; $total is every check.
pulls-checks-detail = { $parts } { NUMBER($total) ->
    [one] vérification
   *[other] vérifications
    }
# A group of failing checks in the pane. $count is a number.
pulls-group-failing = { NUMBER($count) ->
    [one] { $count } vérification en échec
   *[other] { $count } vérifications en échec
    }
# A group of checks still running. $count is a number.
pulls-group-pending = { NUMBER($count) ->
    [one] { $count } vérification en cours
   *[other] { $count } vérifications en cours
    }
# A group of passed checks. $count is a number.
pulls-group-passed = { NUMBER($count) ->
    [one] { $count } vérification réussie
   *[other] { $count } vérifications réussies
    }
# A group of skipped or cancelled checks. $count is a number.
pulls-group-skipped = { NUMBER($count) ->
    [one] { $count } vérification ignorée
   *[other] { $count } vérifications ignorées
    }
# A running check's time so far. $duration is short, such as "2m" or "1m 30s".
pulls-check-running = en cours depuis { $duration }
# The pane's Activity when the pull request has none.
pulls-no-activity = Aucune activité pour le moment
# After a name in an activity card: they left a comment. Lowercase, as Paseo writes it.
pulls-verb-commented = A commenté
# After a name in an activity card: their review approved. Lowercase.
pulls-verb-approved = A approuvé
# After a name in an activity card: their review asked for changes. Lowercase.
pulls-verb-changes-requested = A demandé des modifications
# After a name in an activity card: they reviewed without a verdict. Lowercase.
pulls-verb-reviewed = A relu
# A review thread with no file, in its header.
pulls-thread-discussion = Fil de discussion
# A thread's badge: someone marked it resolved. Keep short.
pulls-thread-resolved = Résolu
# A thread's badge: the code it was about has changed since. Keep short.
pulls-thread-outdated = Obsolète
# An activity card's age: under a minute.
pulls-age-now = à l’instant
# An activity card's age in minutes. $count is a whole number. Keep short.
pulls-age-minutes = il y a { NUMBER($count) } min
# An activity card's age in hours. $count is a whole number. Keep short.
pulls-age-hours = il y a { NUMBER($count) } h
# An activity card's age in days. $count is a whole number. Keep short.
pulls-age-days = il y a { NUMBER($count) } j
# An activity card's age in months of 30 days. $count is a whole number. Keep short.
pulls-age-months = il y a { NUMBER($count) } mois
# An activity card's age in years. $count is a whole number. Keep short.
pulls-age-years = { NUMBER($count) ->
    [one] il y a { NUMBER($count) } an
   *[other] il y a { NUMBER($count) } ans
    }
# A card whose author the forge did not name.
pulls-unknown-author = inconnu
# Hand a comment, a review, a thread or a failed check's logs to the session's composer. Keep short.
pulls-add-to-chat = Ajouter à la conversation
# While a failed check's logs are read before they are added. Keep short.
pulls-adding-to-chat = Ajout…
# Hand every comment, review and open thread to the composer, each as its own item. Keep short.
pulls-add-all-to-chat = Tout ajouter à la conversation
# The name assistive technology reads for the pane's refresh icon. $forge is the forge's name, such as GitHub.
pulls-refresh-state = Actualiser l’état de Git et de { $forge }
# The refresh icon's name while it reads.
pulls-refreshing = Actualisation…
# A card menu's row that copies the comment's or review's words. Keep short.
pulls-copy = Copier
# The name of the button that opens a comment's or review's menu.
pulls-comment-actions = Actions du commentaire
# The name of the button that opens a review thread's menu.
pulls-thread-actions = Actions du fil
