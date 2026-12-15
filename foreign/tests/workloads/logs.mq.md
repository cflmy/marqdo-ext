---
import:
  foreign_tools: "@foreign"
---

# @exec logs

## @knowledge Python 日志与类型值

```python
import json, sys

sys.stderr.buffer.write(b"log line\n")
print(json.dumps({"type": "int", "decimal": "42"}))
```

## main

`params()`

stderr 日志不污染类型化返回值；原始运行仍保留 stderr。

**值 = foreign_tools.调用(ref("#python-日志与类型值"), None)**

**原始 = foreign_tools.运行(ref("#python-日志与类型值"), None)**

`return {value: 值, status: 原始.status, stderr: 原始.stderr}`
