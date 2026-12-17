
# @exec datetime_ext

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 是闰年

`params(年)`

`return (年 % 4 == 0 and 年 % 100 != 0) or (年 % 400 == 0)`

## 每月天数

`params(年, 月)`

`if 月 == 2`

`if 是闰年(年)`

`return 29`

`end`
`return 28`

`end`
`if 月 == 4 or 月 == 6 or 月 == 9 or 月 == 11`

`return 30`

`end`
`return 31`

## 补零

`params(值, 宽)`

**文 = 文本(值)**

`while 长度(text.codepoints(文)) < 宽`

**文 = "0" + 文**

`end`
`return 文`

## 向下整除

`params(被除数, 除数)`

**q = 被除数 // 除数**

**r = 被除数 % 除数**

`if r < 0`

`return q - 1`

`end`
`return q`

## 日期转天

`params(年, 月, 日)`

Howard Hinnant 算法：把公历日期转换为距 1970-01-01 的整数天数。

**y = 年**

`if 月 <= 2`

**y = y - 1**

`end`
**era = 向下整除(y, 400)**

**yoe = y - era * 400**

**mp = 月 - 3**

`if 月 <= 2`

**mp = 月 + 9**

`end`
**doy = (153 * mp + 2) // 5 + 日 - 1**

**doe = yoe * 365 + yoe // 4 - yoe // 100 + doy**

`return era * 146097 + doe - 719468`

## 天转日期

`params(天)`

**z = 天 + 719468**

**era = 向下整除(z, 146097)**

**doe = z - era * 146097**

**yoe = (doe - doe // 1460 + doe // 36524 - doe // 146096) // 365**

**y = yoe + era * 400**

**doy = doe - (365 * yoe + yoe // 4 - yoe // 100)**

**mp = (5 * doy + 2) // 153**

**d = doy - (153 * mp + 2) // 5 + 1**

**m = mp + 3**

`if mp >= 10`

**m = mp - 9**

`end`
`if m <= 2`

**y = y + 1**

`end`
`return {year: y, month: m, day: d}`

## 星期几

`params(年, 月, 日)`

返回 0=周日, 1=周一, ..., 6=周六。

**天 = 日期转天(年, 月, 日)**

**余 = (天 + 4) % 7**

`if 余 < 0`

**余 = 余 + 7**

`end`
`return 余`

## 第N个周日

`params(年, 月, 序)`

**首日周几 = 星期几(年, 月, 1)**

**首周日 = 1 + (7 - 首日周几) % 7**

`return 首周日 + (序 - 1) * 7`

## 最后周日

`params(年, 月)`

**末日 = 每月天数(年, 月)**

**末日周几 = 星期几(年, 月, 末日)**

`return 末日 - 末日周几`

## 纽约夏令时边界UTC秒

`params(年)`

自 2007 起美国东部夏令时：3 月第 2 个周日 02:00 EST（07:00 UTC）进入 EDT(-4)，
11 月第 1 个周日 02:00 EDT（06:00 UTC）回到 EST(-5)。

**春切日 = 第N个周日(年, 3, 2)**

**秋切日 = 第N个周日(年, 11, 1)**

**春切UTC = 日期转天(年, 3, 春切日) * 86400 + 7 * 3600**

**秋切UTC = 日期转天(年, 11, 秋切日) * 86400 + 6 * 3600**

`return {start_utc: 春切UTC, end_utc: 秋切UTC}`

## 伦敦夏令时边界UTC秒

`params(年)`

欧洲/伦敦夏令时：3 月最后一个周日 01:00 UTC 进入 BST(+1)，10 月最后一个周日 01:00 UTC 回到 GMT(0)。

**春切日 = 最后周日(年, 3)**

**秋切日 = 最后周日(年, 10)**

**春切UTC = 日期转天(年, 3, 春切日) * 86400 + 3600**

**秋切UTC = 日期转天(年, 10, 秋切日) * 86400 + 3600**

`return {start_utc: 春切UTC, end_utc: 秋切UTC}`

## 解析两位数字

`params(点, 起点)`

`if 起点 + 2 > 长度(点)`

`return -1`

`end`
**a = 点[起点] - 48**

**b = 点[起点 + 1] - 48**

`if a < 0 or a > 9 or b < 0 or b > 9`

`return -1`

`end`
`return a * 10 + b`

## 解析四位数字

`params(点, 起点)`

**高 = 解析两位数字(点, 起点)**

**低 = 解析两位数字(点, 起点 + 2)**

`if 高 < 0 or 低 < 0`

`return -1`

`end`
`return 高 * 100 + 低`

## 解析固定偏移秒

`params(时区)`

**点 = text.codepoints(时区)**

`if 长度(点) == 6 and (点[0] == 43 or 点[0] == 45) and 点[3] == 58`

**时 = 解析两位数字(点, 1)**

**分 = 解析两位数字(点, 4)**

`if 时 >= 0 and 时 <= 23 and 分 >= 0 and 分 <= 59`

**秒 = 时 * 3600 + 分 * 60**

`if 点[0] == 45`

**秒 = 0 - 秒**

`end`
`return {ok: true, value: 秒}`

`end`
`end`
`return {ok: false, value: 0}`

## 校验时区

`params(时区)`

`if 类型(时区) != "Text"`

`return 失败("datetime.unknown_timezone", "时区必须是文本")`

`end`
`if 时区 == "UTC" or 时区 == "Asia/Shanghai" or 时区 == "Asia/Tokyo" or 时区 == "America/New_York" or 时区 == "Europe/London"`

`return 成功(时区)`

`end`
**固定 = 解析固定偏移秒(时区)**

`if 固定.ok`

`return 成功(时区)`

`end`
`return 失败("datetime.unknown_timezone", "不支持或未知时区: " + 时区)`

## 时区偏移秒

`params(时区, unix秒)`

给定精确 UTC Unix 秒，返回目标时区的实际偏移秒。

`if 时区 == "UTC"`

`return 0`

`end`
`if 时区 == "Asia/Shanghai"`

`return 28800`

`end`
`if 时区 == "Asia/Tokyo"`

`return 32400`

`end`
**固定 = 解析固定偏移秒(时区)**

`if 固定.ok`

`return 固定.value`

`end`
**天 = 向下整除(unix秒, 86400)**

**年 = 天转日期(天).year**

`if 时区 == "America/New_York"`

**界 = 纽约夏令时边界UTC秒(年)**

`if unix秒 >= 界.start_utc and unix秒 < 界.end_utc`

`return -14400`

`end`
`return -18000`

`end`
`if 时区 == "Europe/London"`

**界 = 伦敦夏令时边界UTC秒(年)**

`if unix秒 >= 界.start_utc and unix秒 < 界.end_utc`

`return 3600`

`end`
`return 0`

`end`
`return 0`

## 格式化偏移

`params(偏移秒)`

`if 偏移秒 == 0`

`return "Z"`

`end`
**符号 = "+"**

**绝对 = 偏移秒**

`if 偏移秒 < 0`

**符号 = "-"**

**绝对 = 0 - 偏移秒**

`end`
**时 = 绝对 // 3600**

**分 = (绝对 % 3600) // 60**

`return 符号 + 补零(时, 2) + ":" + 补零(分, 2)`

## 从UTC秒构造

`params(unix秒, 时区)`

**校 = 校验时区(时区)**

`if not 校.ok`

`return 校`

`end`
**偏移 = 时区偏移秒(时区, unix秒)**

**本地秒 = unix秒 + 偏移**

**天 = 向下整除(本地秒, 86400)**

**日内秒 = 本地秒 - 天 * 86400**

**日 = 天转日期(天)**

**时 = 日内秒 // 3600**

**分 = (日内秒 % 3600) // 60**

**秒 = 日内秒 % 60**

**iso = 补零(日.year, 4) + "-" + 补零(日.month, 2) + "-" + 补零(日.day, 2) + "T" + 补零(时, 2) + ":" + 补零(分, 2) + ":" + 补零(秒, 2) + 格式化偏移(偏移)**

`return 成功({unix: unix秒, zone: 时区, offset_seconds: 偏移, year: 日.year, month: 日.month, day: 日.day, hour: 时, minute: 分, second: 秒, iso: iso})`

## 解析本地部件

`params(内容)`

`if 类型(内容) != "Text"`

`return 失败("datetime.invalid_format", "本地时间必须是 YYYY-MM-DD HH:MM:SS 或 YYYY-MM-DDTHH:MM:SS 文本")`

`end`
**点 = text.codepoints(内容)**

`if 长度(点) != 19 or 点[4] != 45 or 点[7] != 45 or (点[10] != 32 and 点[10] != 84) or 点[13] != 58 or 点[16] != 58`

`return 失败("datetime.invalid_format", "本地时间格式须为 YYYY-MM-DD HH:MM:SS")`

`end`
**年 = 解析四位数字(点, 0)**

**月 = 解析两位数字(点, 5)**

**日 = 解析两位数字(点, 8)**

**时 = 解析两位数字(点, 11)**

**分 = 解析两位数字(点, 14)**

**秒 = 解析两位数字(点, 17)**

`if 年 < 0 or 月 < 1 or 月 > 12 or 日 < 1 or 日 > 每月天数(年, 月) or 时 < 0 or 时 > 23 or 分 < 0 or 分 > 59 or 秒 < 0 or 秒 > 59`

`return 失败("datetime.invalid_date", "本地日期时间数值越界")`

`end`
`return 成功({year: 年, month: 月, day: 日, hour: 时, minute: 分, second: 秒})`

## 候选偏移列表

`params(时区)`

`if 时区 == "America/New_York"`

`return [-14400, -18000]`

`end`
`if 时区 == "Europe/London"`

`return [3600, 0]`

`end`
`return [时区偏移秒(时区, 0)]`

## 解析本地时间

`params(内容, 时区, 歧义 = "reject")`

按指定时区与夏令时规则解析本地墙钟时间：
- 夏令时春切空缺（不存在的本地时间）返回 datetime.nonexistent_local_time；
- 夏令时秋切重叠支持 歧义="reject"（报 datetime.ambiguous_local_time）、"earliest"（较早时刻）或 "latest"（较晚时刻）。

**校区 = 校验时区(时区)**

`if not 校区.ok`

`return 校区`

`end`
`if 歧义 != "reject" and 歧义 != "earliest" and 歧义 != "latest"`

`return 失败("datetime.invalid_ambiguity", "歧义策略仅支持 reject、earliest 或 latest")`

`end`
**部 = 解析本地部件(内容)**

`if not 部.ok`

`return 部`

`end`
**p = 部.value**

**墙钟秒 = 日期转天(p.year, p.month, p.day) * 86400 + p.hour * 3600 + p.minute * 60 + p.second**

**候选偏移 = 候选偏移列表(时区)**

**有效UTC = []**

**i = 0**

`while i < 长度(候选偏移)`

**偏 = 候选偏移[i]**

**试UTC = 墙钟秒 - 偏**

`if 时区偏移秒(时区, 试UTC) == 偏`

**有效UTC = list.append(有效UTC, 试UTC)**

`end`
**i = i + 1**

`end`
`if 长度(有效UTC) == 0`

`return 失败("datetime.nonexistent_local_time", "该本地时间落在夏令时跳变空缺中，不存在对应时刻")`

`end`
`if 长度(有效UTC) == 1`

`return 从UTC秒构造(有效UTC[0], 时区)`

`end`
**早 = 有效UTC[0]**

**晚 = 有效UTC[1]**

`if 晚 < 早`

**暂 = 早**

**早 = 晚**

**晚 = 暂**

`end`
`if 歧义 == "reject"`

`return 失败("datetime.ambiguous_local_time", "该本地时间落在夏令时重叠区间；请显式指定 歧义=\"earliest\" 或 \"latest\"")`

`end`
`if 歧义 == "earliest"`

`return 从UTC秒构造(早, 时区)`

`end`
`return 从UTC秒构造(晚, 时区)`

## 加经过秒

`params(时间值, 秒数)`

按精确物理经过时间（UTC 秒）推进，并按原时区重新格式化（跨 DST 跳变时墙钟小时会变化）。

`if 类型(时间值) != "Map" or not map.has(时间值, "unix") or not map.has(时间值, "zone")`

`return 失败("datetime.invalid_value", "需要由本模块构造的时间对象")`

`end`
`if 类型(秒数) != "Int"`

`return 失败("datetime.invalid_delta", "秒数必须是整数")`

`end`
`return 从UTC秒构造(时间值.unix + 秒数, 时间值.zone)`

## 加日历天

`params(时间值, 天数, 歧义 = "earliest")`

按本地日历天推进（保持墙钟时分秒不变，跨夏令时春切日仅经过 23 小时、秋切日经过 25 小时）。

`if 类型(时间值) != "Map" or not map.has(时间值, "year") or not map.has(时间值, "zone")`

`return 失败("datetime.invalid_value", "需要由本模块构造的时间对象")`

`end`
`if 类型(天数) != "Int"`

`return 失败("datetime.invalid_delta", "天数必须是整数")`

`end`
**新日 = 天转日期(日期转天(时间值.year, 时间值.month, 时间值.day) + 天数)**

**文本时间 = 补零(新日.year, 4) + "-" + 补零(新日.month, 2) + "-" + 补零(新日.day, 2) + " " + 补零(时间值.hour, 2) + ":" + 补零(时间值.minute, 2) + ":" + 补零(时间值.second, 2)**

`return 解析本地时间(文本时间, 时间值.zone, 歧义)`

## 转换时区

`params(时间值, 目标时区)`

`if 类型(时间值) != "Map" or not map.has(时间值, "unix")`

`return 失败("datetime.invalid_value", "需要由本模块构造的时间对象")`

`end`
`return 从UTC秒构造(时间值.unix, 目标时区)`
