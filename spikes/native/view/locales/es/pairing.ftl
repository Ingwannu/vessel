## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = Pegar enlace de emparejamiento
# Paste-link dialog help, above the link input.
pairing-helper = Pega el enlace de emparejamiento que mostró tu equipo.
# Link input label. Keep short.
pairing-label = Enlace de emparejamiento
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = Trata este enlace de emparejamiento como una contraseña. Cualquier persona que lo tenga puede acceder a este equipo.
# Cancel either pairing dialog. Keep short.
pairing-cancel = Cancelar
# Primary action after entering the link. Keep short.
pairing-pair = Emparejar
# Primary action while the request is running. Keep short.
pairing-busy = Emparejando…
# Confirmation dialog title. Keep short.
pairing-confirm-title = ¿Conectarte a este equipo?
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = Este equipo podrá ejecutar código en la aplicación y acceder a tus otros equipos conectados. Conéctate solo si lo reconoces.
# Confirmation's machine identity row label. Keep short.
pairing-machine = Equipo
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = Huella de la clave
# Confirmation's relay row label. Keep short.
pairing-relay = Servidor de retransmisión
# Primary action after confirming the machine. Keep short.
pairing-connect = Conectar

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = Nombre de este equipo

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = Un nombre corto que reconozcas, por ejemplo, equipo-casa.

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = Ese valor es la clave. Escribe un nombre corto, por ejemplo, equipo-casa.

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = Ese valor es el enlace de emparejamiento. Escribe un nombre corto o deja el campo vacío para usar el nombre del equipo.

# Name field error when nothing was typed.
pairing-name-empty = Escribe un nombre corto, por ejemplo, equipo-casa.

# Name field error for the node book naming rules.
pairing-name-invalid = Usa letras, dígitos, «.», «_» y «-», y comienza con una letra o un dígito.

# Name field error when another machine already has that name.
pairing-name-taken = Ya hay otro equipo con ese nombre.

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = Primero pega un enlace de emparejamiento.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = Este enlace no es de emparejamiento. Copia uno de tu equipo y pégalo aquí.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = El enlace de emparejamiento está dañado. Vuelve a copiar el enlace completo desde tu equipo.

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = No se pudo leer este enlace de emparejamiento. Crea otro en tu equipo e inténtalo de nuevo.


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = Este nombre ya no se puede usar. Elige otro e inténtalo de nuevo.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = No se pudo guardar este equipo. Comprueba que la aplicación pueda escribir en su carpeta de configuración. Después, crea otro enlace de emparejamiento e inténtalo de nuevo.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = No se pudo conectar a este equipo. Comprueba que esté en funcionamiento. Después, crea otro enlace de emparejamiento e inténtalo de nuevo.

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = El emparejamiento no está disponible en este navegador. Empareja este equipo desde la aplicación de escritorio.

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = No se pudo enviar. Inténtalo de nuevo.

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] Emparejamiento con { $name } mediante conexión directa
   *[relay] Emparejamiento con { $name } mediante un servidor de retransmisión
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = Deja el campo vacío para usar el nombre del equipo
