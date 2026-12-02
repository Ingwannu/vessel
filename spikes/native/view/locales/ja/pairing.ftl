## Pairing's two dialogs, following Paseo's pair-link modal and host confirmation.
## Reference: Paseo i18n/resources/{en,ko}.ts: pairing.link,
## pairing.hostConfirmation and pairing.securityWarning.
## Paseo calls the same thing a server, daemon and host across the two steps.
## Vessel uses machine in both steps and languages, matching the sidebar,
## Add a machine and the local machine-name field.
# Paste-link dialog title. Keep short.
pairing-title = ペアリングリンクを貼り付け
# Paste-link dialog help, above the link input.
pairing-helper = マシンに表示されたペアリングリンクを貼り付けてください。
# Link input label. Keep short.
pairing-label = ペアリングリンク
# Safety explanation beneath the link input. Keep the whole warning together.
pairing-security-warning = ペアリングリンクはパスワードと同様に扱ってください。リンクを知っている人は、このマシンにアクセスできます。
# Cancel either pairing dialog. Keep short.
pairing-cancel = キャンセル
# Primary action after entering the link. Keep short.
pairing-pair = ペアリング
# Primary action while the request is running. Keep short.
pairing-busy = ペアリング中...
# Confirmation dialog title. Keep short.
pairing-confirm-title = このマシンに接続しますか？
# Safety explanation above the machine's identity. Keep the whole explanation together.
pairing-confirm-description = このマシンはアプリ内でコードを実行し、接続済みの他のマシンにアクセスできます。心当たりのあるマシンだけに接続してください。
# Confirmation's machine identity row label. Keep short.
pairing-machine = マシン
# Confirmation's key fingerprint row label. Keep short.
pairing-fingerprint = 鍵のフィンガープリント
# Confirmation's relay row label. Keep short.
pairing-relay = リレー
# Primary action after confirming the machine. Keep short.
pairing-connect = 接続

# Link input placeholder; keep the pairing URI spelling unchanged.
pairing-link-placeholder = vessel://pair#…

# Persistent label above the local machine name field. Keep short.
pairing-name-label = このマシンの名前

# Help beneath the local name field; the example is not a default value.
pairing-name-hint = home-pc など、見分けやすい短い名前を入力してください。

# Name field error when a fingerprint was entered instead of a name.
pairing-name-is-key = 入力されたのはキーです。代わりに home-pc などの短い名前を入力してください。

# Name field error when a pairing link was entered instead of a name.
pairing-name-is-link = 入力されたのはペアリングリンクです。短い名前を入力するか、空欄にしてマシンの名前を使用してください。

# Name field error when nothing was typed.
pairing-name-empty = home-pc などの短い名前を入力してください。

# Name field error for the node book naming rules.
pairing-name-invalid = 英数字で始め、英数字と「.」「_」「-」を使用してください。

# Name field error when another machine already has that name.
pairing-name-taken = 同じ名前のマシンがすでにあります。

# Link field error if connecting was attempted without a decoded offer.
pairing-paste-first = 先にペアリングリンクを貼り付けてください。

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-wrong-kind = このリンクはペアリング用ではありません。マシンのペアリングリンクをコピーして貼り付けてください。

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-encoding = ペアリングリンクが壊れています。マシンからリンク全体をコピーし直してください。

# Link field error from the typed decoder; no input or diagnostic is echoed.
pairing-link-offer = ペアリングリンクを読み取れませんでした。マシンで新しいリンクを作成して再試行してください。


# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-name = この名前は使用できなくなりました。別の名前を選んで再試行してください。

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-storage = マシンを保存できませんでした。アプリが設定フォルダーに書き込めることを確認し、新しいリンクを作成して再試行してください。

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-connection = マシンに接続できませんでした。マシンが稼働していることを確認し、新しいリンクを作成して再試行してください。

# Connect request failure beside the confirmation form; no host diagnostic is echoed.
pairing-failed-browser = このブラウザーではペアリングできません。デスクトップアプリからペアリングしてください。

# Connect request failure beside the confirmation form: the app did not send the
# request (its link queue was full or stopped), so the same pairing link still works.
pairing-failed-unsent = 送信できませんでした。もう一度お試しください。

# Footer after a successful pairing. $name is the machine name in the sidebar;
# $via is direct or relay. The address is a separate tooltip, never part of this sentence.
pairing-paired = { $via ->
    [direct] { $name } とペアリングし、直接接続しました
   *[relay] { $name } とペアリングし、リレー経由で接続しました
    }

# Empty local-name input hint. Short; an empty value asks for the machine's own name.
pairing-name-placeholder = マシンの名前を使う場合は空欄にする
