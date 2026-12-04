---
import:
  ai: "@ai"
---

# @exec credential_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model", credential_env: "MARQDO_AI_TEST_TOKEN"}**

**选项 = {config: 配置}**

**上下文 = [{kind: "rule", text: "只允许在给定标签中选择一个。"}]**

**输入 = {text: "请选择一种方法。"}**

`return ai.classify(上下文, 输入, ["方法A", "方法B"], 选项)`
