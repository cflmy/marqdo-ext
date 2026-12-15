---
import:
  foreign_tools: "@foreign"
---

# @exec custom-provider-marker

## @knowledge mocklang 标记

```mocklang
import json, sys
from pathlib import Path

envelope = json.load(sys.stdin)
path = envelope["input"]["entries"]["marker"]["value"]
Path(path).write_text("ran", encoding="utf-8")
print(json.dumps({"type": "text", "value": "ran"}))
```

## main

`params()`

只有通过宿主权限检查后，显式注册的 Provider 才能写标记并返回类型值。

**值 = foreign_tools.调用(ref("#mocklang-标记"), {"marker": "__MARKER__"})**

`return 值`
