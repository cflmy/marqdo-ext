---
import:
  foreign_tools: "@foreign"
---

# @exec invalid-later

## @knowledge Python 标记

```python
import json, sys

envelope = json.load(sys.stdin)
path = envelope["input"]["entries"]["marker"]["value"]
with open(path, "w", encoding="utf-8") as handle:
    handle.write("spawned")
print("spawned")
```

## main

`params()`

后项缺少 code 时，整批必须在任何进程启动前被拒绝。

**好任务 = {code: ref("#python-标记"), input: {"marker": "__MARKER__"}}**

**坏任务 = {input: None}**

**校验 = foreign_tools.校验任务([好任务, 坏任务])**

**批量 = foreign_tools.批量运行([好任务, 坏任务])**

`return {validate_ok: 校验.ok, validate_code: 校验.code, validate_index: 校验.index, batch_ok: 批量.ok, batch_code: 批量.code, batch_index: 批量.index}`
