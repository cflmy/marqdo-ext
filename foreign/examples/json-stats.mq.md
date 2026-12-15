---
import:
  foreign_tools: "@foreign"
  json: "std:data/json"
---

# @exec json-stats-example

## @knowledge python json 统计

```python
import json, sys

envelope = json.load(sys.stdin)
values = [int(item["decimal"]) for item in envelope["input"]["items"]]
payload = json.dumps({"n": len(values), "sum": sum(values)})
sys.stdout.buffer.write(payload.encode("utf-8"))
```

## main

`params()`

命令行程序输出普通 JSON 时，先用原始运行取得 stdout，再用标准库显式解析。

**原始 = foreign_tools.运行(ref("#python-json-统计"), [1, 2, 3, 4])**

**解析 = json.解析(原始.stdout)**

`return {status: 原始.status, ok: 解析.ok, n: 解析.value.n, sum: 解析.value.sum}`
