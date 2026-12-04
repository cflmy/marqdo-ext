---
import:
  ai: "@ai"
---

# @exec credential_missing_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model", credential_env: "MARQDO_AI_ABSENT_TOKEN"}**

**选项 = {config: 配置}**

`return ai.classify([], {text: "x"}, ["方法A", "方法B"], 选项)`
