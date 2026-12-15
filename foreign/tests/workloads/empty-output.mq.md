---
import:
  foreign_tools: "@foreign"
---

# @exec empty-output

## @knowledge Python 无输出

```python
pass
```

## @knowledge Python 类型化空值

```python
import json
print(json.dumps({"type": "none"}))
```

## main

`params()`

原始运行允许空输出；类型化调用必须用显式 none 值表示空值。

**原始 = foreign_tools.运行(ref("#python-无输出"), None)**

**空值 = foreign_tools.调用(ref("#python-类型化空值"), None)**

`return {status: 原始.status, stdout: 原始.stdout, stderr: 原始.stderr, none_type: 类型(空值)}`
