---
import:
  foreign_tools: "@foreign"
---

# @exec infrastructure-failure

## @knowledge Python 标记

```python
import json, sys

envelope = json.load(sys.stdin)
path = envelope["input"]["entries"]["marker"]["value"]
with open(path, "w", encoding="utf-8") as handle:
    handle.write("ran")
print("ran")
```

## @knowledge 不存在的 Provider

```missingprovider
print("never")
```

## main

`params()`

解释器缺失等基础设施错误中止整批，不把未执行项伪装为结果。

**一 = {code: ref("#python-标记"), input: {"marker": "__MARKER_A__"}}**

**二 = {code: ref("#不存在的-provider"), input: None}**

**三 = {code: ref("#python-标记"), input: {"marker": "__MARKER_B__"}}**

**批量 = foreign_tools.批量运行([一, 二, 三])**

`return 批量`
