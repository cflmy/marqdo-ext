---
import:
  foreign_tools: "@foreign"
---

# @exec many-limitation

## @knowledge python 标记协调

```python
import json, pathlib, sys, time

envelope = json.load(sys.stdin)
mine = pathlib.Path(envelope["input"]["entries"]["mine"]["value"])
other = pathlib.Path(envelope["input"]["entries"]["other"]["value"])
mine.write_text("ready", encoding="utf-8")
deadline = time.monotonic() + 2
while not other.exists():
    if time.monotonic() > deadline:
        sys.stdout.buffer.write(b"serial-timeout\n")
        sys.exit(9)
    time.sleep(0.02)
sys.stdout.buffer.write(b"overlap\n")
```

## main

`params()`

当前批量实现按顺序阻塞执行。两个任务通过绝对路径标记互相等待：串行时首项等待超时，
第二项才开始并看到第一项标记。此用例记录当前限制，不声称具有并发等价。

**一 = {code: ref("#python-标记协调"), input: {"mine": "__MANY_A__", "other": "__MANY_B__"}}**

**二 = {code: ref("#python-标记协调"), input: {"mine": "__MANY_B__", "other": "__MANY_A__"}}**

**批量 = foreign_tools.批量运行([一, 二])**

`return {batch_ok: 批量.ok, statuses: [批量.value[0].status, 批量.value[1].status], first_exit: 批量.value[0].exit_code, second_stdout: 批量.value[1].stdout}`
