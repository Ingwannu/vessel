## Settings › Plugins (ADR 0115): a machine's plugins, in Paseo's words
## (settings.plugins.*) with "machine" for its "host", as the page's
## section says them. $id is an installation id such as "night".

# Section heading above the page's cards; keep short. No values.
plugins-title = プラグイン

# Warning title at the top of the page. No values.
plugins-trusted-title = 信頼できるプラグインだけを使用してください

# Warning text under its title. No values.
plugins-trusted-description = プラグインはこのマシンでサンドボックスなしに実行されます。信頼できるコードだけをインストールしてください。

# Row title of the machine-wide switch; keep short. No values.
plugins-global-title = プラグインを有効にする

# Hint under the machine-wide switch. No values.
plugins-global-hint = 設定済みのすべてのプラグインに適用されます

# Label above the install field; keep short. No values.
plugins-source-label = プラグインのソース

# Placeholder of the install field: the one source this protocol installs. No values.
plugins-source-placeholder = このマシンのフォルダー（~/… または /…）

# Button that installs the field's source; keep short. No values.
plugins-install = プラグインをインストール

# The install button while it installs; keep short. No values.
plugins-installing = インストール中...

# Status badge of a running plugin; keep short. No values.
plugins-status-running = 実行中

# Status badge of a disabled plugin; keep short. No values.
plugins-status-disabled = 無効

# Status badge of a plugin that could not start; keep short. No values.
plugins-status-failed = 失敗

# A row's "…" menu: its name, and its title as a sheet on a phone. $id is the installation.
plugins-menu = { $id } の操作

# Spoken name of a row's switch while the plugin is off: what pressing it does.
plugins-switch-enable = { $id }：有効にする

# Spoken name of a row's switch while the plugin is on.
plugins-switch-disable = { $id }：無効にする

# Menu row that reloads a plugin from disk; keep short. No values.
plugins-reload = 再読み込み

# The reload row while it reloads; keep short. No values.
plugins-reloading = 再読み込み中…

# Status and reload action for an open plugin settings document.
plugins-document-loading = 設定を読み込み中...

# Inline status while the chosen plugin setting is being saved. Keep short. No values.
plugins-document-saving = 設定を保存中…

# Inline warning when the plugin settings document cannot be opened. No values.
plugins-document-invalid = 設定ドキュメントを読み込めませんでした。

# Button that reads the current values and revision from the plugin host. Keep short. No values.
plugins-document-reload = 設定を再読み込み

# Menu row, and the confirmation's button, that removes a plugin; keep short. No values.
plugins-remove = 削除

# The remove row while it removes; keep short. No values.
plugins-removing = 削除中...

# Menu row that opens a plugin's logs; keep short. No values.
plugins-logs = ログ

# Note after an install. $id is the installation made.
plugins-installed = { $id } をインストールしました

# Note after a reload.
plugins-reloaded = { $id } を再読み込みしました

# Note after a plugin's switch was turned on.
plugins-enabled = { $id } を有効にしました

# Note after a plugin's switch was turned off.
plugins-disabled = { $id } を無効にしました

# Note after a removal.
plugins-removed = { $id } を取り除きました

# Note after a removal was cancelled.
plugins-kept = { $id } を保持しました

# Note after the machine-wide switch was turned on. No values.
plugins-global-enabled = プラグインを有効にしました

# Note after the machine-wide switch was turned off. No values.
plugins-global-disabled = プラグインを無効にしました

# Title of the removal question.
plugins-remove-title = { $id } を取り除きますか？

# Text of the removal question. No values.
plugins-remove-message = 設定が削除されます。ソースフォルダーは保持されます。

# The removal question's button that keeps the plugin; keep short. No values.
plugins-cancel = キャンセル

# Warning title while the machine is not connected. No values.
plugins-offline-title = プラグインのホストがオフラインです

# Warning text under it. No values.
plugins-offline-description = プラグインを管理するには、このマシンに再接続してください。

# Warning title for a machine whose Vessel predates the plugin calls. No values.
plugins-update-title = このマシンを更新してプラグインを管理

# Shown while the list is first read. No values.
plugins-loading = プラグインを読み込み中…

# Error title when the list could not be read; the reason follows. No values.
plugins-error-title = プラグインを読み込めません

# Button that reads the list again; keep short. No values.
plugins-retry = 再試行

# Shown when nothing is installed. No values.
plugins-empty = 設定済みのプラグインがありません

# A row's source line. $path is the directory on the machine.
plugins-directory = フォルダー：{ $path }

# Title of a plugin's logs dialog.
plugins-logs-title = ログ：{ $id }

# The logs dialog before the first answer. No values.
plugins-logs-loading = ログを読み込み中…

# Button that reads the logs again; keep short. No values.
plugins-logs-refresh = 更新

# The logs' Refresh while it reads; keep short. No values.
plugins-logs-refreshing = 更新中…

# Error title when the logs could not be read; the reason follows. No values.
plugins-logs-error-title = プラグインのログを読み込めません

# The logs dialog when the plugin wrote nothing. No values.
plugins-logs-empty = プラグインはまだ何も出力していません

# Why a call failed: no connection, so nothing was sent. No values.
plugins-problem-offline = マシンに接続されていません。電源が入っていて、Vessel が起動していることを確認してください。

# Why a call failed: the connection dropped while waiting. No values.
plugins-problem-dropped = 応答を受け取る前に接続が切れました。操作は完了している可能性があります。

# Why a call failed: no answer in time. No values.
plugins-problem-timed-out = マシンから時間内に応答がありませんでした。操作は完了している可能性があります。

# Why a call failed: the machine's Vessel has no such call. No values.
plugins-problem-unsupported = このマシンの Vessel は古いバージョンです。この機能を使うには更新してください。

# Why a call failed, when the node gave a code but no words. $code is the wire code, such as "forbidden".
plugins-problem-refused = マシンが操作を拒否しました（{ $code }）。

# A plugin screen whose machine is not connected (Paseo's "Plugin host is offline.", with "host" read as "machine"). No values.
plugins-screen-offline = プラグインのマシンがオフラインです。

# A plugin screen that no running plugin declares (Paseo's words). No values.
plugins-screen-unavailable = このプラグイン画面は利用できません。

# The button that closes a plugin screen (Paseo's "Close plugin"). No values.
plugins-screen-close = プラグインを閉じる

# The tooltip on that button (Paseo's "Close"); the button's name stays "Close plugin". No values.
plugins-screen-close-tip = 閉じる

# The line at the top of a plugin screen on a device without admin. $machine is the machine's name.
plugins-screen-read-only = この設定を変更するには { $machine } の管理者権限が必要です。

plugins-paseo-installations-failed = 設定済みのプラグインを読み込めませんでした

plugins-paseo-catalog-failed = デーモンの拡張カタログを読み込めませんでした

plugins-paseo-empty = このホストにプラグインが見つかりません

plugins-paseo-client-bundle = Electron で利用できるクライアントバンドル

plugins-paseo-daemon-only = デーモン専用プラグイン

plugins-paseo-catalog-entry = デーモンから公開済み

plugins-paseo-back = プラグイン一覧に戻る

plugins-paseo-stdout = 標準出力

plugins-paseo-stderr = 標準エラー出力

plugins-paseo-enable-action = 有効にする

plugins-paseo-disable-action = 無効にする

plugins-paseo-changing = プラグインを変更中…

plugins-paseo-change-refused = デーモンがプラグインの変更を拒否しました。

plugins-paseo-change-unconfirmed = プラグインの変更を確認できませんでした。現在の状態を確認してください。

plugins-paseo-native-host-agents = ホストのエージェント

plugins-paseo-native-workspace-sidebar = ワークスペースの例

plugins-paseo-native-counter = プラグインのカウンター

plugins-paseo-native-list-agents = 選択したホストのエージェントを表示

plugins-paseo-native-agent-count = このホストから取得したエージェント数：{ $count }

plugins-paseo-native-page-count = 最初のページのエージェント数：{ $count }

plugins-paseo-native-increment = RPC カウンター：{ $value }

plugins-paseo-native-choose-workspace = このプラグインパネルを使うには、ワークスペースを開いてください。

plugins-paseo-native-request-pending = デーモンの応答を待っています…

plugins-paseo-native-read-failed = プラグインのリクエストを完了できませんでした。

plugins-paseo-native-projects = プロジェクト

plugins-paseo-native-workspaces = ワークスペース

plugins-paseo-native-choose-project = プロジェクトを選択してください。

plugins-paseo-native-no-projects = このホストにプロジェクトはありません。

plugins-paseo-native-no-workspaces = このプロジェクトにアクティブなワークスペースはありません。

plugins-paseo-native-more = ワークスペースをさらに読み込む

plugins-paseo-market-absolute-path = ホスト上のディレクトリを絶対パスで入力してください。

plugins-paseo-market-activated = このホストでプラグインが有効になりました。

plugins-paseo-market-confirm-host = 信頼してプラグインを有効にする

plugins-paseo-market-confirm-install = 信頼してインストール

plugins-paseo-market-conflict = ホストで設定が変更されました。保存する前に設定を再読み込みしてください。

plugins-paseo-market-directory = ディレクトリからインストール

plugins-paseo-market-display = 表示設定

plugins-paseo-market-display-title = タイトル

plugins-paseo-market-electron = このプラグインの画面と設定は Electron で開いてください。

plugins-paseo-market-empty = このホストのギャラリーにプラグインがありません。

plugins-paseo-market-failed = プラグインのリクエストに失敗しました。

plugins-paseo-market-gallery = プラグインギャラリー

plugins-paseo-market-group = グループ化の基準

plugins-paseo-market-group-none = グループ化しない

plugins-paseo-market-hide-metadata = メタデータを非表示

plugins-paseo-market-host-off = このホストではプラグインが無効です。

plugins-paseo-market-host-trust = プラグインを有効にすると、すべての有効なプラグインがこのホストで信頼済みのコードを実行できます。

plugins-paseo-market-inspect = ディレクトリを確認

plugins-paseo-market-installed = ホストがインストールを確認しました。

plugins-paseo-market-invalid-display = タイトルを 1～40 文字で入力し、表示設定を確認してください。

plugins-paseo-market-open = 開く

plugins-paseo-market-path = ホスト上のディレクトリの絶対パス

plugins-paseo-market-pending = ホストの応答を待っています…

plugins-paseo-market-permission = ホストがアクセスを拒否しました。許可された管理者接続を使用してください。

plugins-paseo-market-reload-failed = プラグインを実行できませんでした。ログを確認してください。

plugins-paseo-market-reloaded = ホストがプラグインを再読み込みしました。

plugins-paseo-market-reviewed = レジストリの審査日

plugins-paseo-market-save = 設定を保存

plugins-paseo-market-saved = 設定を保存しました。

plugins-paseo-market-show-metadata = メタデータを表示

plugins-paseo-market-unavailable = このホストはこのプラグイン機能を提供していません。

plugins-paseo-market-uncertain = ホストが変更を確認できませんでした。必要に応じて再接続し、再試行の前にインストール済みの一覧を更新してください。
