---
import:
  foreign_tools: "@foreign"
---

# @exec guidance

## main

`params()`

错误指引只解释既有错误码，未知码明确失败而不猜测修复。

**已知 = foreign_tools.错误指引("kernel.unavailable")**

**无效任务 = foreign_tools.错误指引("foreign.invalid_task")**

**宿主错误 = foreign_tools.错误指引("host.error")**

**比较非法 = foreign_tools.错误指引("foreign.invalid_comparison")**

**未知 = foreign_tools.错误指引("not.a.real.code")**

`return {known_ok: 已知.ok, known_code: 已知.value.code, has_next: 长度(已知.value.next) > 0, invalid_ok: 无效任务.ok, invalid_code: 无效任务.value.code, host_ok: 宿主错误.ok, host_code: 宿主错误.value.code, comparison_ok: 比较非法.ok, comparison_code: 比较非法.value.code, unknown_ok: 未知.ok, unknown_code: 未知.code}`
