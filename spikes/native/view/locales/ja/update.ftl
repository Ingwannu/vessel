## Updates in the title bar, About and the updated-on-start banner.
## About follows Paseo settings.about, desktop.updates.status and desktop.daemon.logs.
## Title-bar wording keeps the existing Zed-inspired labels. Values are data,
## and every dynamic message is formatted before a frame is drawn.

# Title bar while checking for a build. Keep short.
update-checking = 更新を確認中…

# Title-bar action once a build is ready. Keep short.
update-restart = 再起動して更新

# Title-bar status when an attempt fails. Keep short.
update-failed = 更新に失敗しました

# Title-bar retry action. Keep short.
update-try-again = 再試行

# Settings page title. Keep short.
update-about = アプリ情報

# About: running app's version row title. Keep short.
update-app-version = アプリバージョン

# About: hint below the running version's row title. Keep short.
update-this-device = このデバイス

# About: update status row title. Keep short.
update-app-updates = アプリの更新

# About: check now action. Keep short.
update-check = 確認

# About: check action while waiting. Keep short.
update-checking-short = 確認中...

# About: install action before a newer build is ready. Keep short.
update-update = 更新

# About: a check is running.
update-status-checking = アプリの更新を確認中...

# About: the running build is the newest.
update-status-up-to-date = アプリは最新です。

# About: the attempt failed; the safe explanation is shown below.
update-status-failed = アプリの更新に失敗しました。

# About: no check has been made this run.
update-status-idle = 更新ステータスはまだ確認されていません。

# About: application log row title. Keep short.
update-log-file = ログファイル

# About: open the log folder. Keep short.
update-open-logs = ログを開く

# About and General: copy a folder's path. Keep short.
update-copy-path = パスをコピー

# Frame notice after the log folder path was copied.
update-log-path-copied = ログパスをコピーしました。

# About: no log folder path is known.
update-log-unavailable = ログパスが利用できません

# About: open this build's release notes. Keep short.
update-whats-new = 新機能

# About: hint below the release-notes action.
update-whats-new-hint = このバージョンのリリースノート

# Install confirmation dialog title. Keep short.
update-install-title = デスクトップの更新をインストール

# Install confirmation: this app on this computer will be replaced.
update-install-message = このコンピューターの Vessel を更新します

# Install confirmation action. Keep short.
update-install-confirm = 更新をインストール

# Close install confirmation without installing. Keep short.
update-cancel = キャンセル

# About: automatic-update switch label. Keep short.
update-automatic = 自動更新

# About: effect of disabling automatic checks.
update-automatic-note = オフの場合、手動で確認したときにだけ新しいバージョンを探します。

# About: the development build has no updater.
update-no-updates = この開発ビルドは自動更新できません。

# Dismiss the updated-on-start banner. Keep short.
update-dismiss = 閉じる

# Title-bar progress. $percent is a numeric percentage. Keep short.
update-downloading = 更新をダウンロード中… { NUMBER($percent) }%

# Banner after restarting into a build. $label is its raw release label.
update-updated-to = { $label } に更新しました

# Numbered build display. $label is the release label without v; words such as dev stay data.
update-version = v{ $label }

# About install action for a ready numbered build. $label has no v prefix. Keep short.
# $kind selects a numbered release or a build word such as dev.
update-update-to = { $kind ->
    [numbered] v{ $label } に更新
   *[word] { $label } に更新
    }

# About: a numbered build is downloading. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-downloading = { $kind ->
    [numbered] 更新が見つかりました：v{ $label }。ダウンロード中…
   *[word] 更新が見つかりました：{ $label }。ダウンロード中…
    }

# About: a numbered build is ready. $label has no v prefix.
# $kind selects a numbered release or a build word such as dev.
update-status-ready = { $kind ->
    [numbered] 更新の準備ができました：v{ $label }
   *[word] 更新の準備ができました：{ $label }
    }

# Safe fallback only if message preparation itself fails; diagnostics stay in logs.
update-details-unavailable = 更新情報を利用できません。

# Update failure recovery: check. Diagnostics stay in logs.
update-problem-check = 更新の確認を完了できませんでした。しばらくしてから再試行してください。

# Update failure recovery: feed too large. Diagnostics stay in logs.
update-problem-feed-too-large = 更新情報が大きすぎます。しばらくしてから再試行してください。

# Update failure recovery: feed invalid. Diagnostics stay in logs.
update-problem-feed-invalid = 更新情報を読み込めませんでした。しばらくしてから再試行してください。

# Update failure recovery: feed unverified. Diagnostics stay in logs.
update-problem-feed-unverified = 更新情報を検証できませんでした。アプリは変更されていません。

# Update failure recovery: feed new format. Diagnostics stay in logs.
update-problem-feed-new-format = このアプリは新しい更新形式を読み込めません。最新のバージョンを手動でインストールしてください。

# Update failure recovery: no build. Diagnostics stay in logs.
update-problem-no-build = このデバイスに対応する更新ビルドがありません。

# Update failure recovery: download. Diagnostics stay in logs.
update-problem-download = 更新をダウンロードできませんでした。接続を確認してから再試行してください。

# Update failure recovery: download write. Diagnostics stay in logs.
update-problem-download-write = アプリのフォルダーに更新を保存できませんでした。書き込み権限を確認してから再試行してください。

# Update failure recovery: download integrity. Diagnostics stay in logs.
update-problem-download-integrity = ダウンロードを検証できなかったため、インストールしませんでした。もう一度お試しください。

# Update failure recovery: install write. Diagnostics stay in logs.
update-problem-install-write = アプリを更新版に置き換えられませんでした。フォルダーの書き込み権限を確認してから再試行してください。

# Update failure recovery: unsupported. Diagnostics stay in logs.
update-problem-unsupported = このビルドは自動更新できません。最新のバージョンを手動でインストールしてください。

# Update failure recovery: interrupted. Diagnostics stay in logs.
update-problem-interrupted = 更新が中断されました。もう一度お試しください。

# Update failure recovery: restart. Diagnostics stay in logs.
update-problem-restart = 更新後のアプリを起動できませんでした。Vessel は開いたままです。再起動してみてください。
