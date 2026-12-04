---
import:
  ai: "@ai"
---

# @exec input_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}**

**选项 = {config: 配置}**

`return ai.infer([], {n: 123456789012345678901234567890}, {type: "object"}, 选项)`
