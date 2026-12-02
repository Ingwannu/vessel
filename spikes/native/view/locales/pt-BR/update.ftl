## Updates in the title bar, About and the updated-on-start banner.
## About follows Paseo settings.about, desktop.updates.status and desktop.daemon.logs.
## Title-bar wording keeps the existing Zed-inspired labels. Values are data,
## and every dynamic message is formatted before a frame is drawn.

# Title bar while checking for a build. Keep short.
update-checking = Procurando atualizações…

# Title-bar action once a build is ready. Keep short.
update-restart = Reiniciar para atualizar

# Title-bar status when an attempt fails. Keep short.
update-failed = Falha na atualização

# Title-bar retry action. Keep short.
update-try-again = Tentar novamente

# Settings page title. Keep short.
update-about = Sobre

# About: running app's version row title. Keep short.
update-app-version = Versão do app

# About: hint below the running version's row title. Keep short.
update-this-device = Este dispositivo

# About: update status row title. Keep short.
update-app-updates = Atualizações do app

# About: check now action. Keep short.
update-check = Verificar

# About: check action while waiting. Keep short.
update-checking-short = Verificando...

# About: install action before a newer build is ready. Keep short.
update-update = Atualizar

# About: a check is running.
update-status-checking = Verificando atualizações do app...

# About: the running build is the newest.
update-status-up-to-date = O app está atualizado.

# About: the attempt failed; the safe explanation is shown below.
update-status-failed = Falha ao atualizar o app.

# About: no check has been made this run.
update-status-idle = O status de atualização ainda não foi verificado.

# About: application log row title. Keep short.
update-log-file = Arquivo de log

# About: open the log folder. Keep short.
update-open-logs = Abrir logs

# About and General: copy a folder's path. Keep short.
update-copy-path = Copiar caminho

# Frame notice after the log folder path was copied.
update-log-path-copied = Caminho do log copiado.

# About: no log folder path is known.
update-log-unavailable = Caminho do log indisponível

# About: open this build's release notes. Keep short.
update-whats-new = Novidades

# About: hint below the release-notes action.
update-whats-new-hint = Notas desta versão

# Install confirmation dialog title. Keep short.
update-install-title = Instalar atualização desktop

# Install confirmation: this app on this computer will be replaced.
update-install-message = O Vessel será atualizado neste computador

# Install confirmation action. Keep short.
update-install-confirm = Instalar atualização

# Close install confirmation without installing. Keep short.
update-cancel = Cancelar

# About: automatic-update switch label. Keep short.
update-automatic = Atualizar automaticamente

# About: effect of disabling automatic checks.
update-automatic-note = Quando desativado, o Vessel só procura uma nova versão quando você solicitar.

# About: the development build has no updater.
update-no-updates = Esta versão de desenvolvimento não se atualiza automaticamente.

# Dismiss the updated-on-start banner. Keep short.
update-dismiss = Dispensar

# Title-bar progress. $percent is a numeric percentage. Keep short.
update-downloading = Baixando atualização… { NUMBER($percent) }%

# Banner after restarting into a build. $label is its raw release label.
update-updated-to = Atualizado para { $label }

# Numbered build display. $label is the release label without v; words such as dev stay data.
update-version = v{ $label }

# About install action for a ready numbered build. $label has no v prefix. Keep short.
# $kind selects a numbered release or a build word such as dev.
update-update-to = { $kind ->
    [numbered] Atualizar para v{ $label }
   *[word] Atualizar para { $label }
    }

# About: a numbered build is downloading. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-downloading = { $kind ->
    [numbered] Atualização disponível: v{ $label }. Baixando…
   *[word] Atualização disponível: { $label }. Baixando…
    }

# About: a numbered build is ready. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-ready = { $kind ->
    [numbered] Atualização pronta: v{ $label }
   *[word] Atualização pronta: { $label }
    }

# Safe fallback only if message preparation itself fails; diagnostics stay in logs.
update-details-unavailable = As informações da atualização estão indisponíveis.

# Update failure recovery: check. Diagnostics stay in logs.
update-problem-check = Não foi possível verificar as atualizações. Tente novamente mais tarde.

# Update failure recovery: feed too large. Diagnostics stay in logs.
update-problem-feed-too-large = As informações da atualização são grandes demais para o aplicativo. Tente novamente mais tarde.

# Update failure recovery: feed invalid. Diagnostics stay in logs.
update-problem-feed-invalid = Não foi possível ler as informações da atualização. Tente novamente mais tarde.

# Update failure recovery: feed unverified. Diagnostics stay in logs.
update-problem-feed-unverified = Não foi possível verificar as informações da atualização. O aplicativo foi mantido intacto.

# Update failure recovery: feed new format. Diagnostics stay in logs.
update-problem-feed-new-format = O aplicativo não consegue ler o novo formato da atualização. Instale a versão mais recente manualmente.

# Update failure recovery: no build. Diagnostics stay in logs.
update-problem-no-build = A atualização não inclui uma versão para este dispositivo.

# Update failure recovery: download. Diagnostics stay in logs.
update-problem-download = Não foi possível baixar a atualização. Verifique a conexão e tente novamente.

# Update failure recovery: download write. Diagnostics stay in logs.
update-problem-download-write = Não foi possível salvar a atualização na pasta do aplicativo. Verifique as permissões de gravação e tente novamente.

# Update failure recovery: download integrity. Diagnostics stay in logs.
update-problem-download-integrity = Não foi possível verificar o download. Ele não foi instalado. Tente novamente.

# Update failure recovery: install write. Diagnostics stay in logs.
update-problem-install-write = A atualização não conseguiu substituir o aplicativo. Verifique as permissões de gravação da pasta e tente novamente.

# Update failure recovery: unsupported. Diagnostics stay in logs.
update-problem-unsupported = Esta versão não pode se atualizar sozinha. Instale a versão mais recente manualmente.

# Update failure recovery: interrupted. Diagnostics stay in logs.
update-problem-interrupted = A atualização foi interrompida. Tente novamente.

# Update failure recovery: restart. Diagnostics stay in logs.
update-problem-restart = Não foi possível iniciar o aplicativo atualizado. O Vessel continua aberto. Tente reiniciá-lo.
