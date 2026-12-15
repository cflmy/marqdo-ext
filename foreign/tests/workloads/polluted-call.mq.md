---
import:
  foreign_tools: "@foreign"
---

# @exec polluted-call

## @knowledge Python 污染 stdout

```python
import json

print("noise")
print(json.dumps({"type": "int", "decimal": "42"}))
```

## main

`params()`

stdout 有日志或尾随内容时，类型化调用必须失败。

**值 = foreign_tools.调用(ref("#python-污染-stdout"), None)**

`return 值`
