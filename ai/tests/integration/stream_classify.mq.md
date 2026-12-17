---
import:
  ai: "@ai"
---

# @exec stream_classify_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}**

**选项 = {config: 配置}**

**上下文 = [{kind: "rule", text: "请选择一种方法。"}]**

**输入 = {text: "比较方法A与方法B"}**

**契约 = {type: "object", properties: {label: {type: "string", enum: ["方法A", "方法B"]}}, required: ["label"], additionalProperties: false}**

`return ai.infer_stream(上下文, 输入, 契约, 选项)`
