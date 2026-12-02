## Review comments on the Changes diff (ADR 0124). Reference: Paseo's
## review.comment words (review/surface.tsx, review/comment-sheet.tsx).

# The gutter button on a diff line. Keep short.
review-add = 添加 review 评论
# A comment's pencil button.
review-edit = 编辑 review 评论
# A comment's bin button.
review-delete = 删除 review 评论
# The editor's name and the narrow sheet's title.
review-label = Review 评论
# The empty editor.
review-placeholder = 留下评论
# The editor's Cancel button. Keep short.
review-cancel = 取消
# Cancel's name for assistive technology.
review-cancel-accessibility = 取消 review 评论
# The inline editor's save button. Keep short.
review-save = 评论
# The save button's name for assistive technology.
review-save-accessibility = 保存 review 评论
# The narrow sheet's save button. Keep short.
review-sheet-save = 保存
# Under the editor when the comment is past its bound; the save button is off.
review-too-long = 每条评论最多可包含 16 KiB。
# The button over the Changes list; count is the comments the review holds.
review-feedback-send = 发送反馈（{ NUMBER($count) } 条）
# The button while the review is on its way.
review-feedback-sending = 正在发送反馈（{ NUMBER($count) } 条）
# The chooser's title when several agents could take the review.
review-feedback-choose = 选择智能体
# The toast once the review was sent.
review-feedback-sent = 已向 { $recipient } 发送反馈
# Why the button is off: no agent in this workspace.
review-feedback-no-agents = 请在此工作区打开智能体标签页以发送反馈。
# Why the button is off: the machine is not connected.
review-feedback-disconnected = 请连接到主机以发送反馈。
# Why the button is off: no comment's line is in the diff.
review-feedback-no-context = 保存的评论不再匹配此差异。
# The send failed.
review-feedback-failed = 发送反馈失败。请重试。
# The words sent to the agent with the review.
review-feedback-prompt = 请处理此代码审查。
