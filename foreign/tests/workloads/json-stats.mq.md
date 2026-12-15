---
import:
  foreign_tools: "@foreign"
  json: "std:data/json"
---

# @exec json-stats

## @knowledge Python JSON 统计

```python
import json, sys

envelope = json.load(sys.stdin)
items = envelope["input"]["items"]
values = [int(item["decimal"]) for item in items]
payload = json.dumps({"n": len(values), "sum": sum(values)})
sys.stdout.buffer.write(payload.encode("utf-8"))
```

## main

`params()`

原始运行输出普通 JSON；调用方用 std:data/json 显式解析并检查结果。

**原始 = foreign_tools.运行(ref("#python-json-统计"), [1, 2, 3, 4])**

**解析 = json.解析(原始.stdout)**

`return {status: 原始.status, ok: 解析.ok, n: 解析.value.n, sum: 解析.value.sum}`
