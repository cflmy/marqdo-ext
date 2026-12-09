---
import:
  foreign_tools: "@foreign"
---

# @exec python-call

## @knowledge Python 面积

```python
import json, math, sys

envelope = json.load(sys.stdin)
r = int(envelope["input"]["entries"]["r"]["decimal"])
print(json.dumps({"type": "float", "value": math.pi * r * r}))
```

## main

`params()`

调用 Python 计算圆面积；核心负责真实执行与数据转换，本包负责组织调用。

**结果 = foreign_tools.调用(ref("#python-面积"), {"r": 3})**

`return 结果`
