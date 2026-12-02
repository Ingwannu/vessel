## The session's composer: what its controls say on a running session.
## Reference: Paseo composer/agent-controls (AgentControls): a change the
## agent does not take is an error toast; nothing is blocked during a turn.

# Error toast after a running session did not take a change of its model,
# effort, permissions or another option. $reason picks the sentence, by the
# machine's answer. The agent's own words are not shown here (they are the
# machine's, often English); a whole sentence each.
composer-option-refused = { $reason ->
    [busy] エージェントは現在この変更を適用できません。
    [not-offered] この設定はエージェントで利用できなくなりました。別の設定を選んでください。
    [read-only] このデバイスはマシンを表示するだけで、セッションを変更できません。
    [gone] このセッションはマシンで実行されていません。
    [unsupported] このエージェントではセッション実行中に設定を変更できません。
    [unavailable] 変更を送信できませんでした。少し待ってから再試行してください。
   *[other] 変更を適用できませんでした。もう一度お試しください。
    }

## What an agent offers, kept and refreshed behind the list (owner word 28).
## Reference: Paseo's provider snapshot keeps the last list; it shows no
## words when a refresh fails. Ours says so once, quietly, in the list.

# A muted line at the top of the model, effort or permissions list when the
# list shown is the last one kept and asking the machine again failed. One
# sentence; the list still works.
composer-offers-stale = 一覧を更新できませんでした。表示されている情報は古い可能性があります。

# The `/` menu's one line when no command answers what is typed, or the
# agent has offered none (yet). Paseo's agentAutocomplete.noCommands.
composer-commands-empty = コマンドが見つかりません

# The new chat's `/` menu's one line when no session of the chosen agent on
# that machine has said its commands yet (the node reports commands only
# from a running session; the menu shows the last ones kept). One sentence.
composer-commands-unknown = このエージェントのセッションを一度実行すると、コマンドがここに表示されます。

## The composer's attachments (track P's row c). Reference: Paseo's
## composer.attachments and message.attachments words.

# The attach button's name and its menu's title. Paseo's addAttachment.
composer-attach = 添付ファイルを追加
# The attach menu's row that picks an image. Paseo's addImage.
composer-attach-image = 画像を追加
# The attach menu's row that picks any file. Paseo's addFile.
composer-attach-file = ファイルをアップロード
# An attached file's second line when its name has no extension. Paseo's
# message.attachments.file.
composer-file = ファイル
# A pill's second line: the session's agent takes no images.
composer-file-no-images = このエージェントは画像を受け付けません
# A pill's second line: the session's agent takes no audio.
composer-file-no-audio = このエージェントは音声を受け付けません
# A pill's second line: larger than the machine takes for its kind.
composer-file-too-large = ファイルが大きすぎて送信できません
# A pill's second line: an empty file.
composer-file-empty = ファイルが空です
# A pill's second line: more files than one message may carry.
composer-file-too-many = メッセージに添付できるファイル数を超えています
# A pill's second line: the message's images and audio are too large together.
composer-file-inline-total = メッセージに添付できる画像数を超えています
# A pill's second line: an image whose bytes are not its type's.
composer-file-not-its-type = 画像の形式がファイル名の拡張子と一致しません
# A pill's second line: the file changed while it was sent.
composer-file-changed = 送信中にファイルが変更されました
# A pill's second line: the file could not be read on this device.
composer-file-unreadable = ファイルを読み込めませんでした
# A pill's second line: the upload failed; a click tries it again.
composer-file-failed = アップロードに失敗しました。クリックして再試行してください

# Lightbox status and accessible actions (Paseo message.attachments).
# Image viewer action or status; a complete label.
composer-image-loading = 画像を読み込み中…
# Image viewer action or status; a complete label.
composer-image-failed = 画像を読み込めませんでした
# Image viewer action or status; a complete label.
composer-image-close = 画像を閉じる
# Image viewer action or status; a complete label.
composer-image-zoom-in = 拡大
# Image viewer action or status; a complete label.
composer-image-zoom-out = 縮小
# Image viewer action or status; a complete label.
composer-image-reset = 拡大率をリセット

# Toast when the platform file dialog is unavailable or fails.
composer-file-pick-failed = ファイル選択画面を開けませんでした

# Resume failed before upload; the composer retains its files and restores text.
composer-file-wake-failed = セッションを再開できませんでした。添付ファイルは保持されています。

# File and directory autocomplete status; a complete line above the composer.
composer-files-loading = ファイルを読み込み中...

# File and directory autocomplete status; a complete line above the composer.
composer-files-empty = ファイルが見つかりません

# File and directory autocomplete status; a complete line above the composer.
composer-files-failed = ファイルを読み込めませんでした。メンションを編集して再試行してください。

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-browser = ブラウザーの要素

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-review = レビューコメント

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-history = 会話履歴

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-pull = プルリクエストのコンテキスト

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-issue = 課題

# Attachment pill subtitle identifying the source of a context snapshot.
composer-context-plugin = プラグインのリソース

# A new or background session did not provide attachment capabilities in time.
composer-file-capabilities-failed = エージェントが受け付ける添付ファイルを確認できませんでした。クリックして再試行してください。

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-paste-image = 画像を貼り付け

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-clipboard-empty = クリップボードに画像がありません

# Native attachment menu action or clipboard acquisition failure; a complete label.
composer-image-format-unsupported = この画像形式はまだ貼り付けられません。PNG、JPEG、GIF、WebP の画像を選んでください。


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-busy = 送信待ちの添付ファイルがあります


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-capacity = コンテキストの添付数が上限を超えています


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-invalid = コンテキストの添付データが無効か、サイズが大きすぎます


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-scope = この添付データは別のワークスペースに属しています


# Context intake rejection, shared by file/browser/review/history/plugin producers.
composer-context-unavailable = 現在、コンテキストを添付できません


# Failed local immutable-byte acquisition or durable manifest write.
composer-file-local-failed = このデバイスに添付ファイルを保存できませんでした。元のファイルは変更されていません。


# Recovered pending-byte retention never authorizes automatic replay.
composer-file-local-recovered = 保持された添付ファイルは、再起動前に送ったメッセージのものかもしれません。送信結果を確認するまで送信できません。


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-not-sent = メッセージを送信できませんでした。準備した添付ファイルは保持されています。


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-preparing = 添付ファイルを準備しています…


# Retained attachment delivery status; uncertainty never authorizes automatic retry.
composer-file-submission-retained = 配信を確認できないため、添付ファイル付きのメッセージを保持しました。自動では再送信しません。


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-retry = このメッセージを再送信


# Attachment delivery status or explicit retry of a request never sent.
composer-file-submission-sending = 保持していた添付ファイル付きメッセージを送信中…

# A sent message's context pill, its second line (Paseo's sent text attachment).
composer-sent-text = テキスト

# A sent message's pill for earlier conversation carried into it.
composer-sent-history = 以前の会話

# A sent message's review pill, its first line.
composer-sent-review = レビュー

# The composer's review pill, the name of its press: it opens the
# workspace's Changes (Paseo's composer.attachments.openReview).
composer-open-review = レビュー添付ファイルを開く

# Accessible name of the composer button that previews an attached browser element.
composer-open-browser-element = ブラウザ要素の添付ファイルを開く

# Accessible name of the composer button that previews an attached pull request item.
composer-open-context = 添付コンテキストを開く

# Accessible name of the composer button that previews an attached conversation history.
composer-open-chat-history = 添付された会話履歴を開く

# A sent review's count of comments, its pill's second line. $count is a number.
composer-sent-comments = コメント { NUMBER($count) } 件

# Retry the captured sent image after its download failed.
composer-image-retry = 画像を再読み込み

# Attachment preparation refused before a prompt was dispatched.
composer-file-submission-upload-blocked = 添付ファイルを準備できませんでした。メッセージは送信されていません。

# The retained message can rejoin the editor only after a definite non-send.
composer-file-submission-edit-draft = 下書きを編集

# Neither draft is replaced if the combined text exceeds the local limit.
composer-file-submission-edit-too-long = 未送信のメッセージと現在の下書きは、結合すると上限を超えます。
