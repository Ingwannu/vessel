## Caller authority for the selected admitted connection. No peer text.

# Neutral loading label while the selected connection’s own grant is requested.
device-authority-loading = 正在检查此连接的权限

# Short button: explicitly read this connection’s effective grant again.
device-authority-retry = 检查权限

# Known non-admin grant: one hint under Device management; never shown for a failed read.
device-authority-denied = 此连接无法管理已配对设备。请使用管理员连接。


# Authority read failed because the selected admission was replaced.
device-authority-changed = 此机器的连接已更改，无法检查权限。请重新检查。

# Authority read failed because its original transport closed.
device-authority-offline = 此机器已断开，无法检查权限。请重新连接后检查。

# The monotonic request source cannot safely allocate another identity.
device-authority-exhausted = 无法安全检查权限。请重新打开应用后重试。

# An invalid self report is refused; no reported grant is retained.
device-authority-invalid = 机器返回了无效响应，无法检查权限。请重试。

# A management control was refused locally because no admin report is current.
device-authority-not-confirmed = 此连接的管理权限尚未确认。请先检查权限，再重试。

# Old/unsupported node recovery; no compatibility admin grant is invented.
device-authority-unsupported = 此机器无法报告连接权限。请更新机器上的 Vessel 后重新连接。

# Authenticated/authorization refusal: this query establishes no grant.
device-authority-refused = 无法检查此连接的权限。请重新连接此机器后重试。

# Temporary failure of this query; never a statement of denied access.
device-authority-unavailable = 暂时无法检查此连接的权限。请重试。

# Short settings row title above the known non-admin explanation.
device-authority-management = 设备管理

# A sent write lost its admission; no success or definite failure is inferred.
# Warning title after a sent operation lost a confirmed result; stay short.
device-authority-uncertain-title = 结果未确认
# Invitation result is unknown after retirement or a local deadline; no credential remains.
device-authority-uncertain-invitation = 无法确认配对链接是否已创建，因此无法安全显示。如有需要，请创建新链接。
# Sent access-removal result is unknown; ask for a manual device-list check before retry.
device-authority-uncertain-revocation = 无法确认访问权限是否已撤销。请先检查已配对设备，再重试。如有需要，请先重新连接。
# Both sent operation kinds have unknown results; one whole recovery sentence for the notice.
device-authority-uncertain-both = 无法确认配对链接是否已创建，也无法确认访问权限是否已撤销。请先检查已配对设备，再重试。如有需要，请重新连接并创建新链接。
