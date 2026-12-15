---
import:
  foreign_tools: "@foreign"
---

# @exec typed-batch

## @knowledge Python 大整数翻倍

```python
import json, sys

envelope = json.load(sys.stdin)
if envelope["input"]["type"] != "int":
    sys.stderr.buffer.write(b"expected int\n")
    sys.exit(3)
value = int(envelope["input"]["decimal"]) * 2
print(json.dumps({"type": "int", "decimal": str(value)}))
```

## main

`params()`

同一段代码逐项处理四个输入；超出 2^53 的整数仍保持十进制精度。

**结果 = foreign_tools.逐项调用(ref("#python-大整数翻倍"), [1, 2, 3, 4])**

**大值 = foreign_tools.调用(ref("#python-大整数翻倍"), 9007199254740993)**

`return {ok: 结果.ok, doubled: 结果.value, big: 大值}`
