## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = この接続の権限を確認中

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = 権限を確認

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = この接続ではペアリング済みのデバイスを管理できません。管理者権限のある接続を使用してください。


# Authority read failed because the selected admission was replaced.
device-authority-changed = マシンとの接続が変わったため、権限を確認できませんでした。もう一度確認してください。

# Authority read failed because its original transport closed.
device-authority-offline = マシンとの接続が切れたため、権限を確認できませんでした。再接続してから確認してください。

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = 安全に権限を確認できませんでした。アプリを開き直して再試行してください。

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = マシンから無効な応答が返されたため、権限を確認できませんでした。もう一度お試しください。

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = この接続の管理者権限が確認されていません。権限を確認してから再試行してください。

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = このマシンは接続の権限を通知できません。マシン側の Vessel を更新して再接続してください。

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = この接続の権限を確認できませんでした。マシンに再接続してから再試行してください。

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = 現在、この接続の権限を確認できません。もう一度お試しください。

# Short settings row title above the known non-admin explanation.
device-authority-management = デバイス管理

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = 結果を確認できませんでした
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = ペアリングリンクが作成されたか確認できないため、安全に表示できません。必要になったら新しいリンクを作成してください。
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = アクセスを取り消せたか確認できません。必要なら再接続し、ペアリング済みのデバイスを確認してから再試行してください。
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = ペアリングリンクが作成されたか、アクセスを取り消せたか確認できません。必要なら再接続し、デバイスを確認してから再試行してください。リンクが必要な場合は新しく作成してください。
