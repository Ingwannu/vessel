## Review comments on the Changes diff (ADR 0124). Reference: Paseo's
## review.comment words (review/surface.tsx, review/comment-sheet.tsx).

# The gutter button on a diff line. Keep short.
review-add = レビューコメントを追加
# A comment's pencil button.
review-edit = レビューコメントを編集
# A comment's bin button.
review-delete = レビューコメントを削除
# The editor's name and the narrow sheet's title.
review-label = レビューコメント
# The empty editor.
review-placeholder = コメントを入力
# The editor's Cancel button. Keep short.
review-cancel = キャンセル
# Cancel's name for assistive technology.
review-cancel-accessibility = レビューコメントをキャンセル
# The inline editor's save button. Keep short.
review-save = コメント
# The save button's name for assistive technology.
review-save-accessibility = レビューコメントを保存
# The narrow sheet's save button. Keep short.
review-sheet-save = 保存
# Under the editor when the comment is past its bound; the save button is off.
review-too-long = コメントは 16 KiB 以下にしてください。
# The button over the Changes list; count is the comments the review holds.
review-feedback-send = フィードバックを送信（{ NUMBER($count) } 件）
# The button while the review is on its way.
review-feedback-sending = フィードバックを送信中（{ NUMBER($count) } 件）
# The chooser's title when several agents could take the review.
review-feedback-choose = エージェントを選択
# The toast once the review was sent.
review-feedback-sent = { $recipient } にフィードバックを送信しました
# Why the button is off: no agent in this workspace.
review-feedback-no-agents = フィードバックを送信するには、このワークスペースでエージェントタブを開いてください。
# Why the button is off: the machine is not connected.
review-feedback-disconnected = フィードバックを送信するにはホストに接続してください。
# Why the button is off: no comment's line is in the diff.
review-feedback-no-context = 保存したコメントはこの差分と一致しなくなりました。
# The send failed.
review-feedback-failed = フィードバックを送信できませんでした。もう一度お試しください。
# The words sent to the agent with the review.
review-feedback-prompt = このコードレビューに対応してください。
