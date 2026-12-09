---
import:
  foreign_tools: "@foreign"
---

# @exec guidance

## main

`params()`

错误指引只解释既有错误码，未知码明确失败而不猜测修复。

**已知 = foreign_tools.错误指引("kernel.unavailable")**

**未知 = foreign_tools.错误指引("not.a.real.code")**

`return {known_ok: 已知.ok, known_code: 已知.value.code, has_next: 长度(已知.value.next) > 0, unknown_ok: 未知.ok, unknown_code: 未知.code}`
