## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = Verificando o acesso desta conexão

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = Verificar acesso

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = Esta conexão não pode gerenciar dispositivos emparelhados. Use uma conexão com permissões de administrador.


# Authority read failed because the selected admission was replaced.
device-authority-changed = Não foi possível verificar o acesso porque a conexão com a máquina mudou. Verifique o acesso novamente.

# Authority read failed because its original transport closed.
device-authority-offline = Não foi possível verificar o acesso porque a máquina foi desconectada. Reconecte-se e verifique novamente.

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = Não foi possível verificar o acesso com segurança. Reabra o aplicativo e tente novamente.

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = Não foi possível verificar o acesso porque a máquina respondeu com dados inválidos. Tente novamente.

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = O acesso de administração desta conexão não foi confirmado. Verifique o acesso antes de tentar novamente.

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = Esta máquina não informa as permissões da conexão. Atualize o Vessel nela e reconecte-se.

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = Não foi possível verificar o acesso desta conexão. Reconecte-se à máquina e tente novamente.

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = Não foi possível verificar o acesso agora. Tente novamente.

# Short settings row title above the known non-admin explanation.
device-authority-management = Gerenciamento de dispositivos

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = Resultado sem confirmação
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = Não foi possível confirmar se um link de emparelhamento foi criado. Não é seguro exibi-lo. Crie um novo link quando precisar.
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = Não foi possível confirmar a revogação do acesso. Confira os dispositivos emparelhados antes de tentar novamente. Reconecte-se se necessário.
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = Não foi possível confirmar se o link de emparelhamento foi criado nem se o acesso foi revogado. Confira os dispositivos emparelhados antes de tentar novamente. Reconecte-se e crie um novo link se necessário.
