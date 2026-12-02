## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = Général

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = Largeur du contenu en pixels

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = Pleine largeur

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = Réinitialiser la largeur

# Heading over the send preference rows. Short.
general-sending = Envoi

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = Raccourci d’envoi

# Label of the default delivery-mode picker. Short.
general-default-send = Envoi par défaut

# Queue delivery-mode choice. Short.
general-queue = Mettre en file d’attente

# Steer delivery-mode choice. Short.
general-steer = Réorienter

# Interrupt delivery-mode choice. Short.
general-interrupt = Interrompre

# Heading over local preference storage. Short.
general-kept = Stockage

# Label of the preference storage row. Short.
general-preferences = Préférences

# Status when preferences last only until this app quits. Short.
general-this-launch = Jusqu’à la fermeture de Vessel

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = Un message envoyé pendant que l’agent travaille attend la fin du tour. Si une autorisation est en attente, l’envoi interrompt immédiatement le tour.

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = Un message envoyé pendant que l’agent travaille s’ajoute au tour en cours si l’agent le permet. Sinon, il interrompt le tour et lance le suivant.

# Whole hint for interrupt delivery.
general-interrupt-hint = Un message envoyé pendant que l’agent travaille interrompt le tour en cours et lance le suivant.

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    Vessel conserve les préférences sur cet ordinateur et les charge à chaque démarrage.
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = Les préférences sont conservées jusqu’à la fermeture de Vessel : aucun emplacement de stockage n’est disponible sur cet ordinateur.

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = Les préférences sont conservées jusqu’à la fermeture de Vessel : leur emplacement de stockage n’a pas pu être déterminé.

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = Les préférences sont conservées jusqu’à la fermeture de Vessel : { $path } a été écrit par une version plus récente de Vessel (version { NUMBER($version, useGrouping: "false") }) et reste intact.

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = Les informations sur le stockage des préférences sont indisponibles.

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = Chemin du fichier de préférences

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = Les préférences sont conservées jusqu’à la fermeture de Vessel : impossible de lire { $path } ({ $problem ->
        [not-toml] le format TOML est invalide (vérifiez les guillemets, les crochets et les signes `=`)
        [not-json] le format JSON est invalide
        [unknown-key] le fichier n’accepte pas une clé
        [duplicate-key] une clé est présente deux fois
        [missing-key] une clé obligatoire est absente
        [wrong-token] `token` doit désigner le fichier contenant le jeton, token = { "{" } file = "…" { "}" }, jamais le jeton lui-même
        [wrong-value] une valeur est d’un type incorrect
       *[cannot-open] impossible d’ouvrir le fichier (vérifiez son propriétaire et ses droits d’accès)
    }). Corrigez ou supprimez le fichier, puis redémarrez Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = Les préférences sont conservées jusqu’à la fermeture de Vessel : impossible de lire { $path } (la valeur de `{ $field }` est d’un type incorrect). Corrigez ou supprimez le fichier, puis redémarrez Vessel.

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = Les préférences sont conservées jusqu’à la fermeture de Vessel : impossible de lire { $path } (ligne { NUMBER($line, useGrouping: "false") }, colonne { NUMBER($column, useGrouping: "false") } : { $problem ->
        [not-toml] le format TOML est invalide (vérifiez les guillemets, les crochets et les signes `=`)
        [not-json] le format JSON est invalide
        [unknown-key] le fichier n’accepte pas une clé
        [duplicate-key] une clé est présente deux fois
        [missing-key] une clé obligatoire est absente
        [wrong-token] `token` doit désigner le fichier contenant le jeton, token = { "{" } file = "…" { "}" }, jamais le jeton lui-même
        [wrong-value] une valeur est d’un type incorrect
       *[cannot-open] impossible d’ouvrir le fichier (vérifiez son propriétaire et ses droits d’accès)
    }). Corrigez ou supprimez le fichier, puis redémarrez Vessel.

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = Les préférences sont conservées jusqu’à la fermeture de Vessel : impossible de lire { $path } (ligne { NUMBER($line, useGrouping: "false") }, colonne { NUMBER($column, useGrouping: "false") } : la valeur de `{ $field }` est d’un type incorrect). Corrigez ou supprimez le fichier, puis redémarrez Vessel.

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = Configuration initiale

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = Revoyez l’apparence, les fournisseurs, les projets et l’association du téléphone.

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = Relancer la configuration

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = Reprendre la configuration

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = Passer la configuration

# Wizard navigation to the previous step.
general-setup-back = Retour

# Wizard primary action before the final step.
general-setup-continue = Continuer

# Wizard primary action on the final step, recording completion.
general-setup-finish = Terminer

# Wizard step for choosing the visual theme.
general-setup-appearance = Apparence

# Wizard step for connecting a Vessel host.
general-setup-machine = Hôte

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = Associez l’application à un hôte Vessel pour utiliser ses fournisseurs et ses projets.

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = Associer un hôte

# Wizard step for reviewing the selected host's providers.
general-setup-providers = Fournisseurs

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = Consultez les fournisseurs disponibles et les instructions de connexion à chacun.

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = Ouvrir les paramètres des fournisseurs

# Wizard step for managing the selected host's projects.
general-setup-projects = Projets

# Explanation on the step that links to existing project management.
general-setup-projects-hint = Ajoutez un dossier de projet sur votre hôte ou consultez les projets déjà configurés.

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = Ouvrir les paramètres des projets

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = Orchestration

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = Consultez les outils que votre hôte met à la disposition des agents.

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = Ouvrir les paramètres des agents

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = Téléphone

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = Ouvrez Appareils pour inviter votre téléphone sur cet hôte.

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = Ouvrir les paramètres des appareils

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Fichier de paramètres Paseo

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = Préférences par défaut

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = Importer les anciens paramètres

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = Choisissez un fichier JSON de Paseo pour remplacer les préférences sur cet ordinateur.

# Opens the confirmation and labels its destructive action.
general-restore-defaults = Rétablir les valeurs par défaut

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = Rétablir toutes les préférences de l’application sur cet ordinateur ? Vos hôtes, vos projets et vos conversations seront conservés.

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = Annuler

# One of two app preference operations is still writing.
general-app-settings-saving = Enregistrement des préférences…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = Préférences enregistrées.

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = Impossible d’enregistrer les préférences pour le moment.

# The chooser or input file could not be opened.
general-app-settings-read-import = Impossible de lire le fichier de préférences sélectionné.

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = Choisissez un fichier JSON de Paseo valide, de 512 Kio au maximum.

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = Impossible de lire le fichier de préférences actuel. Il a été conservé intact.

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = Impossible d’écrire les préférences. Les paramètres précédents restent en vigueur.
