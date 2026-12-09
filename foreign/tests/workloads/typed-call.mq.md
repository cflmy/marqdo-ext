---
import:
  foreign_tools: "@foreign"
---

# @exec typed

## @knowledge Python 翻倍

```python
import json, sys
envelope = json.load(sys.stdin)
value = int(envelope["input"]["entries"]["n"]["decimal"])
print(json.dumps({"type": "int", "decimal": str(value * 2)}))
```

## main

`params()`

用类型化调用读取 Python 计算出的整数；stdout 必须恰好是一个 wire 值。

**值 = foreign_tools.调用(ref("#python-翻倍"), {"n": 21})**

`return {doubled: 值}`
