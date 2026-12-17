---
import:
  dt: "@datetime"
---

# @exec datetime_test

## main

**空缺 = dt.解析本地时间("2024-03-10 02:30:00", "America/New_York")**

**重叠默认拒 = dt.解析本地时间("2024-11-03 01:30:00", "America/New_York")**

**重叠早 = dt.解析本地时间("2024-11-03 01:30:00", "America/New_York", "earliest")**

**重叠晚 = dt.解析本地时间("2024-11-03 01:30:00", "America/New_York", "latest")**

**春前 = dt.解析本地时间("2024-03-09 12:00:00", "America/New_York")**

**日历加1天 = dt.加日历天(春前.value, 1)**

**经过加1天 = dt.加经过秒(春前.value, 86400)**

**转上海 = dt.转换时区(春前.value, "Asia/Shanghai")**

**未知区 = dt.解析本地时间("2024-03-09 12:00:00", "Mars/Olympus")**

`return {空缺码: 空缺.code, 重叠拒码: 重叠默认拒.code, 重叠差秒: 重叠晚.value.unix - 重叠早.value.unix, 日历跨春切秒: 日历加1天.value.unix - 春前.value.unix, 日历ISO: 日历加1天.value.iso, 经过ISO: 经过加1天.value.iso, 上海ISO: 转上海.value.iso, 未知区码: 未知区.code}`
