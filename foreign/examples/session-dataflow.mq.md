---
import:
  foreign_tools: "@foreign"
---

# @exec session-dataflow-example

## @knowledge python 加一

```python
import json, sys

envelope = json.load(sys.stdin)
seed = int(envelope["input"]["entries"]["seed"]["decimal"])
print(json.dumps({"type": "map", "entries": {"result": {"type": "int", "decimal": str(seed + 1)}}}))
```

## main

`params()`

把需要共享的值显式传入，每次调用独立返回；不建立持久会话。

**一 = foreign_tools.调用(ref("#python-加一"), {"seed": 41})**

**二 = foreign_tools.调用(ref("#python-加一"), {"seed": 5})**

`return {first: 一.result, second: 二.result}`
