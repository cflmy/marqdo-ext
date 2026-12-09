---
import:
  foreign_tools: "@foreign"
---

# @exec invalid

## @knowledge 会写标记的 Python

```python
import json, sys
envelope = json.load(sys.stdin)
path = envelope["input"]["entries"]["marker"]["value"]
with open(path, "w", encoding="utf-8") as handle:
    handle.write("spawned")
print(json.dumps({"type": "int", "decimal": "1"}))
```

## main

`params()`

缺少 code 的任务必须在执行前被拒绝；若校验顺序错误，上面的代码会写出标记文件。

**无效 = foreign_tools.校验任务([{input: {"marker": "__MARKER__"}}])**

**批量 = foreign_tools.批量运行([{input: {"marker": "__MARKER__"}}])**

`return {validate_code: 无效.code, validate_index: 无效.index, batch_code: 批量.code, batch_index: 批量.index}`
