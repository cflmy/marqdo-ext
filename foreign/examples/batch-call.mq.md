---
import:
  foreign_tools: "@foreign"
---

# @exec batch-call

## @knowledge Python 翻倍

```python
import json, sys

envelope = json.load(sys.stdin)
value = int(envelope["input"]["entries"]["n"]["decimal"])
print(json.dumps({"type": "int", "decimal": str(value * 2)}))
```

## main

`params()`

按输入顺序执行多个任务并整理真实状态；单项失败不会被静默丢弃。

**任务 = [{code: ref("#python-翻倍"), input: {"n": 2}}, {code: ref("#python-翻倍"), input: {"n": 5}}]**

**批量 = foreign_tools.批量运行(任务)**

`return foreign_tools.整理结果(批量.value)`
