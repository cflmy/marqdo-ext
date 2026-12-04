---
import:
  ai: "@ai"
---

# @exec limits_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}**

**选项 = {config: 配置, limits: {max_tokens: 32, temperature: 0.0, max_output_bytes: 1024, max_response_bytes: 16384}}**

**上下文 = [{kind: "rule", text: "只能在给定候选编号中选择。"}]**

**输入 = {task: "选择相关章节"}**

`return ai.select(上下文, 输入, ["k1", "k2", "k3"], 选项)`
