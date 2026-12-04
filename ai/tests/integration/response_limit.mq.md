---
import:
  ai: "@ai"
---

# @exec response_limit_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}**

**选项 = {config: 配置, limits: {max_response_bytes: 2048}}**

`return ai.select([], {task: "x"}, ["k1"], 选项)`
