## Settings General: existing labels and delivery explanations.

# Settings navigation and General page title. Short.
general-title = 一般

# Accessible label for the native Appearance numeric conversation width input.
general-content-width-field = コンテンツの幅（ピクセル）

# Placeholder in that field when the legacy full-window width is selected.
general-content-width-full = 全幅

# Restores the followed default maximum in the Appearance content width row.
general-content-width-reset = 幅をリセット

# Heading over the send preference rows. Short.
general-sending = 送信

# Label of the physical send-key picker; the chord is typed data. Short.
general-send-shortcut = 送信ショートカット

# Label of the default delivery-mode picker. Short.
general-default-send = デフォルトの送信

# Queue delivery-mode choice. Short.
general-queue = キュー

# Steer delivery-mode choice. Short.
general-steer = 指示

# Interrupt delivery-mode choice. Short.
general-interrupt = 中断

# Heading over local preference storage. Short.
general-kept = 保存

# Label of the preference storage row. Short.
general-preferences = 設定

# Status when preferences last only until this app quits. Short.
general-this-launch = 今回の起動中のみ

# Whole hint for queue delivery, including the permission-wait exception.
general-queue-hint = エージェントの作業中に送ったメッセージはキューに入り、現在のターンが終わると送信されます。許可待ちの場合は、ターンを中断して送信します。

# Whole hint for steer delivery, including its unsupported-agent fallback.
general-steer-hint = エージェントの作業中に送ったメッセージは、対応していれば現在のターンに追加されます。対応していない場合は、現在のターンを中断して次のターンを開始します。

# Whole hint for interrupt delivery.
general-interrupt-hint = エージェントの作業中に送ったメッセージは、現在のターンを中断して次のターンを開始します。

# Whole storage hint. $path is a display path; keep its own line.
general-kept-file =
    設定はこのコンピューターに保存され、Vessel の起動時に読み込まれます。
    { $path }

# Whole explanation when this surface has no place to keep preferences.
general-kept-no-place = このコンピューターに保存先がないため、設定は Vessel を閉じるまで保持されます。

# Whole safe explanation; an arbitrary path-discovery diagnostic is not UI text.
general-kept-no-path = 保存先を特定できなかったため、設定は Vessel を閉じるまで保持されます。

# Whole explanation for a newer preferences schema. $path is a display path.
# $version is a numeric schema version, displayed without grouping.
general-kept-newer = { $path } は新しい Vessel（バージョン { NUMBER($version, useGrouping: "false") }）で保存されました。ファイルは変更せず、今回の設定は Vessel を閉じるまで保持します。

# Safe fallback if the typed storage message cannot be prepared before paint.
general-storage-unavailable = 設定の保存情報を取得できません。

# The copied-toast label for the preference file path: "Copied { $label }" (layout-copied; Paseo's copiedLabel pattern, a Vessel-only copy).
general-copied-path-label = 設定ファイルのパス

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
general-kept-unreadable = { $path } を読み込めませんでした（{ $problem ->
        [not-toml] TOML の形式が正しくありません。閉じていない引用符や括弧、`=` のない行を確認してください
        [not-json] JSON の形式が正しくありません
        [unknown-key] 未対応のキーがあります
        [duplicate-key] キーが重複しています
        [missing-key] 必須のキーがありません
        [wrong-token] `token` にはトークンそのものではなく、そのファイルを token = { "{" } file = "…" { "}" } の形式で指定します
        [wrong-value] 値の型が正しくありません
       *[cannot-open] ファイルを開けません。所有者とアクセス権限を確認してください
    }）。設定は Vessel を閉じるまで保持されます。ファイルを修正するか削除してから、Vessel を再起動してください。

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
general-kept-unreadable-field = { $path } を読み込めませんでした（`{ $field }` の値の型が正しくありません）。設定は Vessel を閉じるまで保持されます。ファイルを修正するか削除してから、Vessel を再起動してください。

# Whole unreadable-file recovery. $problem is closed; $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-at = { $path } を読み込めませんでした（{ NUMBER($line, useGrouping: "false") } 行 { NUMBER($column, useGrouping: "false") } 列：{ $problem ->
        [not-toml] TOML の形式が正しくありません。閉じていない引用符や括弧、`=` のない行を確認してください
        [not-json] JSON の形式が正しくありません
        [unknown-key] 未対応のキーがあります
        [duplicate-key] キーが重複しています
        [missing-key] 必須のキーがありません
        [wrong-token] `token` にはトークンそのものではなく、そのファイルを token = { "{" } file = "…" { "}" } の形式で指定します
        [wrong-value] 値の型が正しくありません
       *[cannot-open] ファイルを開けません。所有者とアクセス権限を確認してください
    }）。設定は Vessel を閉じるまで保持されます。ファイルを修正するか削除してから、Vessel を再起動してください。

# Whole wrong-type recovery for a known field. $field names only a reader-approved key.
# $path is a display path.
# $line and $column are numeric source positions, displayed without grouping.
general-kept-unreadable-field-at = { $path } を読み込めませんでした（{ NUMBER($line, useGrouping: "false") } 行 { NUMBER($column, useGrouping: "false") } 列：`{ $field }` の値の型が正しくありません）。設定は Vessel を閉じるまで保持されます。ファイルを修正するか削除してから、Vessel を再起動してください。

# Title of the desktop setup wizard and its Settings General row.
general-setup-title = 初回セットアップ

# Description beside the button that restarts the wizard from Appearance.
general-setup-hint = 外観、プロバイダー、プロジェクト、スマートフォンのペアリングをもう一度設定します

# Settings General button that reopens the wizard, including after completion.
general-setup-reopen = セットアップを再表示

# Button that returns to the wizard after using a linked settings screen.
general-setup-resume = セットアップを再開

# Wizard action for completing setup without visiting the other steps.
general-setup-skip = セットアップをスキップ

# Wizard navigation to the previous step.
general-setup-back = 戻る

# Wizard primary action before the final step.
general-setup-continue = 続ける

# Wizard primary action on the final step, recording completion.
general-setup-finish = 完了

# Wizard step for choosing the visual theme.
general-setup-appearance = 外観

# Wizard step for connecting a Vessel host.
general-setup-machine = ホスト

# Explanation on the step that opens Vessel's existing pairing screen.
general-setup-machine-hint = プロバイダーとプロジェクトを利用するには、Vessel ホストとペアリングします。

# Wizard button that goes to the host pairing screen.
general-setup-machine-action = ホストとペアリング

# Wizard step for reviewing the selected host's providers.
general-setup-providers = プロバイダー

# Explanation on the step that links to the host's Providers settings.
general-setup-providers-hint = 利用できるプロバイダーと、そのログイン手順を確認します。

# Wizard button that opens the host's Providers settings.
general-setup-providers-action = プロバイダー設定を開く

# Wizard step for managing the selected host's projects.
general-setup-projects = プロジェクト

# Explanation on the step that links to existing project management.
general-setup-projects-hint = ホストにプロジェクトフォルダーを追加したり、設定済みのプロジェクトを確認したりできます。

# Wizard button that opens the host's Projects settings.
general-setup-projects-action = プロジェクト設定を開く

# Wizard step for reviewing the selected host's orchestration tools.
general-setup-tools = オーケストレーション

# Explanation on the step that links to the host's Agents settings.
general-setup-tools-hint = ホストがエージェントに提供しているツールを確認します。

# Wizard button that opens the host's Agents settings.
general-setup-tools-action = エージェント設定を開く

# Final desktop wizard step for adding a phone to the selected host.
general-setup-phone = スマートフォン

# Explanation on the step that links to the host's Devices settings.
general-setup-phone-hint = 「デバイス」を開いて、このホストにスマートフォンを招待します。

# Wizard button that opens the host's Devices settings.
general-setup-phone-action = デバイス設定を開く

# Row label identifying the prior app's export, alongside the import action.
general-previous-settings-file = Paseo 設定ファイル

# Row label for the current app's defaults, alongside the restore action.
general-app-settings-defaults = アプリの初期設定

# Button selecting a JSON document exported from the old app settings store.
general-import-previous-settings = 以前の設定をインポート

# Explains where imported settings come from and that they replace local ones.
general-import-previous-hint = Paseo の設定を保存した JSON ファイルを選ぶと、このコンピューターの設定が置き換わります。

# Opens the confirmation and labels its destructive action.
general-restore-defaults = 初期設定に戻す

# Explains the scope of the reset and what it preserves.
general-restore-defaults-hint = このコンピューターのアプリ設定をすべて初期設定に戻しますか？ ホスト、プロジェクト、会話は保持されます。

# Secondary button dismissing the reset confirmation without a write.
general-restore-cancel = キャンセル

# One of two app preference operations is still writing.
general-app-settings-saving = 設定を保存しています…

# Both app preference operations share this positive disk acknowledgement.
general-app-settings-saved = 設定を保存しました。

# The local store or its command queue is unavailable. Nothing has changed.
general-app-settings-unavailable = 現在、設定を保存できません。

# The chooser or input file could not be opened.
general-app-settings-read-import = 選択した設定ファイルを読み込めませんでした。

# The selected file was invalid or over the supported import size.
general-app-settings-invalid-import = 512 KiB 以下の有効な Paseo 設定 JSON ファイルを選んでください。

# The destination has become unreadable and must be preserved.
general-app-settings-read-current = 現在の設定ファイルを読み込めませんでした。ファイルは変更されていません。

# The atomic write did not complete. Keep the displayed settings.
general-app-settings-write-failed = 設定を書き込めませんでした。以前の設定が引き続き使用されます。
