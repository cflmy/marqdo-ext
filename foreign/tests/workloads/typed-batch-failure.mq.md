---
import:
  foreign_tools: "@foreign"
---

# @exec typed-batch-failure

## @knowledge Python 标记与失败

```python
import json, sys
from pathlib import Path

envelope = json.load(sys.stdin)
value = int(envelope["input"]["entries"]["n"]["decimal"])
Path("__MARKER_DIR__").joinpath(f"ran-{value}").write_text("ran", encoding="utf-8")
if value == 2:
    print("expected failure at 2", file=sys.stderr)
    sys.exit(5)
print(json.dumps({"type": "int", "decimal": str(value * 2)}))
```

## main

`params()`

逐项调用在首个失败处中止，后续任务不执行。

**结果 = foreign_tools.逐项调用(ref("#python-标记与失败"), [{"n": 1}, {"n": 2}, {"n": 3}])**

`return 结果`
