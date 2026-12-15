---
import:
  foreign_tools: "@foreign"
---

# @exec timeout-run

## @knowledge Python 慢脚本

```python
import time
time.sleep(20)
```

## main

`params()`

原始运行超时是返回值的 timed_out 状态。

**结果 = foreign_tools.运行(ref("#python-慢脚本"), None)**

`return {status: 结果.status, exit_code: 结果.exit_code, stdout: 结果.stdout, stderr: 结果.stderr, duration_ms: 结果.duration_ms}`
