# @exec proposed-foreign-spawn

## @knowledge python 标记

```python
import pathlib

pathlib.Path("__MARKER__").write_text("ran", encoding="utf-8")
```

## main

`params()`

本用例只用于 ADR-0080 未接受前的缺口复现：拟议 builtin 尚不存在，静态检查必须在
任何子进程启动前拒绝；标记文件不得出现。

**任务 = foreign.spawn(ref("#python-标记"), None, {mode: "run"})**

`return 任务`
