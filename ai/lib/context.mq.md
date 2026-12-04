---
import:
  json: "./json.mq.md"
---

# @exec context

## 用途列表

`params()`

`return ["rule", "knowledge", "observation", "input", "history"]`

## 用途合法

`params(用途)`

**允许 = 用途列表()**

**下标 = 0**

`while 下标 < 长度(允许)`

`if 允许[下标] == 用途`

`return true`

`end`
**下标 = 下标 + 1**

`end`
`return false`

## 来源合法

`params(来源)`

**类别 = 类型(来源)**

`if 类别 != "Map"`

`return {ok: false, message: "source 必须是 Map"}`

`end`
**键 = map.keys(来源)**

**下标 = 0**

`while 下标 < 长度(键)`

**名 = 键[下标]**

`if 名 != "label" and 名 != "module_id" and 名 != "unit_id" and 名 != "source_digest" and 名 != "span"`

`return {ok: false, message: "source 未知字段 " + 名}`

`end`
`if 名 != "span"`

`if 类型(map.get(来源, 名)) != "Text"`

`return {ok: false, message: "source." + 名 + " 必须是 Text"}`

`end`
`if 长度(text.codepoints(map.get(来源, 名))) > 512`

`return {ok: false, message: "source." + 名 + " 过长"}`

`end`
`end`
**下标 = 下标 + 1**

`end`
`if map.has(来源, "span")`

**范围 = map.get(来源, "span")**

`if 类型(范围) != "Map"`

`return {ok: false, message: "source.span 必须是 Map"}`

`end`
`if not map.has(范围, "start") or not map.has(范围, "end")`

`return {ok: false, message: "source.span 需要 start 与 end"}`

`end`
`if 类型(map.get(范围, "start")) != "Int" or 类型(map.get(范围, "end")) != "Int"`

`return {ok: false, message: "source.span 端点必须是 Int"}`

`end`
`if map.get(范围, "start") < 0 or map.get(范围, "end") < map.get(范围, "start")`

`return {ok: false, message: "source.span 范围非法"}`

`end`
`end`
`return {ok: true}`

## 校验单项

`params(项)`

**类别 = 类型(项)**

`if 类别 != "Map"`

`return {ok: false, message: "context 项必须是 Map"}`

`end`
**键 = map.keys(项)**

**下标 = 0**

`while 下标 < 长度(键)`

**名 = 键[下标]**

`if 名 != "kind" and 名 != "text" and 名 != "source"`

`return {ok: false, message: "context 项未知字段 " + 名}`

`end`
**下标 = 下标 + 1**

`end`
`if not map.has(项, "kind") or not map.has(项, "text")`

`return {ok: false, message: "context 项需要 kind 与 text"}`

`end`
**用途 = map.get(项, "kind")**

`if 类型(用途) != "Text"`

`return {ok: false, message: "context.kind 必须是 Text"}`

`end`
`if not 用途合法(用途)`

`return {ok: false, message: "不支持的 context.kind " + 用途}`

`end`
**正文 = map.get(项, "text")**

`if 类型(正文) != "Text"`

`return {ok: false, message: "context.text 必须是 Text"}`

`end`
`if 长度(正文) == 0`

`return {ok: false, message: "context.text 不能为空"}`

`end`
`if map.has(项, "source")`

`return 来源合法(map.get(项, "source"))`

`end`
`return {ok: true}`

## 校验上下文

`params(上下文)`

**类别 = 类型(上下文)**

`if 类别 != "List"`

`return {ok: false, code: "ai.input_invalid", message: "context 必须是 List"}`

`end`
`if 长度(上下文) > 64`

`return {ok: false, code: "ai.input_invalid", message: "context 项数超过 64"}`

`end`
**下标 = 0**

`while 下标 < 长度(上下文)`

**检查 = 校验单项(上下文[下标])**

`if not 检查.ok`

`return {ok: false, code: "ai.input_invalid", message: 检查.message}`

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true}`

## 用途与文本

`params(项)`

模型只看到用途标签、正文与不泄漏路径的短来源标签。

**结果 = {"kind": map.get(项, "kind"), "text": map.get(项, "text")}**

`if map.has(项, "source")`

**来源 = map.get(项, "source")**

`if map.has(来源, "label")`

**结果 = map.set(结果, "source_label", map.get(来源, "label"))**

`end`
`end`
`return 结果`

## 投影

`params(上下文)`

**结果 = []**

**下标 = 0**

`while 下标 < 长度(上下文)`

**结果 = list.append(结果, 用途与文本(上下文[下标]))**

**下标 = 下标 + 1**

`end`
`return 结果`
