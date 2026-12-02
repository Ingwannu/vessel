## Import sheet. Reference: Paseo i18n importSession (resources/en.ts
## 401-438, ko.ts 405-442) and the host chooser (hosts/host-chooser.tsx).
## $host is a machine's name; $provider is an agent's name, such as Codex.

# The sheet's title, and the new-session page's button that opens it.
history-title = セッションをインポート
# The sheet's first page when no machine is in context: choose one.
history-choose-host = ホストからインポート
# Placeholder of the first page's search over machines.
history-search-hosts = ホストを検索...
# The first page when no machine matches its search.
history-no-hosts = 一致するホストがありません
# Shown when no machine is connected.
history-connect-host = セッションをインポートするにはホストに接続してください
# Placeholder of the sheet's search over the listed sessions.
history-search = セッションを検索...
# The line under the title when the list covers the whole machine.
history-scope-host = { $host } のセッション
# The line under the title when the list covers the current folder only.
history-scope-workspace = このワークスペース
# The small button beside "This workspace": list the whole machine. Keep short.
history-show-all = すべて表示
# The provider filter's choice that shows every agent. Keep short.
history-filter-all = すべて
# Title of the provider filter's list on a phone.
history-filter-title = プロバイダーで絞り込み
# Accessible name of the provider filter; $provider is the choice in effect.
history-filter-label = 絞り込み：{ $provider }
# The header's refresh button: its tooltip and accessible name.
history-refresh = セッションを更新
# Shown while the first sessions are read.
history-loading = 最近のセッションを読み込み中...
# The machine has no agent that can list its sessions.
history-no-providers = インポート可能なプロバイダーが有効になっていません。
# One agent's sessions could not be read; a Retry button follows.
history-failed-provider = { $provider } のセッションを読み込めませんでした
# The button that reads one failed agent again. Keep short.
history-retry = 再試行
# The pressed session could not be imported.
history-failed-import = 選択したセッションをインポートできませんでした。
# The button after the list that shows more sessions. Keep short.
history-more = さらに読み込む
# A listed session without a title.
history-untitled = 無題のセッション
# A listed session whose prompts the machine did not read (the line under its title).
history-no-prompt = プロンプトのプレビューなし
# The pressed row while its session is imported. Keep short.
history-importing = インポート中...
# Empty list: nothing on the machine to import.
history-empty-recent = インポートする最近のセッションがありません。
# Empty list: the search matches nothing.
history-empty-matches = 検索に一致するセッションがありません。
# Empty list: every listed session is already in the app.
history-empty-imported = 最近のセッションはすでにすべてインポートされています。
# Empty list: the filtered agent has no sessions.
history-empty-provider = { $provider } のセッションがありません。

# Import failure: the machine is not connected.
history-offline = 履歴を読むには、このマシンに接続してください。
# Import failure: the request could not be sent.
history-unsent = リクエストを送信できませんでした。もう一度お試しください。
# Import failure: the machine is too old to list sessions (Paseo updateHost).
history-unsupported = セッションをインポートするにはホストを更新してください。
# Import failure: no answer in time.
history-timeout = 履歴の読み込みがタイムアウトしました。更新して再試行してください。
# Import failure: the import may have happened.
history-uncertain = インポートは完了している可能性があります。履歴を更新してから再試行してください。
# Import failure: the machine refused.
history-refused = マシンがリクエストを拒否しました。更新して再試行してください。
# Import failure: not allowed on this connection.
history-forbidden = この接続には会話をインポートする権限がありません。
# Import failure: already open elsewhere.
history-conflict = この会話はすでに別の場所で開かれています。履歴を更新して探してください。
# Import failure: the machine answered nonsense.
history-invalid-reply = マシンから無効な応答が返されました。更新してから再試行してください。
# Import failure: the app ran out of request numbers.
history-exhausted = リクエスト識別子が上限に達しました。アプリを開き直してください。
# Import guard when a saved machine name points to a different node.
history-identity-changed = マシンの識別情報が変わりました。履歴を更新してからインポートしてください。
# A finite retained-history or batch admission limit.
history-capacity = 対象を絞ったフォルダーを選ぶか、一度にインポートする会話を減らしてください。
