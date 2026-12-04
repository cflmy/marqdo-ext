---
import:
  ai: "@ai"
---

# @knowledge 规则库

## 规则

只回答“是”。

# @exec document_cycle

## 计数

`params(文本, 字)`

**点 = text.codepoints(文本)**

**目标 = text.codepoints(字)[0]**

**数 = 0**

**下标 = 0**

`while 下标 < 长度(点)`

`if 点[下标] == 目标`

**数 = 数 + 1**

`end`
**下标 = 下标 + 1**

`end`

`return 数`

## 主流程

`params(端点)`

**`纲 = document.outline()`**

**`读 = document.read(纲.module, "规则")`**

**`配置 = {endpoint: 端点, transport: "tcp", model: "fixture-model"}`**

**`上下文 = [{kind: "rule", text: 读.text}]`**

**`输入 = {text: "规则要求只回答是吗？"}`**

**`结果 = ai.classify(上下文, 输入, ["是", "否"], {config: 配置})`**

**`命中 = 计数(读.text, "是")`**

**`解释 = "规则节选中「是」出现" + 文本(命中) + "次，模型判断为" + 结果.value.label`**

`return [纲.ok, 读.ok, 读.unit, 长度(读.text) > 0, 结果.ok, 结果.value, 命中, 解释]`
