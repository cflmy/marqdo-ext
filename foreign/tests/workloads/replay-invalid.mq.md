---
import:
  foreign_tools: "@foreign"
---

# @exec replay-invalid

## main

`params()`

以下都是纯数据比较，不申请外联权限；非法输入与正常内容差异必须区分。

**结果 = [foreign_tools.比较记录({}, []), foreign_tools.比较记录("", []), foreign_tools.比较记录("", ""), foreign_tools.比较记录("abc", "abc"), foreign_tools.比较记录([], {}), foreign_tools.比较记录([], ""), foreign_tools.比较记录([], "abc"), foreign_tools.比较记录({}, {}), foreign_tools.比较记录([], [])]**

`return 结果`
