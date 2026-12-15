---
import:
  foreign_tools: "@foreign"
---

# @exec run-text-example

## @knowledge python 文本

```python
import sys
sys.stdout.buffer.write("第一行\n第二行\n".encode("utf-8"))
```

## main

`params()`

原始运行保留末尾换行；需要旧 run 成功文本时显式去掉一个 LF 或 CRLF。

**原始 = foreign_tools.运行(ref("#python-文本"), None)**

`return {status: 原始.status, raw: 原始.stdout, text: foreign_tools.去尾换行(原始.stdout), exit_code: 原始.exit_code}`
