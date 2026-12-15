---
import:
  foreign_tools: "@foreign"
---

# @exec custom-provider

## @knowledge 自定义 Provider

```mocklang
import json, sys

envelope = json.load(sys.stdin)
value = "custom-none" if envelope["input"] is None else "custom-value"
print(json.dumps({"type": "text", "value": value}))
```

## main

`params()`

显式 --kernel 描述文件注册的语言仍通过同一类型化边界执行。

**值 = foreign_tools.调用(ref("#自定义-provider"), None)**

`return {value: 值}`
