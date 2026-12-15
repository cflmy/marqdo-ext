---
import:
  foreign_tools: "@foreign"
---

# @exec session-dataflow

## @knowledge Python 加一

```python
import json, sys

envelope = json.load(sys.stdin)
seed = int(envelope["input"]["entries"]["seed"]["decimal"])
print(json.dumps({"type": "map", "entries": {"result": {"type": "int", "decimal": str(seed + 1)}}}))
```

## main

`params()`

用显式输入和返回值替代持久会话；不同调用不共享绑定。

**一 = foreign_tools.调用(ref("#python-加一"), {"seed": 41})**

**二 = foreign_tools.调用(ref("#python-加一"), {"seed": 5})**

**三 = foreign_tools.调用(ref("#python-加一"), {"seed": 41})**

`return {first: 一.result, second: 二.result, independent: 三.result}`
