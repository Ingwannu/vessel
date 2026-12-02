## Settings › Notifications (ADR 0114): how the app tells you about a
## session, in the page's words with "window" for its "tab".

# Section heading above the session rows; keep short. No values.
notifications-sessions = セッション

# Row label for the alerts select; keep short. No values.
notifications-alerts = セッションの通知

# Hint below the alerts select (Paseo's rule: told unless you are on that session). No values.
notifications-alerts-hint = セッションが終了したときや、入力・承認が必要になったときに通知します。該当セッションを表示している間は通知しません。

# Alerts choice: nothing is told; keep short. No values.
notifications-alerts-off = オフ

# Alerts choice: the system's notification, silent; keep short. No values.
notifications-alerts-system = 通知のみ

# Alerts choice: the sound only; keep short. No values.
notifications-alerts-sound = 通知音のみ

# Alerts choice: notification and sound; keep short. No values.
notifications-alerts-both = 通知と通知音

# Row label for the window-title count switch; keep short. No values.
notifications-title = ウィンドウタイトルに件数を表示

# Hint below the window-title count switch. No values.
notifications-title-hint = 不在中に変更のあったセッション数をウィンドウタイトルに表示します。

# Section heading above the system rows; keep short. No values.
notifications-system = このシステム

# Row label for where system notifications go; keep short. No values.
notifications-delivery = システム通知

# Delivery row on Linux. No values.
notifications-delivery-linux = デスクトップの通知サービスが表示します。

# Delivery row on Windows. No values.
notifications-delivery-windows = Windows の通知として表示します。

# Delivery row, and the test's error, where this build has no system notifications and no sound (macOS, a browser). No values.
notifications-delivery-none = このビルドではシステム通知の表示も通知音の再生もできません。

# Row label for the test button's row; keep short. No values.
notifications-test = 通知をテスト

# Hint below the test row. No values.
notifications-test-hint = 現在の設定でテスト通知を送信します

# Button that sends a test notification; keep short. No values.
notifications-test-send = 送信

# Title of the test system notification. No values.
notifications-test-title = Vessel の通知テスト

# Body of the test system notification. No values.
notifications-test-body = このメッセージが表示されていれば、通知は正常に動作しています。

# Inline Alert title after a test (Paseo's words). No values.
notifications-test-sent = テスト通知を送信しました

# Body of a session notification whose session has no name yet. No values.
notifications-untitled = 無題のセッション

# Inline Alert description after the test was handed to the system (Paseo's words, "Vessel" for "Paseo"). No values.
notifications-test-handed = Vessel がオペレーティングシステムに通知を渡しました。

# Inline Alert description after a Sound only test. No values.
notifications-test-sounded = Vessel がシステムに通知音の再生を要求しました。「通知音のみ」では通知は表示されません。

# Inline Alert title when the test could not be sent (Paseo's words). No values.
notifications-test-failed = テスト通知を送信できません

# Inline Alert description: Linux without a session bus. No values.
notifications-test-no-bus = セッションバスがないため、デスクトップの通知サービスに接続できません。

# Title of a system notification when a session needs a reply or permission.
notifications-session-needs-input = セッションが応答を待っています

# Title of a system notification for a finished session.
notifications-session-finished = セッションが終了しました

# Title of a system notification when a terminal is waiting for input.
notifications-terminal-needs-input = ターミナルが入力を待っています

# Title of a system notification for a finished terminal.
notifications-terminal-finished = ターミナルが終了しました
