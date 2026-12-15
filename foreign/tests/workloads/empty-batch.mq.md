---
import:
  foreign_tools: "@foreign"
---

# @exec empty-batch

## @knowledge Python 翻倍

```python
import json, sys

envelope = json.load(sys.stdin)
value = int(envelope["input"]["entries"]["n"]["decimal"])
print(json.dumps({"type": "int", "decimal": str(value * 2)}))
```

## main

`params()`

空批次不执行任务；结构校验失败也不得启动进程。

**空校验 = foreign_tools.校验任务([])**

**空批量 = foreign_tools.批量运行([])**

**空整理 = foreign_tools.整理结果([])**

**空调用 = foreign_tools.逐项调用(ref("#python-翻倍"), [])**

**坏列表 = foreign_tools.逐项调用(ref("#python-翻倍"), "not-list")**

**坏代码 = foreign_tools.逐项调用(1, [1])**

`return {validate_ok: 空校验.ok, validate_count: 长度(空校验.value), batch_ok: 空批量.ok, batch_count: 长度(空批量.value), summary: 空整理, call_ok: 空调用.ok, call_count: 长度(空调用.value), bad_list_ok: 坏列表.ok, bad_list_code: 坏列表.code, bad_list_index: 坏列表.index, bad_code_ok: 坏代码.ok, bad_code_index: 坏代码.index}`
