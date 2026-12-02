## Updates in the title bar, About and the updated-on-start banner.
## About follows Paseo settings.about, desktop.updates.status and desktop.daemon.logs.
## Title-bar wording keeps the existing Zed-inspired labels. Values are data,
## and every dynamic message is formatted before a frame is drawn.

# Title bar while checking for a build. Keep short.
update-checking = Recherche de mises à jour…

# Title-bar action once a build is ready. Keep short.
update-restart = Redémarrer pour mettre à jour

# Title-bar status when an attempt fails. Keep short.
update-failed = Échec de la mise à jour

# Title-bar retry action. Keep short.
update-try-again = Réessayer

# Settings page title. Keep short.
update-about = À propos

# About: running app's version row title. Keep short.
update-app-version = Version de l’application

# About: hint below the running version's row title. Keep short.
update-this-device = Cet appareil

# About: update status row title. Keep short.
update-app-updates = Mises à jour de l’application

# About: check now action. Keep short.
update-check = Vérifier

# About: check action while waiting. Keep short.
update-checking-short = Vérification…

# About: install action before a newer build is ready. Keep short.
update-update = Mettre à jour

# About: a check is running.
update-status-checking = Recherche de mises à jour de l’application…

# About: the running build is the newest.
update-status-up-to-date = L’application est à jour.

# About: the attempt failed; the safe explanation is shown below.
update-status-failed = Échec de la mise à jour de l’application.

# About: no check has been made this run.
update-status-idle = Les mises à jour n’ont pas encore été vérifiées.

# About: application log row title. Keep short.
update-log-file = Fichier journal

# About: open the log folder. Keep short.
update-open-logs = Ouvrir les journaux

# About and General: copy a folder's path. Keep short.
update-copy-path = Copier le chemin

# Frame notice after the log folder path was copied.
update-log-path-copied = Chemin du journal copié.

# About: no log folder path is known.
update-log-unavailable = Chemin du journal indisponible

# About: open this build's release notes. Keep short.
update-whats-new = Nouveautés

# About: hint below the release-notes action.
update-whats-new-hint = Notes de cette version

# Install confirmation dialog title. Keep short.
update-install-title = Installer la mise à jour de l’app de bureau

# Install confirmation: this app on this computer will be replaced.
update-install-message = Vessel sera mis à jour sur cet ordinateur

# Install confirmation action. Keep short.
update-install-confirm = Installer la mise à jour

# Close install confirmation without installing. Keep short.
update-cancel = Annuler

# About: automatic-update switch label. Keep short.
update-automatic = Mettre à jour automatiquement

# About: effect of disabling automatic checks.
update-automatic-note = Si vous désactivez cette option, Vessel ne recherchera une nouvelle version qu’à votre demande.

# About: the development build has no updater.
update-no-updates = Cette version de développement ne se met pas à jour automatiquement.

# Dismiss the updated-on-start banner. Keep short.
update-dismiss = Ignorer

# Title-bar progress. $percent is a numeric percentage. Keep short.
update-downloading = Téléchargement de la mise à jour… { NUMBER($percent) } %

# Banner after restarting into a build. $label is its raw release label.
update-updated-to = Mis à jour vers { $label }

# Numbered build display. $label is the release label without v; words such as dev stay data.
update-version = v{ $label }

# About install action for a ready numbered build. $label has no v prefix. Keep short.
# $kind selects a numbered release or a build word such as dev.
update-update-to = { $kind ->
    [numbered] Mettre à jour vers v{ $label }
   *[word] Mettre à jour vers { $label }
    }

# About: a numbered build is downloading. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-downloading = { $kind ->
    [numbered] Mise à jour disponible : v{ $label }. Téléchargement…
   *[word] Mise à jour disponible : { $label }. Téléchargement…
    }

# About: a numbered build is ready. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-ready = { $kind ->
    [numbered] Mise à jour prête : v{ $label }
   *[word] Mise à jour prête : { $label }
    }

# Safe fallback only if message preparation itself fails; diagnostics stay in logs.
update-details-unavailable = Les informations de mise à jour sont indisponibles.

# Update failure recovery: check. Diagnostics stay in logs.
update-problem-check = Impossible de vérifier les mises à jour. Réessayez plus tard.

# Update failure recovery: feed too large. Diagnostics stay in logs.
update-problem-feed-too-large = Les informations de mise à jour sont trop volumineuses pour cette application. Réessayez plus tard.

# Update failure recovery: feed invalid. Diagnostics stay in logs.
update-problem-feed-invalid = Impossible de lire les informations de mise à jour. Réessayez plus tard.

# Update failure recovery: feed unverified. Diagnostics stay in logs.
update-problem-feed-unverified = Impossible de vérifier les informations de mise à jour. L’application est intacte.

# Update failure recovery: feed new format. Diagnostics stay in logs.
update-problem-feed-new-format = L’application ne peut pas lire le nouveau format de mise à jour. Installez la dernière version manuellement.

# Update failure recovery: no build. Diagnostics stay in logs.
update-problem-no-build = Cette mise à jour ne contient pas de version pour cet appareil.

# Update failure recovery: download. Diagnostics stay in logs.
update-problem-download = Impossible de télécharger la mise à jour. Vérifiez votre connexion et réessayez.

# Update failure recovery: download write. Diagnostics stay in logs.
update-problem-download-write = Impossible d’enregistrer la mise à jour dans le dossier de l’application. Vérifiez les droits d’écriture et réessayez.

# Update failure recovery: download integrity. Diagnostics stay in logs.
update-problem-download-integrity = Impossible de vérifier le téléchargement. Il n’a pas été installé. Réessayez.

# Update failure recovery: install write. Diagnostics stay in logs.
update-problem-install-write = Impossible de remplacer cette application. Vérifiez les droits d’écriture du dossier et réessayez.

# Update failure recovery: unsupported. Diagnostics stay in logs.
update-problem-unsupported = Cette version ne se met pas à jour automatiquement. Installez la dernière version manuellement.

# Update failure recovery: interrupted. Diagnostics stay in logs.
update-problem-interrupted = La mise à jour a été interrompue. Réessayez.

# Update failure recovery: restart. Diagnostics stay in logs.
update-problem-restart = Impossible de démarrer l’application mise à jour. Vessel est toujours ouvert. Essayez de le redémarrer.
