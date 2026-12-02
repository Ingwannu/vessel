## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = Coller le lien d’association
# Paste-link dialog help, above the link input.
pairing-helper = Collez le lien d’association affiché par votre machine.
# Link input label. Keep short.
pairing-label = Lien d’association
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = Traitez ce lien d’association comme un mot de passe. Toute personne qui le possède peut accéder à cette machine.
# Cancel either pairing dialog. Keep short.
pairing-cancel = Annuler
# Primary action after entering the link. Keep short.
pairing-pair = Associer
# Primary action while the request is running. Keep short.
pairing-busy = Association…
# Confirmation dialog title. Keep short.
pairing-confirm-title = Se connecter à cette machine ?
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = Cette machine pourra exécuter du code dans l’application et accéder à vos autres machines connectées. Ne vous connectez que si vous la reconnaissez.
# Confirmation's machine identity row label. Keep short.
pairing-machine = Machine
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = Empreinte de la clé
# Confirmation's relay row label. Keep short.
pairing-relay = Relais
# Primary action after confirming the machine. Keep short.
pairing-connect = Se connecter

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = Nom de cette machine

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = Utilisez un nom court que vous reconnaîtrez, par exemple pc-maison.

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = La valeur saisie est la clé. Saisissez plutôt un nom court, par exemple pc-maison.

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = La valeur saisie est le lien d’association. Saisissez un nom court ou laissez le champ vide pour utiliser le nom de la machine.

# Name field error when nothing was typed.
pairing-name-empty = Saisissez un nom court, par exemple pc-maison.

# Name field error for the node book naming rules.
pairing-name-invalid = Utilisez des lettres, des chiffres, « . », « _ » et « - », en commençant par une lettre ou un chiffre.

# Name field error when another machine already has that name.
pairing-name-taken = Une autre machine porte déjà ce nom.

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = Collez d’abord un lien d’association.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = Ce lien ne sert pas à l’association. Copiez le lien d’association de votre machine et collez-le ici.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = Ce lien d’association est endommagé. Copiez de nouveau le lien complet depuis votre machine.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = Impossible de lire ce lien d’association. Créez-en un nouveau sur votre machine et réessayez.


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = Ce nom ne peut plus être utilisé. Choisissez-en un autre et réessayez.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = Impossible d’enregistrer cette machine. Vérifiez que l’application peut écrire dans son dossier de configuration, puis créez un nouveau lien d’association et réessayez.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = Impossible de se connecter à cette machine. Vérifiez qu’elle est en marche, puis créez un nouveau lien d’association et réessayez.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = L’association est indisponible dans ce navigateur. Associez la machine depuis l’application de bureau.

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = Impossible d’envoyer la demande. Réessayez.

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] Association à { $name } par connexion directe
   *[relay] Association à { $name } par un relais
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = Laissez vide pour utiliser le nom de la machine
