---
import:
  foreign_tools: "@foreign"
---

# @exec default-input

## @knowledge Python 输入类型

```python
import json, sys

envelope = json.load(sys.stdin)
value = "none" if envelope["input"] is None else "value"
sys.stdout.buffer.write((value + "\n").encode("utf-8"))
```

## main

`params()`

缺省 input 与显式 None 必须等价；校验结果应把缺省统一为 input，批量执行不得读取缺失字段。

**缺省 = {code: ref("#python-输入类型")}**

**显式 = {code: ref("#python-输入类型"), input: None}**

**校验 = foreign_tools.校验任务([缺省, 显式])**

**批量 = foreign_tools.批量运行([缺省, 显式])**

`return {validate_ok: 校验.ok, all_have_input: map.has(校验.value[0], "input") and map.has(校验.value[1], "input"), default_none: map.get(校验.value[0], "input") == None, batch_ok: 批量.ok, statuses: [批量.value[0].status, 批量.value[1].status], outputs: [批量.value[0].stdout, 批量.value[1].stdout]}`
