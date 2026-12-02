## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = ようこそ、{ $name } さん。
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = 実行中のセッション { $count } 件
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] マシンに接続しています。
   *[ready] マシンの準備ができました。
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = { $name } を削除します。
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { $count } 分前
   *[hour] { $count } 時間前
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = セッションは合計 { NUMBER($count) } 件です。
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = ペアリング日：{ DATETIME($date) }
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = ペアリング時刻：{ DATETIME($date) }
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = ペアリング日時：{ DATETIME($date) }
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { $count } 分後
