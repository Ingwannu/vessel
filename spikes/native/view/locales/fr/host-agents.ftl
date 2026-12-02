## Protocol 49 Agents cards. Descriptions match the Vessel Machines page.

# Title of the selected machine's built-in tool injection switch.
host-agents-tools-title = Activer les outils Vessel
# Hint below that switch describing the work agents can do with the tools.
host-agents-tools-hint = Les agents pourront gérer les worktrees, les agents et les planifications
# Screen-reader name of the tool injection switch.
host-agents-tools-accessible = Ajouter les outils Vessel aux agents
# Inline error when the machine refuses to update the switch.
host-agents-tools-refused = Impossible de mettre à jour les outils Vessel.
# Title of the selected machine's system prompt settings card.
host-agents-prompt-title = Prompt système
# Hint identifying which agent provider receives the prompt.
host-agents-prompt-hint = Ajoute une instruction système aux agents Codex
# Button that opens the system prompt editor.
host-agents-prompt-edit = Modifier
# Title of the dialog for editing the extra instructions.
host-agents-prompt-dialog = Ajouter un prompt système
# Status while the editor is reading the saved prompt from this machine.
host-agents-prompt-loading = Lecture de l’instruction système…
# Example inside an empty system prompt field.
host-agents-prompt-placeholder = Toujours répondre de façon concise.
# Restore the editor draft to the machine's last known saved text.
host-agents-prompt-reset = Réinitialiser
# Button that writes the validated draft to the selected machine.
host-agents-prompt-save = Enregistrer
# Status label while the selected machine processes the save.
host-agents-prompt-saving = Enregistrement…
# Validation message for text outside the prompt's length or character bounds.
host-agents-prompt-invalid = Saisissez au maximum 16 Kio de texte et évitez les caractères de contrôle, sauf les tabulations et les retours à la ligne.
# Inline error when the editor cannot read the saved system prompt.
host-agents-prompt-read-failed = Impossible de lire l’instruction système.
# Inline error when the selected machine declines the prompt write.
host-agents-prompt-save-failed = Impossible d’enregistrer l’instruction système.
# Error for an authenticated device whose grant lacks the Admin permission.
host-agents-forbidden = Les droits d’administration sont requis sur cet appareil pour lire ou modifier ce réglage.

# Selected machine is unreachable. Ask the user to reconnect.
host-agents-offline = Connectez-vous à cette machine pour gérer les agents

# Title of the idle agent cleanup switch.
host-agents-idle-title = Libérer les agents inactifs

# Tooltip explains cleanup and when it is prevented. Preserve the two paragraphs.
host-agents-idle-info = Arrête le processus de l’agent tout en conservant sa conversation. Envoyez un message pour la reprendre.

    Le travail en cours, les notifications en attente et les vérifications de sécurité du fournisseur empêchent le nettoyage.

# Hint for an hour of inactivity, also shown when cleanup is off.
host-agents-idle-default-hint = Libère de la mémoire après une heure d’inactivité.

# Hint for custom cleanup delay. $minutes is the host-reported count.
host-agents-idle-minutes = { NUMBER($minutes) ->
    [one] Libère de la mémoire après une minute d’inactivité.
   *[other] Libère de la mémoire après { $minutes } minutes d’inactivité.
    }

# Node is too old to change this preference.
host-agents-idle-too-old = Le nœud de cette machine est trop ancien pour modifier ce réglage dans l’application. Mettez le nœud à jour pour le modifier ici.

# This device lacks permission to write the cleanup setting.
host-agents-idle-forbidden = Cet appareil ne peut pas modifier les réglages de cette machine.

# Node refused the cleanup change. Invite the user to retry.
host-agents-idle-refused = La machine a refusé la modification. Réessayez.
