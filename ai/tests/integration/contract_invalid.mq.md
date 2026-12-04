---
import:
  ai: "@ai"
---

# @exec contract_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}**

**选项 = {config: 配置}**

**契约 = {type: "object", properties: {label: {type: "string"}}, oneOf: []}**

`return ai.infer([], {text: "x"}, 契约, 选项)`
