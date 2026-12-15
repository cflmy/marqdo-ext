---
import:
  foreign_tools: "@foreign"
---

# @exec replay-compare-example

## main

`params()`

比较调用方固定的两份脱敏记录，返回首个差异；不读取当前运行日志，也不重新执行。

**期望 = [{channel: "eval", value: 3}, {channel: "get", value: 2}]**

**观察 = [{channel: "eval", value: 3}, {channel: "get", value: 9}]**

**结果 = foreign_tools.比较记录(期望, 观察)**

`return 结果`
