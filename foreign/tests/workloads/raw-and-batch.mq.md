---
import:
  foreign_tools: "@foreign"
---

# @exec batch

## @knowledge Python 成功

```python
import json, sys
envelope = json.load(sys.stdin)
value = int(envelope["input"]["entries"]["n"]["decimal"])
print(json.dumps({"type": "int", "decimal": str(value)}))
```

## @knowledge Python 失败

```python
import sys
print("expected failure", file=sys.stderr)
sys.exit(3)
```

## @knowledge Node 原始输出

```javascript
process.stdout.write("node-ok");
```

## main

`params()`

按顺序执行三个任务；中间任务真实失败，但仍保留在结果中。

**成功任务 = {code: ref("#python-成功"), input: {"n": 5}}**

**失败任务 = {code: ref("#python-失败"), input: None}**

**节点任务 = {code: ref("#node-原始输出"), input: None}**

**批量 = foreign_tools.批量运行([成功任务, 失败任务, 节点任务])**

**整理 = foreign_tools.整理结果(批量.value)**

`return {batch_ok: 批量.ok, count: 整理.count, succeeded: 整理.succeeded, failed: 整理.failed, order: [批量.value[0].status, 批量.value[1].status, 批量.value[2].status], failed_exit: 批量.value[1].exit_code, failed_stderr: 批量.value[1].stderr, node_stdout: 批量.value[2].stdout}`
