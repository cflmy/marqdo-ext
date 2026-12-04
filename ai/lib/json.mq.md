---
import:
  json: "std:data/json"
  bytes: "./bytes.mq.md"
---

# @exec json

## 列表替换

`params(列表, 下标, 值)`

**结果 = []**

**当前 = 0**

`while 当前 < 长度(列表)`

`if 当前 == 下标`

**结果 = list.append(结果, 值)**

`else`
`if true`

**结果 = list.append(结果, 列表[当前])**

`end`
`end`
**当前 = 当前 + 1**

`end`
`return 结果`

## 列表去尾

`params(列表)`

**结果 = []**

**当前 = 0**

**上限 = 长度(列表) - 1**

`while 当前 < 上限`

**结果 = list.append(结果, 列表[当前])**

**当前 = 当前 + 1**

`end`
`return 结果`

## 是空白

`params(码点)`

`return 码点 == 32 or 码点 == 9 or 码点 == 10 or 码点 == 13`

## 键包含

`params(列表, 键)`

**下标 = 0**

`while 下标 < 长度(列表)`

`if 列表[下标] == 键`

`return true`

`end`
**下标 = 下标 + 1**

`end`
`return false`

## 新帧

`params(种类)`

**帧 = {"类": 种类, "态": "v", "键": []}**

`if 种类 == "o"`

**帧 = map.set(帧, "态", "k")**

`end`
`return 帧`

## 设置态

`params(栈, 态)`

**位置 = 长度(栈) - 1**

**顶层 = 栈[位置]**

`return 列表替换(栈, 位置, map.set(顶层, "态", 态))`

## 入键

`params(栈, 键)`

**位置 = 长度(栈) - 1**

**顶层 = 栈[位置]**

**顶层 = map.set(顶层, "键", list.append(map.get(顶层, "键"), 键))**

`return 列表替换(栈, 位置, 顶层)`

## 完成值

`params(栈)`

`if 长度(栈) == 0`

`return 栈`

`end`
`return 设置态(栈, "s")`

## 读字符串

`params(点, 位置)`

从开引号开始读取一个 JSON 字符串字面量；返回结束下标、解码后的文本和错误。

**下标 = 位置 + 1**

**开始 = 下标**

**转义 = false**

**找到 = false**

**结束 = 开始**

`while 下标 < 长度(点) and not 找到`

**码点 = 点[下标]**

`if 转义`

**转义 = false**

**下标 = 下标 + 1**

`else`
`if 码点 == 92`

**转义 = true**

**下标 = 下标 + 1**

`else`
`if 码点 == 34`

**结束 = 下标**

**找到 = true**

`else`
`if true`

**下标 = 下标 + 1**

`end`
`end`
`end`
`end`
`end`
`if not 找到`

`return {ok: false, 结束: 位置 + 1, 文本: "", 错误: "json.invalid"}`

`end`
**原文 = ""**

**偏移 = 开始**

`while 偏移 < 结束`

**原文 = 原文 + text.from_codepoint(点[偏移])**

**偏移 = 偏移 + 1**

`end`
`解码 = json.解析("\"" + 原文 + "\"")`

`if not 解码.ok`

`return {ok: false, 结束: 结束 + 1, 文本: "", 错误: "json.invalid"}`

`end`
`return {ok: true, 结束: 结束 + 1, 文本: 解码.value, 错误: ""}`

## 读字面量

`params(点, 位置)`

**下标 = 位置**

`while 下标 < 长度(点)`

**码点 = 点[下标]**

`if 是空白(码点) or 码点 == 44 or 码点 == 125 or 码点 == 93`

`return 下标`

`end`
**下标 = 下标 + 1**

`end`
`return 下标`

## 顶层开始

`params(点, 下标, 已开始)`

**码点 = 点[下标]**

`if 已开始`

`return {ok: false, 错误: "json.invalid"}`

`end`
`if 码点 == 34`

**读取 = 读字符串(点, 下标)**

`if not 读取.ok`

`return {ok: false, 错误: 读取.错误}`

`end`
`return {ok: true, 下标: 读取.结束, 栈: [], 已开始: true, 错误: ""}`

`end`
`if 码点 == 123`

`if 1 >= 16`

`return {ok: false, 错误: "json.depth"}`

`end`
`return {ok: true, 下标: 下标 + 1, 栈: [新帧("o")], 已开始: false, 错误: ""}`

`end`
`if 码点 == 91`

`if 1 >= 16`

`return {ok: false, 错误: "json.depth"}`

`end`
`return {ok: true, 下标: 下标 + 1, 栈: [新帧("a")], 已开始: false, 错误: ""}`

`end`
**结束 = 读字面量(点, 下标)**

`return {ok: true, 下标: 结束, 栈: [], 已开始: true, 错误: ""}`

## 处理键

`params(点, 下标, 栈)`

**位置 = 长度(栈) - 1**

**顶层 = 栈[位置]**

**种类 = map.get(顶层, "类")**

**码点 = 点[下标]**

`if 码点 == 125 and 种类 == "o"`

`return {ok: true, 下标: 下标 + 1, 栈: 完成值(列表去尾(栈)), 错误: ""}`

`end`
`if 码点 == 34`

**读取 = 读字符串(点, 下标)**

`if not 读取.ok`

`return {ok: false, 错误: 读取.错误}`

`end`
`if 键包含(map.get(顶层, "键"), 读取.文本)`

`return {ok: false, 错误: "json.duplicate"}`

`end`
**栈 = 入键(栈, 读取.文本)**

**栈 = 设置态(栈, "c")**

`return {ok: true, 下标: 读取.结束, 栈: 栈, 错误: ""}`

`end`
`return {ok: false, 错误: "json.invalid"}`

## 处理冒号

`params(点, 下标, 栈)`

**码点 = 点[下标]**

`if 码点 == 58`

`return {ok: true, 下标: 下标 + 1, 栈: 设置态(栈, "v"), 错误: ""}`

`end`
`return {ok: false, 错误: "json.invalid"}`

## 处理值

`params(点, 下标, 栈)`

**位置 = 长度(栈) - 1**

**顶层 = 栈[位置]**

**种类 = map.get(顶层, "类")**

**码点 = 点[下标]**

`if 码点 == 34`

**读取 = 读字符串(点, 下标)**

`if not 读取.ok`

`return {ok: false, 错误: 读取.错误}`

`end`
`return {ok: true, 下标: 读取.结束, 栈: 完成值(栈), 错误: ""}`

`end`
`if 码点 == 123`

`if 长度(栈) >= 16`

`return {ok: false, 错误: "json.depth"}`

`end`
`return {ok: true, 下标: 下标 + 1, 栈: list.append(栈, 新帧("o")), 错误: ""}`

`end`
`if 码点 == 91`

`if 长度(栈) >= 16`

`return {ok: false, 错误: "json.depth"}`

`end`
`return {ok: true, 下标: 下标 + 1, 栈: list.append(栈, 新帧("a")), 错误: ""}`

`end`
`if 码点 == 93 and 种类 == "a"`

`return {ok: true, 下标: 下标 + 1, 栈: 完成值(列表去尾(栈)), 错误: ""}`

`end`
**结束 = 读字面量(点, 下标)**

`return {ok: true, 下标: 结束, 栈: 完成值(栈), 错误: ""}`

## 处理结束

`params(点, 下标, 栈)`

**位置 = 长度(栈) - 1**

**顶层 = 栈[位置]**

**种类 = map.get(顶层, "类")**

**码点 = 点[下标]**

`if 码点 == 44`

`if 种类 == "o"`

`return {ok: true, 下标: 下标 + 1, 栈: 设置态(栈, "k"), 错误: ""}`

`end`
`return {ok: true, 下标: 下标 + 1, 栈: 设置态(栈, "v"), 错误: ""}`

`end`
`if 码点 == 125 and 种类 == "o"`

`return {ok: true, 下标: 下标 + 1, 栈: 完成值(列表去尾(栈)), 错误: ""}`

`end`
`if 码点 == 93 and 种类 == "a"`

`return {ok: true, 下标: 下标 + 1, 栈: 完成值(列表去尾(栈)), 错误: ""}`

`end`
`return {ok: false, 错误: "json.invalid"}`

## 结构检查

`params(文本)`

拒绝重复对象键（同层解码后相同）与超过 16 层的嵌套；其它语法错误交给
std 数据 JSON 解析器报告。

**点 = text.codepoints(文本)**

**长度值 = 长度(点)**

**下标 = 0**

**栈 = []**

**已开始 = false**

**错误 = ""**

`while 下标 < 长度值 and 错误 == ""`

**码点 = 点[下标]**

`if 是空白(码点)`

**下标 = 下标 + 1**

`else`
`if 长度(栈) == 0`

**结果 = 顶层开始(点, 下标, 已开始)**

`if not 结果.ok`

**错误 = 结果.错误**

`else`
`if true`

**下标 = 结果.下标**

**栈 = 结果.栈**

**已开始 = 结果.已开始**

`end`
`end`
`else`
`if true`

**状态 = map.get(栈[长度(栈) - 1], "态")**

`if 状态 == "k"`

**结果 = 处理键(点, 下标, 栈)**

`else`
`if 状态 == "c"`

**结果 = 处理冒号(点, 下标, 栈)**

`else`
`if 状态 == "v"`

**结果 = 处理值(点, 下标, 栈)**

`else`
`if true`

**结果 = 处理结束(点, 下标, 栈)**

`end`
`end`
`end`
`end`
`if not 结果.ok`

**错误 = 结果.错误**

`else`
`if true`

**下标 = 结果.下标**

**栈 = 结果.栈**

`end`
`end`
`end`
`end`
`end`
`end`
`if 错误 != ""`

`return {ok: false, code: 错误, message: "JSON 结构检查失败"}`

`end`
`if 长度(栈) != 0`

`return {ok: false, code: "json.invalid", message: "JSON 结构不完整"}`

`end`
`return {ok: true}`

## 是非有限

`params(值)`

`if 类型(值) != "Float"`

`return false`

`end`
`if 值 != 值`

`return true`

`end`
`return 值 > 1.7976931348623157e308 or 值 < -1.7976931348623157e308`

## 值合法

`params(值, 深度)`

**类别 = 类型(值)**

`if 深度 > 16`

`return {ok: false, message: "JSON 嵌套超过 16 层"}`

`end`
`if 类别 == "Text" or 类别 == "Bool" or 类别 == "None"`

`return {ok: true}`

`end`
`if 类别 == "Int"`

`if 值 > 9007199254740992 or 值 < -9007199254740992`

`return {ok: false, message: "整数超出安全 JSON 范围"}`

`end`
`return {ok: true}`

`end`
`if 类别 == "Float"`

`if 是非有限(值)`

`return {ok: false, message: "浮点值必须有限"}`

`end`
`return {ok: true}`

`end`
`if 类别 == "List"`

`if 长度(值) > 256`

`return {ok: false, message: "List 项数超过 256"}`

`end`
**下标 = 0**

`while 下标 < 长度(值)`

**子检查 = 值合法(值[下标], 深度 + 1)**

`if not 子检查.ok`

`return 子检查`

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true}`

`end`
`if 类别 == "Map"`

**键 = map.keys(值)**

`if 长度(键) > 256`

`return {ok: false, message: "Map 键数超过 256"}`

`end`
**下标 = 0**

`while 下标 < 长度(键)`

**子检查 = 值合法(map.get(值, 键[下标]), 深度 + 1)**

`if not 子检查.ok`

`return 子检查`

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true}`

`end`
`return {ok: false, message: "不支持的值类型 " + 类别}`

## 严格解析

`params(文本, 上限)`

**字节数 = bytes.字节数(文本)**

`if 字节数 > 上限`

`return {ok: false, code: "ai.budget_exceeded", message: "JSON 文本超过字节上限"}`

`end`
**结构 = 结构检查(文本)**

`if not 结构.ok`

`return {ok: false, code: "ai.output_invalid", message: "JSON 结构检查失败: " + 结构.code}`

`end`
**解析 = json.解析(文本)**

`if not 解析.ok`

`return {ok: false, code: "ai.output_invalid", message: "JSON 解析失败: " + 解析.code}`

`end`
**合法 = 值合法(解析.value, 0)**

`if not 合法.ok`

`return {ok: false, code: "ai.output_invalid", message: 合法.message}`

`end`
`return {ok: true, value: 解析.value}`

## 编码

`params(值)`

`return json.格式化(值)`
