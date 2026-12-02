## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = Extensions

# Warning title at the top of the page. No values.
plugins-trusted-title = Les extensions exigent votre confiance

# Warning text under its title. No values.
plugins-trusted-description = Elles s’exécutent sur cette machine sans isolement. Installez uniquement du code auquel vous faites confiance.

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = Activer les extensions

# Hint under the machine-wide switch. No values.
plugins-global-hint = Interrupteur général pour toutes les extensions configurées

# Label above the install field; keep short. No values.
plugins-source-label = Source de l’extension

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = Dossier sur cette machine, ~/… ou /…

# Button that installs the field's source; keep short. No values.
plugins-install = Installer l’extension

# The install button while it installs; keep short. No values.
plugins-installing = Installation…

# Status badge of a running plugin; keep short. No values.
plugins-status-running = en cours

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = Désactivé

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = échec

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = Actions de { $id }

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id } : activer

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id } : désactiver

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = Recharger

# The reload row while it reloads; keep short. No values.
plugins-reloading = Rechargement…

# Status and reload action for an open plugin settings document.
plugins-document-loading = Chargement des paramètres…

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = Enregistrement des paramètres…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = Impossible de lire le document de paramètres.

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = Recharger les paramètres

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = Retirer

# The remove row while it removes; keep short. No values.
plugins-removing = Retrait…

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = Journaux

# Note after an install. $id is the installation made.
plugins-installed = Extension { $id } installée

# Note after a reload.
plugins-reloaded = Extension { $id } rechargée

# Note after a plugin's switch was turned on.
plugins-enabled = Extension { $id } activée

# Note after a plugin's switch was turned off.
plugins-disabled = Extension { $id } désactivée

# Note after a removal.
plugins-removed = Extension { $id } retirée

# Note after a removal was cancelled.
plugins-kept = Extension { $id } conservée

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = Extensions activées

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = Extensions désactivées

# Title of the removal question.
plugins-remove-title = Retirer { $id } ?

# Text of the removal question. No values.
plugins-remove-message = La configuration sera retirée. Le dossier source sera conservé.

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = Annuler

# Warning title while the machine is not connected. No values.
plugins-offline-title = L’hôte des extensions est déconnecté

# Warning text under it. No values.
plugins-offline-description = Reconnectez-vous à cette machine pour gérer ses extensions.

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = Mettez cette machine à jour pour gérer les extensions

# Shown while the list is first read. No values.
plugins-loading = Chargement des extensions…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = Impossible de charger les extensions

# Button that reads the list again; keep short. No values.
plugins-retry = Réessayer

# Shown when nothing is installed. No values.
plugins-empty = Aucune extension configurée

# A row's source line. $path is the directory on the machine.
plugins-directory = Dossier : { $path }

# Title of a plugin's logs dialog.
plugins-logs-title = Journaux : { $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = Chargement des journaux…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = Actualiser

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = Actualisation…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = Impossible de charger les journaux de l’extension

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = L’extension n’a encore rien écrit

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = La machine est déconnectée. Vérifiez qu’elle est allumée et que Vessel y est actif.

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = La connexion a été interrompue avant la réponse. L’opération a peut-être abouti.

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = La machine n’a pas répondu à temps. L’opération a peut-être abouti.

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = Cette machine utilise une ancienne version de Vessel. Mettez-la à jour pour utiliser cette fonction.

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = La machine a refusé l’opération ({ $code }).

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = La machine de l’extension est déconnectée.

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = Cette vue de l’extension est indisponible.

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = Fermer l’extension

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = Fermer

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = Des droits d’administration sur { $machine } sont nécessaires pour modifier ce réglage.

plugins-paseo-installations-failed = Impossible de charger les extensions configurées

plugins-paseo-catalog-failed = Impossible de charger le catalogue de contributions du démon

plugins-paseo-empty = Aucune extension trouvée sur cet hôte

plugins-paseo-client-bundle = Paquet client disponible dans Electron

plugins-paseo-daemon-only = Extension réservée au démon

plugins-paseo-catalog-entry = Publié par le démon

plugins-paseo-back = Retour aux extensions

plugins-paseo-stdout = Sortie standard

plugins-paseo-stderr = Sortie d’erreur standard

plugins-paseo-enable-action = Activer

plugins-paseo-disable-action = Désactiver

plugins-paseo-changing = Modification de l’extension…

plugins-paseo-change-refused = Le démon a refusé la modification de l’extension.

plugins-paseo-change-unconfirmed = La modification de l’extension reste à confirmer. Vérifiez son état actuel.

plugins-paseo-native-host-agents = Agents de l’hôte

plugins-paseo-native-workspace-sidebar = Exemples d’espaces de travail

plugins-paseo-native-counter = Compteur de l’extension

plugins-paseo-native-list-agents = Afficher les agents de l’hôte sélectionné

plugins-paseo-native-agent-count = Agents renvoyés par cet hôte : { $count }

plugins-paseo-native-page-count = Agents sur la première page : { $count }

plugins-paseo-native-increment = Compteur RPC : { $value }

plugins-paseo-native-choose-workspace = Ouvrez un espace de travail pour utiliser ce panneau de l’extension.

plugins-paseo-native-request-pending = En attente de la réponse du démon…

plugins-paseo-native-read-failed = Impossible de traiter la requête de l’extension.

plugins-paseo-native-projects = Projets

plugins-paseo-native-workspaces = Espaces de travail

plugins-paseo-native-choose-project = Sélectionnez un projet.

plugins-paseo-native-no-projects = Aucun projet sur cet hôte.

plugins-paseo-native-no-workspaces = Aucun espace de travail actif dans ce projet.

plugins-paseo-native-more = Charger plus d’espaces de travail

plugins-paseo-market-absolute-path = Saisissez un chemin absolu sur l’hôte.

plugins-paseo-market-activated = Les extensions sont activées sur cet hôte.

plugins-paseo-market-confirm-host = Faire confiance et activer les extensions

plugins-paseo-market-confirm-install = Faire confiance et installer

plugins-paseo-market-conflict = Les réglages ont changé sur l’hôte. Rechargez-les avant de les enregistrer.

plugins-paseo-market-directory = Installer depuis un dossier

plugins-paseo-market-display = Réglages d’affichage

plugins-paseo-market-display-title = Titre

plugins-paseo-market-electron = Ouvrez les écrans et les réglages de cette extension dans Electron.

plugins-paseo-market-empty = La galerie de cet hôte ne contient aucune extension.

plugins-paseo-market-failed = La requête de l’extension a échoué.

plugins-paseo-market-gallery = Galerie d’extensions

plugins-paseo-market-group = Regrouper par

plugins-paseo-market-group-none = Sans regroupement

plugins-paseo-market-hide-metadata = Masquer les métadonnées

plugins-paseo-market-host-off = Les extensions sont désactivées sur cet hôte.

plugins-paseo-market-host-trust = L’activation permet à toutes les extensions activées d’exécuter du code de confiance sur cet hôte.

plugins-paseo-market-inspect = Inspecter le dossier

plugins-paseo-market-installed = L’hôte a confirmé l’installation.

plugins-paseo-market-invalid-display = Saisissez un titre de 1 à 40 caractères et vérifiez les réglages d’affichage.

plugins-paseo-market-open = Ouvrir

plugins-paseo-market-path = Chemin absolu sur l’hôte

plugins-paseo-market-pending = En attente de la réponse de l’hôte…

plugins-paseo-market-permission = L’hôte a refusé l’autorisation. Utilisez une connexion d’administration autorisée.

plugins-paseo-market-reload-failed = L’extension n’a pas démarré. Consultez ses journaux.

plugins-paseo-market-reloaded = L’hôte a rechargé l’extension.

plugins-paseo-market-reviewed = Date de révision dans le registre

plugins-paseo-market-save = Enregistrer les réglages

plugins-paseo-market-saved = Réglages enregistrés.

plugins-paseo-market-show-metadata = Afficher les métadonnées

plugins-paseo-market-unavailable = Cet hôte n’annonce pas cette fonctionnalité d’extension.

plugins-paseo-market-uncertain = L’hôte n’a pas confirmé la modification. Reconnectez-vous si nécessaire et actualisez les extensions installées avant de réessayer.
