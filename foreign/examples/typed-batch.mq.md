---
import:
  foreign_tools: "@foreign"
---

# @exec typed-batch-example

## @knowledge python 翻倍

```python
import json, sys

envelope = json.load(sys.stdin)
value = int(envelope["input"]["decimal"]) * 2
print(json.dumps({"type": "int", "decimal": str(value)}))
```

## main

`params()`

同一段代码按输入顺序逐项调用，全部成功时返回有序结果。

**结果 = foreign_tools.逐项调用(ref("#python-翻倍"), [1, 2, 3, 4])**

`return 结果`
