## Contract examples, exercised by the localization tests; not screen copy.
# Welcome sentence. $name is the person's display name.
examples-welcome = 欢迎，{ $name }。
# A whole count sentence. $count is a number, never preformatted text.
examples-sessions = { $count } 个活动会话
# A whole state sentence. $state is one of the selector's choices.
examples-state = { $state ->
    [connecting] 正在连接到你的机器。
   *[ready] 你的机器已就绪。
    }
# Object sentence. $name is a machine name; Korean chooses its particle.
examples-remove = 移除 { $name }。
# Relative time. $count is numeric; $unit is the unit before formatting.
examples-ago = { $unit ->
    [minute] { $count } 分钟前
   *[hour] { $count } 小时前
    }

# Grouped count sentence. $count is numeric; grouping follows the language.
examples-grouped = 共有 { NUMBER($count) } 个会话。
# Calendar date sentence. $date is a valid date, without a time zone.
examples-date = 配对日期：{ DATETIME($date) }
# Local time sentence. $date carries a valid clock reading and the zone label.
examples-time = 配对时间：{ DATETIME($date) }
# Local timestamp sentence. $date carries Gregorian date, clock and zone label.
examples-timestamp = 配对时间：{ DATETIME($date) }
# Future relative time. $count is numeric, with the language's plural rules.
examples-in-minutes = { $count } 分钟后
