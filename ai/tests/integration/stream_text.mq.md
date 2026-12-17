---
import:
  ai: "@ai"
---

# @exec stream_text_case

## 主流程

`params(端点)`

**配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}**

**选项 = {config: 配置}**

**上下文 = [{kind: "rule", text: "只回复简短中文。"}]**

**输入 = {text: "打个招呼"}**

**契约 = {type: "string", maxLength: 20}**

`return ai.infer_stream(上下文, 输入, 契约, 选项)`
