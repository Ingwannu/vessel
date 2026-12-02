## New session/workspace creation, shown inline while the draft is pending.
# Provisioning progress. Keep the whole sentence together.
creation-preparing-workspace = 正在准备工作区…
# Agent or shell registration progress.
creation-creating-resource = 正在启动会话…
# Registration succeeded; first-message delivery is a separate stage.
creation-sending-first-message = 正在发送第一条消息…
# No command was sent; retry is safe.
creation-queue-full = 暂时无法发送。请在应用就绪后重试。
# The node has no required creation capability.
creation-unsupported = 此机器暂不支持这种创建会话的方式。
# No side effect was sent to an offline node.
creation-offline = 请连接到选中的机器后重试。
# An explicit node refusal; raw diagnostics are not interpolated here.
creation-refused = 机器拒绝了此步骤。你的草稿仍然保留。
# Side effect may have committed; never invite blind resubmission.
creation-outcome-unknown = 结果确认前连接已断开。请先检查现有会话，再启动新会话。

# Registration is retained after a known first-message refusal.
creation-registered-retry = 会话已创建。请在该会话中重试发送第一条消息。
# Retries delivery to the already-created session.
creation-retry-first-message = 重试发送第一条消息

# Workspace launch and primary action; empty Chat creates only a workspace.
creation-create-workspace = 创建 workspace

# Launch target: a chat, or only a workspace when there is no payload.
creation-launch-chat = 聊天

# Launch target: the node configured shell, distinct from a stored profile.
creation-launch-shell = 空白终端
