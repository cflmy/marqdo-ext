---
import:
  foreign_tools: "@foreign"
---

# @exec timeout-call

## @knowledge Python 慢脚本

```python
import time
time.sleep(20)
```

## main

`params()`

类型化调用超时是宿主错误。

**值 = foreign_tools.调用(ref("#python-慢脚本"), None)**

`return 值`
