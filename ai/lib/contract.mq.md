---
import:
  json: "./json.mq.md"
---

# @exec contract

本模块是普通 JSON Schema 子集的本地实现：发送请求前拒绝不支持的形态，收到
输出后按同一契约校验。它不是新的 Marqdo ABI，也不执行模型返回的任何内容。

## 允许的类型

`params(类别)`

`return 类别 == "object" or 类别 == "array" or 类别 == "string" or 类别 == "boolean" or 类别 == "integer" or 类别 == "number" or 类别 == "null"`

## 关键字表

`params()`

返回本契约允许的关键字列表（文档与检查共用）。

`return ["type", "properties", "required", "additionalProperties", "items", "enum", "minItems", "maxItems", "minLength", "maxLength", "minimum", "maximum"]`

## 含关键字

`params(契约, 名称)`

`return 允许的名字(契约, 名称, 关键字表())`

## 允许的名字

`params(契约, 名称, 允许)`

**下标 = 0**

`while 下标 < 长度(允许)`

`if 允许[下标] == 名称`

`return true`

`end`
**下标 = 下标 + 1**

`end`
`return false`

## 类型匹配

`params(值, 类别)`

把 JSON Schema 类型名映射到 Marqdo 运行期值类型。

**实际 = 类型(值)**

`if 类别 == "object"`

`return 实际 == "Map"`

`end`
`if 类别 == "array"`

`return 实际 == "List"`

`end`
`if 类别 == "string"`

`return 实际 == "Text"`

`end`
`if 类别 == "boolean"`

`return 实际 == "Bool"`

`end`
`if 类别 == "integer"`

`return 实际 == "Int"`

`end`
`if 类别 == "number"`

`return 实际 == "Int" or 实际 == "Float"`

`end`
`if 类别 == "null"`

`return 实际 == "None"`

`end`
`return false`


## 长度

`params(文本)`

按 Unicode 码点计长，与 JSON Schema 的字符串长度语义一致。

`return 长度(text.codepoints(文本))`

## 检查枚举

`params(契约, 类别)`

**列表 = map.get(契约, "enum")**

`if 类型(列表) != "List"`

`return {ok: false, message: "enum 必须是 List"}`

`end`
`if 长度(列表) == 0`

`return {ok: false, message: "enum 不能为空"}`

`end`
**下标 = 0**

`while 下标 < 长度(列表)`

`if not 类型匹配(列表[下标], 类别)`

`return {ok: false, message: "enum 字面量与 type 不一致"}`

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true}`

## 检查契约

`params(契约, 深度)`

**类别 = 类型(契约)**

`if 类别 != "Map"`

`return {ok: false, message: "契约必须是 Map"}`

`end`
`if 深度 > 16`

`return {ok: false, message: "契约嵌套超过 16 层"}`

`end`
**键 = map.keys(契约)**

**下标 = 0**

`while 下标 < 长度(键)`

`if not 含关键字(契约, 键[下标])`

`return {ok: false, message: "不支持的关键字 " + 键[下标]}`

`end`
**下标 = 下标 + 1**

`end`
`if not map.has(契约, "type")`

`return {ok: false, message: "契约必须显式声明 type"}`

`end`
**声明类型 = map.get(契约, "type")**

`if 类型(声明类型) != "Text"`

`return {ok: false, message: "type 必须是 Text"}`

`end`
`if not 允许的类型(声明类型)`

`return {ok: false, message: "不支持的 type " + 声明类型}`

`end`
**子检查 = 检查类型专用关键字(契约, 声明类型, 深度)**

`if not 子检查.ok`

`return 子检查`

`end`
`if map.has(契约, "enum")`

**枚举检查 = 检查枚举(契约, 声明类型)**

`if not 枚举检查.ok`

`return 枚举检查`

`end`
`end`
`return {ok: true}`

## 检查类型专用关键字

`params(契约, 类别, 深度)`

`if 类别 == "object"`

`return 检查对象契约(契约, 深度)`

`end`
`if 类别 == "array"`

**结果 = 检查数组契约(契约, 深度)**

`return 结果`

`end`
`if 类别 == "string"`

`return 检查字符串契约(契约)`

`end`
`if 类别 == "integer" or 类别 == "number"`

`return 检查数值契约(契约)`

`end`
**键 = map.keys(契约)**

**下标 = 0**

`while 下标 < 长度(键)`

`if 键[下标] != "type" and 键[下标] != "enum"`

`return {ok: false, message: "type " + 类别 + " 不支持关键字 " + 键[下标]}`

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true}`

## 检查对象契约

`params(契约, 深度)`

**键 = map.keys(契约)**

**下标 = 0**

`while 下标 < 长度(键)`

**名 = 键[下标]**

`if 名 != "type" and 名 != "enum" and 名 != "properties" and 名 != "required" and 名 != "additionalProperties"`

`return {ok: false, message: "object 不支持关键字 " + 名}`

`end`
`if 名 == "additionalProperties"`

**附加值 = map.get(契约, "additionalProperties")**

`if 类型(附加值) != "Bool" or 附加值`

`return {ok: false, message: "additionalProperties 只支持 false"}`

`end`
`end`
`if 名 == "properties"`

**属性 = map.get(契约, "properties")**

`if 类型(属性) != "Map"`

`return {ok: false, message: "properties 必须是 Map"}`

`end`
**属性名 = map.keys(属性)**

**位置 = 0**

`while 位置 < 长度(属性名)`

**子检查 = 检查契约(map.get(属性, 属性名[位置]), 深度 + 1)**

`if not 子检查.ok`

`return 子检查`

`end`
**位置 = 位置 + 1**

`end`
`end`
`if 名 == "required"`

**必填 = map.get(契约, "required")**

`if 类型(必填) != "List"`

`return {ok: false, message: "required 必须是 List"}`

`end`
**位置 = 0**

`while 位置 < 长度(必填)`

`if 类型(必填[位置]) != "Text"`

`return {ok: false, message: "required 元素必须是 Text"}`

`end`
**位置 = 位置 + 1**

`end`
`end`
**下标 = 下标 + 1**

`end`
`if not map.has(契约, "properties") and map.has(契约, "required")`

`return {ok: false, message: "required 需要同时声明 properties"}`

`end`
`if map.has(契约, "properties") and map.has(契约, "required")`

**属性 = map.get(契约, "properties")**

**必填 = map.get(契约, "required")**

**位置 = 0**

`while 位置 < 长度(必填)`

`if not map.has(属性, 必填[位置])`

`return {ok: false, message: "required 声明了未定义属性 " + 必填[位置]}`

`end`
**位置 = 位置 + 1**

`end`
`end`
`return {ok: true}`

## 检查数组契约

`params(契约, 深度)`

**键 = map.keys(契约)**

**下标 = 0**

`while 下标 < 长度(键)`

**名 = 键[下标]**

`if 名 != "type" and 名 != "enum" and 名 != "items" and 名 != "minItems" and 名 != "maxItems"`

`return {ok: false, message: "array 不支持关键字 " + 名}`

`end`
**下标 = 下标 + 1**

`end`
`if map.has(契约, "items")`

**子检查 = 检查契约(map.get(契约, "items"), 深度 + 1)**

`if not 子检查.ok`

`return 子检查`

`end`
`end`
**范围检查 = 检查整数关键字(契约, "minItems")**

`if not 范围检查.ok`

`return 范围检查`

`end`
**范围检查 = 检查整数关键字(契约, "maxItems")**

`if not 范围检查.ok`

`return 范围检查`

`end`
`if map.has(契约, "minItems") and map.has(契约, "maxItems")`

`if map.get(契约, "minItems") > map.get(契约, "maxItems")`

`return {ok: false, message: "minItems 大于 maxItems"}`

`end`
`end`
`return {ok: true}`

## 检查字符串契约

`params(契约)`

**键 = map.keys(契约)**

**下标 = 0**

`while 下标 < 长度(键)`

**名 = 键[下标]**

`if 名 != "type" and 名 != "enum" and 名 != "minLength" and 名 != "maxLength"`

`return {ok: false, message: "string 不支持关键字 " + 名}`

`end`
**下标 = 下标 + 1**

`end`
**范围检查 = 检查整数关键字(契约, "minLength")**

`if not 范围检查.ok`

`return 范围检查`

`end`
**范围检查 = 检查整数关键字(契约, "maxLength")**

`if not 范围检查.ok`

`return 范围检查`

`end`
`if map.has(契约, "minLength") and map.has(契约, "maxLength")`

`if map.get(契约, "minLength") > map.get(契约, "maxLength")`

`return {ok: false, message: "minLength 大于 maxLength"}`

`end`
`end`
`return {ok: true}`

## 检查数值契约

`params(契约)`

**键 = map.keys(契约)**

**下标 = 0**

`while 下标 < 长度(键)`

**名 = 键[下标]**

`if 名 != "type" and 名 != "enum" and 名 != "minimum" and 名 != "maximum"`

`return {ok: false, message: "数值类型不支持关键字 " + 名}`

`end`
**下标 = 下标 + 1**

`end`
`if map.has(契约, "minimum")`

`if 类型(map.get(契约, "minimum")) != "Int" and 类型(map.get(契约, "minimum")) != "Float"`

`return {ok: false, message: "minimum 必须是数值"}`

`end`
`end`
`if map.has(契约, "maximum")`

`if 类型(map.get(契约, "maximum")) != "Int" and 类型(map.get(契约, "maximum")) != "Float"`

`return {ok: false, message: "maximum 必须是数值"}`

`end`
`end`
`if map.has(契约, "minimum") and map.has(契约, "maximum")`

`if map.get(契约, "minimum") > map.get(契约, "maximum")`

`return {ok: false, message: "minimum 大于 maximum"}`

`end`
`end`
`return {ok: true}`

## 检查整数关键字

`params(契约, 名称)`

`if not map.has(契约, 名称)`

`return {ok: true}`

`end`
**值 = map.get(契约, 名称)**

`if 类型(值) != "Int"`

`return {ok: false, message: 名称 + " 必须是 Int"}`

`end`
`if 值 < 0`

`return {ok: false, message: 名称 + " 不能为负"}`

`end`
`return {ok: true}`

## 在枚举中

`params(列表, 值)`

**下标 = 0**

`while 下标 < 长度(列表)`

**项 = 列表[下标]**

`if 类型(项) == 类型(值) and 项 == 值`

`return true`

`end`
**下标 = 下标 + 1**

`end`
`return false`

## 校验值

`params(值, 契约)`

按契约校验一个普通 JSON 值；返回 ok true 或 ok false code ai.output_invalid。

**契约检查 = 检查契约(契约, 0)**

`if not 契约检查.ok`

`return {ok: false, code: "ai.contract_unsupported", message: 契约检查.message}`

`end`
`return 校验节点(值, 契约, 0)`

## 校验节点

`params(值, 契约, 深度)`

**声明类型 = map.get(契约, "type")**

`if not 类型匹配(值, 声明类型)`

`return {ok: false, code: "ai.output_invalid", message: "值类型不匹配，期望 " + 声明类型}`

`end`
`if map.has(契约, "enum")`

`if not 在枚举中(map.get(契约, "enum"), 值)`

`return {ok: false, code: "ai.output_invalid", message: "值不在 enum 中"}`

`end`
`end`
`if 声明类型 == "object"`

`return 校验对象(值, 契约, 深度)`

`end`
`if 声明类型 == "array"`

`return 校验数组(值, 契约, 深度)`

`end`
`if 声明类型 == "string"`

`return 校验字符串(值, 契约)`

`end`
`if 声明类型 == "integer" or 声明类型 == "number"`

`return 校验数值(值, 契约)`

`end`
`return {ok: true}`

## 校验对象

`params(值, 契约, 深度)`

`if map.has(契约, "required")`

**必填 = map.get(契约, "required")**

**位置 = 0**

`while 位置 < 长度(必填)`

`if not map.has(值, 必填[位置])`

`return {ok: false, code: "ai.output_invalid", message: "缺少必填属性 " + 必填[位置]}`

`end`
**位置 = 位置 + 1**

`end`
`end`
`if map.has(契约, "properties")`

**属性 = map.get(契约, "properties")**

**属性名 = map.keys(属性)**

**位置 = 0**

`while 位置 < 长度(属性名)`

**名 = 属性名[位置]**

`if map.has(值, 名)`

**子检查 = 校验节点(map.get(值, 名), map.get(属性, 名), 深度 + 1)**

`if not 子检查.ok`

`return 子检查`

`end`
`end`
**位置 = 位置 + 1**

`end`
`end`
`if map.has(契约, "additionalProperties")`

`if not map.get(契约, "additionalProperties")`

**键 = map.keys(值)**

**位置 = 0**

`while 位置 < 长度(键)`

`if map.has(契约, "properties")`

`if not map.has(map.get(契约, "properties"), 键[位置])`

`return {ok: false, code: "ai.output_invalid", message: "不允许的属性 " + 键[位置]}`

`end`
`else`
`if true`

`return {ok: false, code: "ai.output_invalid", message: "不允许的属性 " + 键[位置]}`

`end`
`end`
**位置 = 位置 + 1**

`end`
`end`
`end`
`return {ok: true}`

## 校验数组

`params(值, 契约, 深度)`

`if map.has(契约, "minItems")`

`if 长度(值) < map.get(契约, "minItems")`

`return {ok: false, code: "ai.output_invalid", message: "数组元素少于 minItems"}`

`end`
`end`
`if map.has(契约, "maxItems")`

`if 长度(值) > map.get(契约, "maxItems")`

`return {ok: false, code: "ai.output_invalid", message: "数组元素多于 maxItems"}`

`end`
`end`
`if map.has(契约, "items")`

**子契约 = map.get(契约, "items")**

**位置 = 0**

`while 位置 < 长度(值)`

**子检查 = 校验节点(值[位置], 子契约, 深度 + 1)**

`if not 子检查.ok`

`return 子检查`

`end`
**位置 = 位置 + 1**

`end`
`end`
`return {ok: true}`

## 校验字符串

`params(值, 契约)`

**码点长度 = 长度(text.codepoints(值))**

`if map.has(契约, "minLength")`

`if 码点长度 < map.get(契约, "minLength")`

`return {ok: false, code: "ai.output_invalid", message: "字符串短于 minLength"}`

`end`
`end`
`if map.has(契约, "maxLength")`

`if 码点长度 > map.get(契约, "maxLength")`

`return {ok: false, code: "ai.output_invalid", message: "字符串长于 maxLength"}`

`end`
`end`
`return {ok: true}`

## 校验数值

`params(值, 契约)`

`if map.has(契约, "minimum")`

`if 值 < map.get(契约, "minimum")`

`return {ok: false, code: "ai.output_invalid", message: "数值小于 minimum"}`

`end`
`end`
`if map.has(契约, "maximum")`

`if 值 > map.get(契约, "maximum")`

`return {ok: false, code: "ai.output_invalid", message: "数值大于 maximum"}`

`end`
`end`
`return {ok: true}`
