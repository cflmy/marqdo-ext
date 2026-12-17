---
import:
  utf8: "std:text/utf8"
---

# @exec document

## 读文本有界

`params(路径)`

按 64 KiB 页按需增长读取 UTF-8 文件，上限 8 MiB。

**流 = resource.open("file", 路径, ["read"])**

**内存 = memory.new(1, 128)**

**已读 = 0**

**结束 = false**

**错误 = None**

`while not 结束 and 错误 == None`

`if 已读 >= memory.size(内存) * 65536`

`if memory.size(内存) >= 128`

**错误 = {ok: false, code: "document.too_large", message: "文件超过 8 MiB 上限"}**

`else`
`if true`

**旧 = memory.grow(内存, 1)**

`end`
`end`
`end`
`if 错误 == None`

**本次 = resource.read(流, 内存, 已读, memory.size(内存) * 65536 - 已读)**

`if not 本次.ok`

**错误 = 本次**

`else`
`if true`

**已读 = 已读 + 本次.value.count**

`if 本次.value.eof or 本次.value.count == 0`

**结束 = true**

`end`
`end`
`end`
`end`
`end`
**关闭 = resource.close(流)**

`if 错误 != None`

`return 错误`

`end`
`if not 关闭.ok`

`return 关闭`

`end`
`return utf8.解码(内存, 0, 已读)`

## 写文本有界

`params(路径, 内容)`

按实际 UTF-8 字节申请最小 Memory 页数并原子提交写入文件。

**页 = (长度(text.codepoints(内容)) * 4 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
**内存 = memory.new(页, 页)**

**总长 = utf8.编码(内容, 内存, 0)**

**流 = resource.open("file", 路径, ["write"])**

**写 = resource.write(流, 内存, 0, 总长)**

**关 = resource.close(流)**

`if not 写.ok`

`return 写`

`end`
`if not 关.ok`

`return 关`

`end`
`return {ok: true, value: {count: 写.value.count}}`

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 片段文本

`params(点, 起, 止)`

**结果 = ""**

**下标 = 起**

`while 下标 < 止`

**结果 = 结果 + text.from_codepoint(点[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 子串匹配

`params(点, 位置, 子点)`

`if 位置 + 长度(子点) > 长度(点)`

`return false`

`end`
**偏 = 0**

`while 偏 < 长度(子点)`

`if 点[位置 + 偏] != 子点[偏]`

`return false`

`end`
**偏 = 偏 + 1**

`end`
`return true`

## 十六进制字符

`params(值)`

`if 值 < 10`

`return text.from_codepoint(48 + 值)`

`end`
`return text.from_codepoint(97 + 值 - 10)`

## 计算内容摘要

`params(内容)`

对 UTF-8 原文字节计算确定性摘要标识（含字节长度与双 32 位多项式校验），供先读后改冲突校验。

`if 类型(内容) != "Text"`

`return 失败("document.invalid_input", "摘要输入必须是文本")`

`end`
**点 = text.codepoints(内容)**

**页 = (长度(点) * 4 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
**内存 = memory.new(页, 页)**

**总长 = utf8.编码(内容, 内存, 0)**

**h1 = 2166136261**

**h2 = 33554467**

**下标 = 0**

`while 下标 < 总长`

**b = 内存[下标]**

**h1 = (h1 * 16777619 + b + 1) % 4294967296**

**h2 = (h2 * 1315423911 + b * 257 + 下标 + 7) % 4294967296**

**下标 = 下标 + 1**

`end`
**hex = ""**

**值表 = [h1 // 16777216 % 256, h1 // 65536 % 256, h1 // 256 % 256, h1 % 256, h2 // 16777216 % 256, h2 // 65536 % 256, h2 // 256 % 256, h2 % 256]**

**i = 0**

`while i < 8`

**v = 值表[i]**

**hex = hex + 十六进制字符(v // 16) + 十六进制字符(v % 16)**

**i = i + 1**

`end`
`return 成功("doc:" + 文本(总长) + ":" + hex)`

## 目录

`params(模块 = None, 父级 = None, 上限 = None)`

读取当前已装载文稿快照的只读单元/锚点目录（转发至公开 document.outline）。

`if 模块 == None`

`return document.outline()`

`end`
`if 父级 == None and 上限 == None`

`return document.outline(模块)`

`end`
`if 上限 == None`

`return document.outline(模块, 父级)`

`end`
`return document.outline(模块, 父级, 上限)`

## 读取锚点

`params(模块, 单元, 期望摘要 = None, 最大字节 = None)`

读取当前已装载文稿快照的精确 UTF-8 片段（转发至公开 document.read）。

`if 期望摘要 == None and 最大字节 == None`

`return document.read(模块, 单元)`

`end`
`if 最大字节 == None`

`return document.read(模块, 单元, 期望摘要)`

`end`
`return document.read(模块, 单元, 期望摘要, 最大字节)`

## 局部替换文本

`params(内容, 查找串, 替换串)`

在纯文本中执行严格唯一命中替换：仅当 查找串 恰好出现一次时替换该片段，片段外全部字节保持原样；
0 次命中返回 document.not_found，多次命中返回 document.ambiguous_match。

`if 类型(内容) != "Text" or 类型(查找串) != "Text" or 类型(替换串) != "Text"`

`return 失败("document.invalid_input", "局部替换参数必须均为文本")`

`end`
**点 = text.codepoints(内容)**

**找点 = text.codepoints(查找串)**

`if 长度(找点) == 0`

`return 失败("document.empty_target", "查找片段不能为空")`

`end`
**命中位 = -1**

**命中数 = 0**

**位置 = 0**

`while 位置 <= 长度(点) - 长度(找点)`

`if 子串匹配(点, 位置, 找点)`

**命中数 = 命中数 + 1**

`if 命中数 == 1`

**命中位 = 位置**

`end`
**位置 = 位置 + 长度(找点)**

`else`
`if true`

**位置 = 位置 + 1**

`end`
`end`
`end`
`if 命中数 == 0`

`return 失败("document.not_found", "未找到目标片段，未修改内容")`

`end`
`if 命中数 > 1`

`return {ok: false, code: "document.ambiguous_match", count: 命中数, message: "目标片段出现多次存在歧义，已拒绝替换"}`

`end`
**结果 = 片段文本(点, 0, 命中位) + 替换串 + 片段文本(点, 命中位 + 长度(找点), 长度(点))**

`return 成功(结果)`

## 提取回写块

`params(内容)`

提取文稿中唯一的 <!-- marqdo-out ... --> 回写块内容（替代旧版隐式 writeback.get）；
缺失返回 document.not_found，多个块返回 document.ambiguous_match。

`if 类型(内容) != "Text"`

`return 失败("document.invalid_input", "输入必须是文本")`

`end`
**点 = text.codepoints(内容)**

**`起标 = text.codepoints("<!-- marqdo-out\n")`**

**`终标 = text.codepoints("\n-->")`**

**位置 = 0**

**命中 = []**

`while 位置 <= 长度(点) - 长度(起标)`

`if 子串匹配(点, 位置, 起标)`

**体起 = 位置 + 长度(起标)**

**找终 = 体起**

**终位 = -1**

`while 找终 <= 长度(点) - 长度(终标) and 终位 < 0`

`if 子串匹配(点, 找终, 终标)`

**终位 = 找终**

`end`
**找终 = 找终 + 1**

`end`
`if 终位 < 0`

`return 失败("document.invalid_writeback", "marqdo-out 块未闭合")`

`end`
**命中 = list.append(命中, 片段文本(点, 体起, 终位))**

**位置 = 终位 + 长度(终标)**

`else`
`if true`

**位置 = 位置 + 1**

`end`
`end`
`end`
`if 长度(命中) == 0`

`return 失败("document.not_found", "未找到 marqdo-out 块")`

`end`
`if 长度(命中) > 1`

`return {ok: false, code: "document.ambiguous_match", count: 长度(命中), message: "存在多个 marqdo-out 块，拒绝歧义读取"}`

`end`
`return 成功(命中[0])`

## 按行分割

`params(内容)`

**点 = text.codepoints(内容)**

**行表 = []**

**起 = 0**

**下标 = 0**

`while 下标 < 长度(点)`

`if 点[下标] == 10`

**止 = 下标**

`if 止 > 起 and 点[止 - 1] == 13`

**止 = 止 - 1**

`end`
**行表 = list.append(行表, 片段文本(点, 起, 止))**

**起 = 下标 + 1**

`end`
**下标 = 下标 + 1**

`end`
`if 起 <= 长度(点)`

**止 = 长度(点)**

`if 止 > 起 and 点[止 - 1] == 13`

**止 = 止 - 1**

`end`
**行表 = list.append(行表, 片段文本(点, 起, 止))**

`end`
`return 行表`

## 连接行

`params(行表)`

**结果 = ""**

**下标 = 0**

`while 下标 < 长度(行表)`

`if 下标 > 0`

**结果 = 结果 + "\n"**

`end`
**结果 = 结果 + 行表[下标]**

**下标 = 下标 + 1**

`end`
`return 结果`

## 解析补丁块

`params(补丁文本)`

解析 <<< / FIND / === / REPLACE / >>> 格式的显式局部补丁块列表，返回
{ok: true, value: List<{find, replace}>}。

`if 类型(补丁文本) != "Text"`

`return 失败("document.invalid_patch", "补丁输入必须是文本")`

`end`
**行表 = 按行分割(补丁文本)**

**块表 = []**

**状态 = "idle"**

**找行 = []**

**替行 = []**

**下标 = 0**

`while 下标 < 长度(行表)`

**行 = 行表[下标]**

`if 状态 == "idle"`

`if 行 == "<<<"`

**状态 = "expect_find"**

**找行 = []**

**替行 = []**

`end`
`else`
`if 状态 == "expect_find"`

`if 行 != "FIND"`

`return 失败("document.invalid_patch", "补丁块 <<< 后必须紧跟 FIND")`

`end`
**状态 = "in_find"**

`else`
`if 状态 == "in_find"`

`if 行 == "==="`

**状态 = "expect_replace"**

`else`
`if true`

**找行 = list.append(找行, 行)**

`end`
`end`
`else`
`if 状态 == "expect_replace"`

`if 行 != "REPLACE"`

`return 失败("document.invalid_patch", "补丁块 === 后必须紧跟 REPLACE")`

`end`
**状态 = "in_replace"**

`else`
`if 状态 == "in_replace"`

`if 行 == ">>>"`

**块表 = list.append(块表, {find: 连接行(找行), replace: 连接行(替行)})**

**状态 = "idle"**

`else`
`if true`

**替行 = list.append(替行, 行)**

`end`
`end`
`end`
`end`
`end`
`end`
`end`
**下标 = 下标 + 1**

`end`
`if 状态 != "idle"`

`return 失败("document.invalid_patch", "补丁块未闭合") `

`end`
`if 长度(块表) == 0`

`return 失败("document.invalid_patch", "未解析到任何补丁块")`

`end`
`return 成功(块表)`

## 有界局部编辑

`params(文件路径, 查找串, 替换串, 期望摘要)`

先读后改显式提交：先校验当前文件内容摘要与 期望摘要 一致，再验证唯一命中，
摘要过期、歧义、未命中或未授权时均零写入且保留原文件。

**当前 = 读文本有界(文件路径)**

`if not 当前.ok`

`return 当前`

`end`
**现摘 = 计算内容摘要(当前.value)**

`if not 现摘.ok`

`return 现摘`

`end`
`if 现摘.value != 期望摘要`

`return {ok: false, code: "document.stale_digest", expected: 期望摘要, actual: 现摘.value, message: "文件摘要已过期，已拒绝写入并保留原文件"}`

`end`
**改后 = 局部替换文本(当前.value, 查找串, 替换串)**

`if not 改后.ok`

`return 改后`

`end`
**写 = 写文本有界(文件路径, 改后.value)**

`if not 写.ok`

`return 写`

`end`
**新摘 = 计算内容摘要(改后.value)**

`return 成功({applied: 1, old_digest: 期望摘要, new_digest: 新摘.value})`

## 应用补丁块

`params(文件路径, 补丁文本, 期望摘要)`

解析全部补丁块并在内存中校验摘要与全部块的唯一命中；任一块失败则零写入且原文件不变。

**块结果 = 解析补丁块(补丁文本)**

`if not 块结果.ok`

`return 块结果`

`end`
**当前 = 读文本有界(文件路径)**

`if not 当前.ok`

`return 当前`

`end`
**现摘 = 计算内容摘要(当前.value)**

`if not 现摘.ok`

`return 现摘`

`end`
`if 现摘.value != 期望摘要`

`return {ok: false, code: "document.stale_digest", expected: 期望摘要, actual: 现摘.value, message: "文件摘要已过期，已拒绝写入并保留原文件"}`

`end`
**内容 = 当前.value**

**块表 = 块结果.value**

**下标 = 0**

`while 下标 < 长度(块表)`

**块 = 块表[下标]**

**步 = 局部替换文本(内容, 块.find, 块.replace)**

`if not 步.ok`

`return 步`

`end`
**内容 = 步.value**

**下标 = 下标 + 1**

`end`
**写 = 写文本有界(文件路径, 内容)**

`if not 写.ok`

`return 写`

`end`
**新摘 = 计算内容摘要(内容)**

`return 成功({applied: 长度(块表), old_digest: 期望摘要, new_digest: 新摘.value})`
