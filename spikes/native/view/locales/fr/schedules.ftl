## Native schedule list and action labels.

# Machine filter choice; keep short.
schedules-all-machines = Toutes les machines

# Active filter empty title; centred, short.
schedules-empty-active = Aucune tâche planifiée active

# Ended filter empty title; centred, short.
schedules-empty-ended = Aucune tâche planifiée terminée

# Forward-compatible filter empty title; centred, short.
schedules-empty-unknown = Aucune tâche planifiée dans un autre état

# Active empty description below the calendar-clock glyph.
schedules-empty-description = Les tâches planifiées exécutent des agents à intervalles réguliers.

# Failed initial load, above its retry; no transport diagnostic.
schedules-unable = Impossible de charger les tâches planifiées

# Ghost load-error retry and safe host retry action; short.
schedules-retry = Réessayer

# Cancel schedule deletion; short.
schedules-cancel = Annuler

# Nonselectable pending menu item, replacing Pause; short.
schedules-pausing = Mise en pause…

# Nonselectable pending menu item, replacing Resume; short.
schedules-resuming = Reprise…

# Nonselectable pending menu item, replacing Run now; short.
schedules-starting = Démarrage…

# Nonselectable pending menu item, replacing Delete; short.
schedules-deleting = Suppression…

# Existing chat target whose cached title is empty; one target line.
schedules-target-chat-untitled = Conversation sans titre

# No cached target chat; never a claim it was deleted.
schedules-target-chat-unavailable = Détails de la conversation indisponibles

# Explicit project target whose cached name is unavailable.
schedules-target-project-unavailable = Détails du projet indisponibles

# Explicit worktree target whose node path is unavailable.
schedules-target-worktree-unavailable = Détails de l’arbre de travail indisponibles

# New chat using its agent default folder; no fabricated path.
schedules-target-default-folder = Dossier par défaut de l’agent

# History clause when the node reports no past run; short.
schedules-never-run = Jamais exécutée

# List unavailable because the peer has no schedule method.
schedules-failed-older = Mettez cette machine à jour pour utiliser les tâches planifiées.

# Lost connection; safe read retry only, never an automatic write retry.
schedules-failed-offline = Impossible de joindre cette machine. Vérifiez sa connexion et réessayez.

# Bounded app request pool is occupied; safe read may be retried.
schedules-failed-busy = D’autres demandes de planification sont encore en cours. Réessayez dans un instant.

# Reply identity/shape differs from the requested resource.
schedules-failed-unexpected = La machine a renvoyé une réponse inattendue. Actualisez avant de réessayer.

# Local request ids exhausted; no retry button for this failure.
schedules-failed-exhausted = Rouvrez l’application pour envoyer d’autres demandes de planification.

# Read refusal; distinct from the existing read-only mutation message.
schedules-failed-view-forbidden = Cet appareil ne peut pas consulter les tâches planifiées de cette machine.

# Node rejected the request; diagnostics stay at the link edge.
schedules-failed-invalid = La machine n’a pas pu accepter cette tâche planifiée. Actualisez la liste et vérifiez ses réglages.

# Device credential no longer accepted.
schedules-failed-unauthorized = Associez de nouveau cet appareil à la machine.

# Negotiated peer protocol cannot carry the requested operation.
schedules-failed-protocol = Mettez à jour l’application et cette machine pour qu’elles puissent communiquer.

# Node says schedule or target absent; do not guess which one.
schedules-failed-not-found = Cette tâche planifiée ou sa cible n’est plus disponible. Actualisez la liste.

# Node reports changed state; no automatic mutation retry.
schedules-failed-conflict = La tâche a changé ou ne peut pas s’exécuter dans son état actuel. Actualisez la liste.

# Node explicitly refuses this operation as unsupported.
schedules-failed-unsupported = Cette machine ne peut pas effectuer cette action de planification.

# Node could not find the scheduled agent installation.
schedules-failed-agent-missing = Installez l’agent de cette tâche sur la machine avant de la lancer.

# Node could not start the scheduled agent.
schedules-failed-spawn = La machine n’a pas pu démarrer l’agent. Vérifiez son installation et son dossier.

# Node busy/shutting down; explicit retry is possible.
schedules-failed-unavailable = La machine est occupée ou en cours d’arrêt. Réessayez dans un instant.

# Node failed internally; no raw diagnostic or hidden write retry.
schedules-failed-internal = La machine n’a pas pu terminer cette demande. Actualisez avant de réessayer.

# Typed calendar/catalog formatting failure in a row; no Display text.
schedules-display-unavailable = Certains détails ne peuvent pas être affichés. Mettez à jour l’application et réessayez.

# Elapsed time below one minute, including future timestamps; short.
schedules-age-now = à l’instant

# Floor elapsed minutes, $count numeric; short.
schedules-age-minutes = il y a { NUMBER($count, useGrouping: "false") } min

# Floor elapsed hours, $count numeric; short.
schedules-age-hours = il y a { NUMBER($count, useGrouping: "false") } h

# Floor elapsed days below one week, $count numeric; short.
schedules-age-days = il y a { NUMBER($count, useGrouping: "false") } j

# Older viewer calendar date. $month and $day are numeric date parts; global month names are shared.
schedules-age-date = { NUMBER($day, useGrouping: "false") } { formats-month }

# One complete creation clause; $age is prepared localized elapsed time/date.
schedules-created-age = Création : { $age }

# Next-run relative distance below one minute; short.
schedules-countdown-soon = bientôt

# Rounded next-run minutes, $count numeric; short.
schedules-countdown-minutes = dans { NUMBER($count, useGrouping: "false") } min

# Rounded next-run hours, $count numeric; short.
schedules-countdown-hours = dans { NUMBER($count, useGrouping: "false") } h

# Rounded next-run days, $count numeric; short.
schedules-countdown-days = dans { NUMBER($count, useGrouping: "false") } j

# Complete metadata without next run. Inputs are independently prepared cadence/creation/history phrases; translators may reorder.
schedules-metadata = { $cadence } · { $created } · { $last }

# Complete metadata with next run; $next is the prepared next-run clause.
schedules-metadata-next = { $cadence } · { $created } · { $last } · { $next }

# Multi-machine metadata prefix only. $host is its book display name, $metadata the prepared row phrases.
schedules-metadata-host = { $host } · { $metadata }

# Destructive confirmation body. $title is the displayed schedule title; keep the whole warning together.
schedules-delete-confirm = Supprimer « { $title } » ? Cette action est irréversible.

# Destructive confirmation button only; short, distinct from the existing product-specific menu label.
schedules-delete-confirm-action = Supprimer

# Lost write reply: the node might already have acted. No automatic retry, and no completed result is fabricated.
schedules-write-unconfirmed = Impossible de confirmer cette action. Elle a peut-être abouti. Vérifiez l’état actuel avant de réessayer.

# Machine selector with no match, distinct from an empty schedule filter.
schedules-search-empty = Aucune machine correspondante

# Short menu trigger tooltip; never the row status or feature title.
schedules-more = Actions de la tâche planifiée

# Accessible menu name for any schedule targeting an existing session.
schedules-more-heartbeat = Actions de la vérification périodique

# Complete partial-host error line; the reason is already localized, never a transport diagnostic.
schedules-host-error = { $host }: { $reason }

# Browser build has no node transport; no fabricated schedule data or retry.
schedules-failed-no-transport = Les tâches planifiées sont indisponibles dans cette version pour navigateur.

# `HostFilter` picker title; not searchable, as the reference, keep short.
schedules-filter-by-machine = Filtrer par machine

# Unassigned local feature: no call sent; updating the machine is not promised as a fix.
schedules-failed-not-enabled = Cette fonction de planification est indisponible dans cette version.

# Original selected physical admission retired before an operation; no retarget/retry.
schedules-failed-connection-changed = La connexion à cette machine a changé. Actualisez avant de réessayer.

# Safe read deadline; a lost write uses the existing unconfirmed whole sentence.
schedules-failed-timeout = La machine n’a pas répondu à temps. Vérifiez sa connexion et réessayez.

# Runnable bucket label and active status badge.
schedules-active = Active

# Filter for schedules that have finished.
schedules-ended = Arrêtée

# A newer node reported a status this app does not recognize.
schedules-unknown = Inconnue

# Status badge for an explicitly paused schedule.
schedules-paused = En pause

# Status badge when a schedule has used its run allowance.
schedules-finished = Terminée

# Status badge when the schedule reached its expiry time.
schedules-expired = Expirée

# Ended badge when the schedule’s credential owner no longer exists.
schedules-creator-gone = La personne qui l’a créée n’a plus accès

# Ended badge when the schedule’s destination no longer exists.
schedules-target-gone = Cible indisponible

# Row notice when the paired device cannot change the schedule.
schedules-read-only = Cet appareil peut seulement consulter les tâches planifiées de cette machine.

# Row menu action to stop future automatic runs.
schedules-pause = Mettre la tâche en pause

# Row menu action to allow automatic runs again.
schedules-resume = Reprendre la tâche

# Row menu action to request one run outside the cadence.
schedules-run-now = Exécuter maintenant

# Destructive action and confirmation title for an ordinary schedule.
schedules-delete = Supprimer la tâche planifiée

# Destructive action and confirmation title for an existing-session schedule.
schedules-delete-heartbeat = Supprimer la vérification périodique

# Fallback target or cadence label for a value from a newer protocol.
schedules-newer-value = Nécessite une application plus récente

# Row metadata about the last run. $age is a localized distance or date.
schedules-last-run-age = Dernière exécution : { $age }

# Row metadata about the next run. $countdown is a localized future distance.
schedules-next-run = Prochaine exécution : { $countdown }

# Target line naming project $name and its relative folder $dir.
schedules-project-folder = { $name } · { $dir }

# Capacity notice. $host is the machine name and $count is its numeric user-schedule quota.
schedules-list-limit = { $host } : cette machine a atteint le maximum de { NUMBER($count) } tâches planifiées par des utilisateurs.

# Cadence label for once per minute.
schedules-every-minute = Toutes les minutes

# Cadence label for once on each hour boundary.
schedules-every-hour = Toutes les heures

# Hourly cron label. $minute is a two-digit minute within each hour.
schedules-hourly-at = À la minute { $minute } de chaque heure

# Fixed-time cron label. $day is a localized day group, $time is HH:MM, and $zone is a node IANA name.
schedules-fixed-at = { $day } à { $time } { $zone }

# Elapsed cadence label. $duration is the full localized interval.
schedules-every-interval = Intervalle : { $duration }

# Cadence label for an elapsed interval of one day.
schedules-every-day = Tous les jours

# Day part of an elapsed interval. $count is numeric.
schedules-interval-days = { $count ->
    [one] { NUMBER($count) } jour
   *[other] { NUMBER($count) } jours
    }

# Hour part of an elapsed interval. $count is numeric.
schedules-interval-hours = { $count ->
    [one] { NUMBER($count) } heure
   *[other] { NUMBER($count) } heures
    }

# Minute part of an elapsed interval. $count is numeric.
schedules-interval-minutes = { $count ->
    [one] { NUMBER($count) } minute
   *[other] { NUMBER($count) } minutes
    }

# Second part of an elapsed interval. $count is numeric.
schedules-interval-seconds = { $count ->
    [one] { NUMBER($count) } seconde
   *[other] { NUMBER($count) } secondes
    }

# Day group in a fixed-time cron description.
schedules-daily = Tous les jours

# Monday through Friday in a fixed-time cron description.
schedules-weekdays = Jours ouvrés

# Saturday and Sunday in a fixed-time cron description.
schedules-weekends = Fins de semaine

# Weekly Monday recurrence in a fixed-time cron description.
schedules-monday = Le lundi

# Weekly Tuesday recurrence in a fixed-time cron description.
schedules-tuesday = Le mardi

# Weekly Wednesday recurrence in a fixed-time cron description.
schedules-wednesday = Le mercredi

# Weekly Thursday recurrence in a fixed-time cron description.
schedules-thursday = Le jeudi

# Weekly Friday recurrence in a fixed-time cron description.
schedules-friday = Le vendredi

# Weekly Saturday recurrence in a fixed-time cron description.
schedules-saturday = Le samedi

# Weekly Sunday recurrence in a fixed-time cron description.
schedules-sunday = Le dimanche

# Search aliases for the Schedules destination in Command Center.
schedules-search-keywords = planification automatisation récurrence tâches programmées

# Cadence preset picker labels; not the saved row’s full cadence description.
schedules-preset-minute = Toutes les minutes

# Hourly cadence preset picker label; not a saved cadence description.
schedules-preset-hour = Toutes les heures

# Daily-at-nine cadence preset picker label; keep short.
schedules-preset-daily = Tous les jours à 9 h

# Monday-to-Friday-at-nine cadence preset picker label; keep short.
schedules-preset-weekdays = Les jours ouvrés à 9 h

# Monday-at-nine cadence preset picker label; keep short.
schedules-preset-mondays = Le lundi à 9 h

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-name-invalid = Utilisez un nom court sur une seule ligne, sans caractères de contrôle.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-prompt-invalid = Saisissez une instruction de { NUMBER($maximum, useGrouping: "false") } octets UTF-8 maximum, sans caractères de contrôle autres que les tabulations et les sauts de ligne.

# Whole field error; numeric maximum comes from the typed node bound.
schedules-form-max-runs-invalid = Saisissez un entier de 1 à { NUMBER($maximum, useGrouping: "false") } ou laissez le champ vide pour autoriser un nombre illimité d’exécutions.

# Whole typed preview failure; never show wire message/Display.
schedules-preview-mismatched = La machine a renvoyé un aperçu différent ou incomplet. Aucun horaire d’exécution n’est affiché.

# A machine supports schedule create/update but predates the read-only preview call.
schedules-preview-unavailable-older = Cette machine ne peut pas prévisualiser la règle. Vous pouvez l’enregistrer sans aperçu.

# Schedule editor: form-new-title control/feedback, never a node diagnostic.
schedules-form-new-title = Nouvelle tâche planifiée

# Schedule editor: form-edit-title control/feedback, never a node diagnostic.
schedules-form-edit-title = Modifier la tâche planifiée

# Schedule editor: form-create control/feedback, never a node diagnostic.
schedules-form-create = Créer la tâche planifiée

# Schedule editor: form-save control/feedback, never a node diagnostic.
schedules-form-save = Enregistrer les modifications

# Schedule editor: form-name control/feedback, never a node diagnostic.
schedules-form-name = Nom

# Schedule editor: form-prompt control/feedback, never a node diagnostic.
schedules-form-prompt = Instruction

# Schedule editor: form-host control/feedback, never a node diagnostic.
schedules-form-host = Hôte

# Schedule editor: form-project control/feedback, never a node diagnostic.
schedules-form-project = Projet

# Schedule editor: form-model control/feedback, never a node diagnostic.
schedules-form-model = Modèle

# Schedule editor: form-thinking control/feedback, never a node diagnostic.
schedules-form-thinking = Réflexion

# Schedule editor: form-mode control/feedback, never a node diagnostic.
schedules-form-mode = Mode

# Schedule editor: form-archive control/feedback, never a node diagnostic.
schedules-form-archive = Archiver à la fin

# Schedule editor: form-limit control/feedback, never a node diagnostic.
schedules-form-limit = Exécutions maximales

# Schedule editor: form-optional control/feedback, never a node diagnostic.
schedules-form-optional = Facultatif

# Schedule editor: form-prompt-placeholder control/feedback, never a node diagnostic.
schedules-form-prompt-placeholder = Que doit faire l’agent à chaque exécution ?

# Schedule editor: form-unlimited control/feedback, never a node diagnostic.
schedules-form-unlimited = Illimité

# Schedule editor: form-cadence control/feedback, never a node diagnostic.
schedules-form-cadence = Fréquence

# Schedule editor: form-zone control/feedback, never a node diagnostic.
schedules-form-zone = Fuseau horaire

# Schedule editor: form-project-placeholder control/feedback, never a node diagnostic.
schedules-form-project-placeholder = Sélectionner un projet

# Schedule editor: form-model-placeholder control/feedback, never a node diagnostic.
schedules-form-model-placeholder = Sélectionner le modèle

# Schedule editor: form-zone-placeholder control/feedback, never a node diagnostic.
schedules-form-zone-placeholder = Choisir un fuseau horaire

# Schedule editor: form-custom control/feedback, never a node diagnostic.
schedules-form-custom = Règle cron personnalisée

# Placeholder for searching project choices on the selected machine; short.
schedules-form-search-projects = Rechercher des projets…
# Placeholder for filtering the current provider/model browser; short.
schedules-form-search-models = Rechercher des modèles…
# Placeholder for filtering offered thinking-option choices; short.
schedules-form-search-thinking = Rechercher des options de raisonnement…
# Placeholder for filtering offered session modes; short.
schedules-form-search-modes = Rechercher un mode…
# Placeholder for filtering IANA time-zone names; short.
schedules-form-search-zones = Rechercher des fuseaux horaires…
# Project choice list has no matching offered project; not a transport diagnostic.
schedules-form-empty-projects = Aucun projet trouvé
# Model choice list has no offered model; provider read errors use separate feedback.
schedules-form-empty-models = Aucun modèle trouvé
# Thinking choice list has no matching offered option; short.
schedules-form-empty-thinking = Aucune option de raisonnement trouvée
# Session-mode choice list has no matching offered mode; short.
schedules-form-empty-modes = Aucun mode trouvé
# Time-zone choice list has no matching IANA name; short.
schedules-form-empty-zones = Aucun fuseau horaire trouvé
# Fallback empty filtered choice list; short, not a failed node read.
schedules-form-empty-choices = Aucune option correspondante
# Example five-field cron expression in the form; preserve digits, spaces and operators.
schedules-form-cron-placeholder = 0 9 * * *

# Source model-browser feedback; short loading/retry/no-matching-model labels.
schedules-form-model-loading = Chargement
# Retry only the failed provider-model read; short button label, never repeats a write.
schedules-form-model-retry = Réessayer
# Disabled retry button while that provider-model read is pending; short.
schedules-form-model-retrying = Nouvelle tentative…
# Successful model catalog/search with no matching models; not a provider error.
schedules-form-model-no-matches = Aucun modèle ne correspond à votre recherche

# Schedule form control or status.
schedules-form-zone-invalid = Saisissez un fuseau horaire IANA, par exemple Asia/Seoul.

# Schedule form control or status.
schedules-form-cron-invalid = Saisissez une expression cron valide à cinq champs.

# Schedule form control or status.
schedules-form-ownership = Les prochaines exécutions utiliseront l’identité de la personne qui enregistre ces modifications.

# Schedule form control or status.
schedules-form-default-model = Modèle par défaut

# Schedule form control or status.
schedules-form-default-choice = Par défaut

# Schedule form control or status.
schedules-form-saving = Enregistrement…

# Schedule form control or status.
schedules-form-script = Expression cron

# Schedule form control or status.
schedules-form-no-machine = Connectez-vous à une machine pour créer une tâche planifiée.

# Accessible name of the row that opens the editor.
schedules-form-edit-row = Modifier la tâche planifiée { $title }

# Schedule rule or its first projected run.
schedules-form-preview-line = { $description } · Prochaine exécution : { DATETIME($at) }

# The retained elapsed cadence on an older node.
schedules-form-elapsed-without-preview = { $cadence } · Aperçu indisponible sur cette machine

# Heading of the sheet on which a person can inspect a heartbeat.
schedules-heartbeat-title = Battement périodique
# Accessible name of a heartbeat row that opens detail. $title is the displayed schedule name.
schedules-heartbeat-open-row = Voir la vérification périodique { $title }
# The fixed existing session to which the recurring prompt is sent.
schedules-heartbeat-target = Cible
# Dismiss the read-only heartbeat sheet.
schedules-heartbeat-close = Fermer
# Read-only reason when the node does not support changing heartbeat cadence.
schedules-heartbeat-older = La modification de la fréquence de vérification nécessite un nœud plus récent.

# Heading for the heartbeat sheet and the permission-gated menu entry.
schedules-heartbeat-edit-title = Modifier la vérification périodique
# Accessible name of the row that opens the heartbeat editor. $title is the displayed schedule name.
schedules-heartbeat-edit-row = Modifier la vérification périodique { $title }
## Read-only schedule history

# Read-only row-menu entry opening past runs; short.
schedules-history-menu = Voir les exécutions

# History dialog title; $title is the original displayed schedule title.
schedules-history-title = Historique des exécutions · { $title }

# History has loaded successfully but no run is retained.
schedules-history-empty = Aucune exécution pour le moment

# Close the read-only history dialog; short.
schedules-history-close = Fermer

# Explicit history reload; short.
schedules-history-refresh = Actualiser

# Run row button; present only if its outcome names a session.
schedules-history-open-chat = Ouvrir la conversation

# Run heading; $at is typed viewer date/time, $number numeric run number.
schedules-history-run-at = Exécution { NUMBER($number, useGrouping: "false") } · { DATETIME($at) }

# Typed skip reason; no diagnostic data.
schedules-history-previous-running = L’exécution précédente est encore active.

# Typed skip reason; no diagnostic data.
schedules-history-previous-waiting = L’instruction précédente est encore en file d’attente.

# Typed skip reason; a stopped chat cannot restart automatically.
schedules-history-stopped = La conversation a été arrêtée et n’a pas redémarré automatiquement.

# Typed missed slots; $count numeric from node.
schedules-history-missed = { NUMBER($count, useGrouping: "false") ->
    [one] { NUMBER($count, useGrouping: "false") } exécution planifiée manquée pendant l’indisponibilité de la machine.
   *[other] { NUMBER($count, useGrouping: "false") } exécutions planifiées manquées pendant l’indisponibilité de la machine.
    }

# Forward-compatible reason in run history.
schedules-history-reason-unknown = Mettez à jour l’application pour connaître le motif de cette exécution.

# Historical `InvalidRequest`; no wire diagnostic.
schedules-history-run-invalid = La machine a refusé les données d’entrée de l’exécution.

# Historical Unauthorized; no wire diagnostic.
schedules-history-run-unauthorized = L’identifiant utilisé pour cette exécution a été refusé.

# Historical Forbidden, not a claim about current viewer scopes.
schedules-history-run-forbidden = L’identité qui a créé cette tâche n’était pas autorisée à l’exécuter.

# Historical `ProtocolMismatch`.
schedules-history-run-protocol = L’exécution a utilisé un protocole incompatible.

# Historical `NotFound`, not guessed target deletion now.
schedules-history-run-not-found = Une ressource nécessaire à cette exécution est introuvable.

# Historical Conflict.
schedules-history-run-conflict = Une autre opération a empêché le démarrage de cette exécution.

# Historical Unsupported.
schedules-history-run-unsupported = La machine ne prend pas en charge une opération nécessaire à cette exécution.

# Historical `HarnessNotInstalled`.
schedules-history-run-agent-missing = L’agent nécessaire n’était pas installé.

# Historical `SpawnFailed`.
schedules-history-run-spawn = L’agent n’a pas pu démarrer.

# Historical Unavailable.
schedules-history-run-unavailable = Un service nécessaire à cette exécution était indisponible.

# Historical Internal; no private diagnostic.
schedules-history-run-internal = La machine n’a pas pu terminer cette exécution.

# History fallback heading when a typed calendar/catalog error prevents prepared rows.
schedules-history-heading = Historique des exécutions

# Visible session identifier from a run outcome.
schedules-history-session = Session { $id }
# Status of a run whose intent is recorded before dispatch.
schedules-history-making = Préparation
# Status of the scheduled session's active first turn.
schedules-history-running = En cours
# Status of a run waiting for a permission answer.
schedules-history-waiting = En attente d’une autorisation
# Status of a first turn that ended normally.
schedules-history-finished = Terminée
# Status of a prompt that started an existing session's turn.
schedules-history-prompted = Instruction envoyée
# Status of a prompt delivered into an existing active turn.
schedules-history-steered = Instruction ajoutée au tour
# Status of a prompt still in the existing session's queue.
schedules-history-queued = En file d’attente
# Status of a run that sent nothing, with its reason in the row.
schedules-history-skipped = Ignorée
# Status of a failed run, turn, or session.
schedules-history-failed = Échec
# Status of a turn stopped by a person.
schedules-history-cancelled = Annulée
# Status of a turn that reached a token or request limit.
schedules-history-limited = Limite atteinte
# Status of a turn that the provider refused.
schedules-history-refused = Refusée
# Status of a session that exited before its turn completed.
schedules-history-session-ended = Session terminée
# Status of a run or session interrupted by the node stopping.
schedules-history-interrupted = Interrompue
# Status for a run outcome this client does not recognize.
schedules-history-unknown = Résultat inconnu

# Action that opens the selected run's facts. $number is its stable number.
schedules-history-inspect-run = Détails de l’exécution { NUMBER($number, useGrouping: "false") }

# Return from an inspected run to the same history list.
schedules-history-back-to-runs = Retour aux exécutions

# The selected run was absent after refresh. $number identifies that run.
schedules-history-run-missing = L’exécution { NUMBER($number, useGrouping: "false") } ne figure plus dans l’historique disponible.

# Original due instant of the selected run. $at is a typed date and time.
schedules-history-due-at = Prévue le { DATETIME($at) }

# The run started when its cadence was due.
schedules-history-trigger-due = Exécution planifiée

# One run caught up after missed due times. $count is the number of missed times.
schedules-history-trigger-caught-up = Exécution de rattrapage · Échéances manquées : { NUMBER($count, useGrouping: "false") }

# A person or device asked for this run.
schedules-history-trigger-manual = Exécution demandée manuellement

# The node used a trigger this client cannot describe.
schedules-history-trigger-unknown = Déclencheur de l’exécution inconnu

# Heading above the saved assistant reply in the selected schedule run's details.
schedules-history-output = Résultat de l’exécution
