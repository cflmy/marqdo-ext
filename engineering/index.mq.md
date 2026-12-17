---
import:
  fs_lib: "std:fs/file"
  utf8: "std:text/utf8"
---

# @exec engineering

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 十六进制字符

`params(值)`

**表 = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "a", "b", "c", "d", "e", "f"]**

`return 表[值]`

## 整数转十六进制8

`params(值)`

**v = 值 % 4294967296**

`if v < 0`

**v = v + 4294967296**

`end`
**结果 = ""**

**除 = 268435456**

**i = 0**

`while i < 8`

**位 = v // 除 % 16**

**结果 = 结果 + 十六进制字符(位)**

**除 = 除 // 16**

**i = i + 1**

`end`
`return 结果`

## 计算文本指纹

`params(内容)`

计算确定性的文本内容指纹（长度与多项式哈希），用于工程预检阶段校验快照摘要是否过期。

`if 类型(内容) != "Text"`

`return 失败("eng.invalid_content", "内容必须是文本")`

`end`
**点 = text.codepoints(内容)**

**h = 2166136261**

**i = 0**

`while i < 长度(点)`

**h = (h * 16777619 + 点[i] + 1) % 4294967296**

**i = i + 1**

`end`
`return 成功("fp:" + 文本(长度(点)) + ":" + 整数转十六进制8(h))`

## 校验工作区路径

`params(相对路径)`

校验工程工作区内的相对路径：拒绝越界（.. / 绝对路径 / 反斜杠 / 控制字符 / 驱动器前缀）与受保护的 .git 内部路径。

`if 类型(相对路径) != "Text" or 相对路径 == ""`

`return 失败("eng.invalid_path", "工作区相对路径必须是非空文本")`

`end`
**点 = text.codepoints(相对路径)**

`if 点[0] == 47 or 点[长度(点) - 1] == 47`

`return 失败("eng.path_escape", "工程路径不能以 / 开头或结尾")`

`end`
`if 长度(点) >= 2 and 点[1] == 58`

`return 失败("eng.path_escape", "工程路径不能包含驱动器前缀")`

`end`
**段 = ""**

**段表 = []**

**i = 0**

`while i < 长度(点)`

**c = 点[i]**

`if c < 32 or c == 127 or c == 92`

`return 失败("eng.path_escape", "工程路径包含非法字符或反斜杠")`

`end`
`if c == 47`

`if 段 == "" or 段 == "." or 段 == ".."`

`return 失败("eng.path_escape", "工程路径包含越界或空段")`

`end`
`if 段 == ".git"`

`return 失败("eng.protected_path", "禁止修改受保护的 .git 内部路径")`

`end`
**段表 = list.append(段表, 段)**

**段 = ""**

`else`
`if true`

**段 = 段 + text.from_codepoint(c)**

`end`
`end`
**i = i + 1**

`end`
`if 段 == "" or 段 == "." or 段 == ".."`

`return 失败("eng.path_escape", "工程路径包含越界或空段")`

`end`
`if 段 == ".git"`

`return 失败("eng.protected_path", "禁止修改受保护的 .git 内部路径")`

`end`
**段表 = list.append(段表, 段)**

`return 成功({path: 相对路径, parts: 段表})`

## 有界读文本

`params(路径)`

**查 = fs_lib.存在(路径)**

`if not 查.ok`

`return 查`

`end`
`if not 查.value`

`return 失败("eng.file_not_found", "文件不存在: " + 路径)`

`end`
**流 = resource.open("file", 路径, ["read"])**

**内存 = memory.new(1, 32)**

**已读 = 0**

**结束 = false**

**错误 = None**

`while not 结束 and 错误 == None`

`if 已读 >= memory.size(内存) * 65536`

`if memory.size(内存) >= 32`

**错误 = 失败("eng.file_too_large", "工程文本文件超过 2 MiB 预算")**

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
**关 = resource.close(流)**

`if 错误 != None`

`return 错误`

`end`
`if not 关.ok`

`return 关`

`end`
**解 = utf8.解码(内存, 0, 已读)**

`if not 解.ok`

`return 失败("eng.invalid_utf8", "文件不是合法 UTF-8 文本: " + 路径)`

`end`
`return 成功({text: 解.value, bytes: 已读})`

## 确保父目录

`params(根, 段表)`

**当前 = 根**

**查根 = fs_lib.存在(当前)**

`if not 查根.ok`

`return 查根`

`end`
`if not 查根.value`

**建 = fs_lib.创建目录(当前)**

`if not 建.ok`

`return 建`

`end`
`end`
**i = 0**

`while i < 长度(段表) - 1`

**当前 = 当前 + "/" + 段表[i]**

**查 = fs_lib.存在(当前)**

`if not 查.ok`

`return 查`

`end`
`if not 查.value`

**建 = fs_lib.创建目录(当前)**

`if not 建.ok`

`return 建`

`end`
`end`
**i = i + 1**

`end`
`return 成功(true)`

## 有界写文本

`params(路径, 内容)`

**点 = text.codepoints(内容)**

**预估 = 长度(点) * 4 + 16**

**页 = (预估 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
`if 页 > 32`

`return 失败("eng.file_too_large", "写入内容超过 2 MiB 预算")`

`end`
**内存 = memory.new(页, 页)**

**字节数 = utf8.编码(内容, 内存, 0)**

**流 = resource.open("file", 路径, ["write"])**

**写 = resource.write(流, 内存, 0, 字节数)**

**关 = resource.close(流)**

`if not 写.ok`

`return 写`

`end`
`if not 关.ok`

`return 关`

`end`
`return 成功(写.value.count)`

## 唯一局部替换

`params(原文, 目标串, 替换串)`

仅当 目标串 在 原文 中精确命中一次时执行替换；零命中报 eng.target_not_found，多次命中报 eng.ambiguous_match。片段外的所有字符按原样保留。

`if 类型(目标串) != "Text" or 目标串 == ""`

`return 失败("eng.invalid_patch", "查找目标必须是非空文本")`

`end`
`if 类型(替换串) != "Text"`

`return 失败("eng.invalid_patch", "替换文本必须是文本")`

`end`
**源点 = text.codepoints(原文)**

**标点 = text.codepoints(目标串)**

**源长 = 长度(源点)**

**标长 = 长度(标点)**

**命中位置 = []**

**i = 0**

`while i + 标长 <= 源长`

**匹配 = true**

**j = 0**

`while j < 标长 and 匹配`

`if 源点[i + j] != 标点[j]`

**匹配 = false**

`end`
**j = j + 1**

`end`
`if 匹配`

**命中位置 = list.append(命中位置, i)**

`if 长度(命中位置) > 1`

`return 失败("eng.ambiguous_match", "补丁查找片段命中多处，拒绝歧义写入")`

`end`
`end`
**i = i + 1**

`end`
`if 长度(命中位置) == 0`

`return 失败("eng.target_not_found", "未找到补丁查找片段")`

`end`
**起点 = 命中位置[0]**

**前段 = ""**

**k = 0**

`while k < 起点`

**前段 = 前段 + text.from_codepoint(源点[k])**

**k = k + 1**

`end`
**后段 = ""**

**m = 起点 + 标长**

`while m < 源长`

**后段 = 后段 + text.from_codepoint(源点[m])**

**m = m + 1**

`end`
`return 成功(前段 + 替换串 + 后段)`

## 预检补丁计划

`params(根目录, 变更列表)`

零写入工程预检（eng-preflight）：对整批多文件变更检查路径安全、目标去重、文件存在性、摘要时效与唯一匹配。任一检查失败即终止且零写入。

`if 类型(根目录) != "Text" or 根目录 == ""`

`return 失败("eng.invalid_root", "工程根目录必须是非空文本")`

`end`
`if 类型(变更列表) != "List" or 长度(变更列表) == 0`

`return 失败("eng.invalid_plan", "变更列表必须是非空 List")`

`end`
**已见 = {}**

**计划 = []**

**i = 0**

`while i < 长度(变更列表)`

**项 = 变更列表[i]**

`if 类型(项) != "Map" or not map.has(项, "path")`

`return 失败("eng.invalid_plan", "每项变更必须包含 path")`

`end`
**路校 = 校验工作区路径(map.get(项, "path"))**

`if not 路校.ok`

`return 路校`

`end`
**相对 = 路校.value.path**

`if map.has(已见, 相对)`

`return 失败("eng.duplicate_target", "同一批次不能重复修改同一文件: " + 相对)`

`end`
**已见 = map.set(已见, 相对, true)**

**全路径 = 根目录 + "/" + 相对**

**操作 = "replace"**

`if map.has(项, "op")`

**操作 = map.get(项, "op")**

`end`
`if 操作 == "create"`

**查 = fs_lib.存在(全路径)**

`if not 查.ok`

`return 查`

`end`
`if 查.value`

`return 失败("eng.file_already_exists", "新建目标已存在: " + 相对)`

`end`
`if not map.has(项, "content") or 类型(map.get(项, "content")) != "Text"`

`return 失败("eng.invalid_plan", "create 操作必须提供文本 content")`

`end`
**新文 = map.get(项, "content")**

**新指 = 计算文本指纹(新文).value**

**计划 = list.append(计划, {path: 相对, parts: 路校.value.parts, full_path: 全路径, op: "create", next_text: 新文, next_digest: 新指})**

`else`
`if 操作 == "replace"`

**读 = 有界读文本(全路径)**

`if not 读.ok`

`return 读`

`end`
**原指 = 计算文本指纹(读.value.text).value**

`if map.has(项, "expected_digest") and map.get(项, "expected_digest") != None`

`if map.get(项, "expected_digest") != 原指`

`return 失败("eng.stale_digest", "目标文件摘要已过期: " + 相对)`

`end`
`end`
`if not map.has(项, "find") or not map.has(项, "replace")`

`return 失败("eng.invalid_plan", "replace 操作必须提供 find 与 replace")`

`end`
**替 = 唯一局部替换(读.value.text, map.get(项, "find"), map.get(项, "replace"))**

`if not 替.ok`

`return 替`

`end`
**新指 = 计算文本指纹(替.value).value**

**计划 = list.append(计划, {path: 相对, parts: 路校.value.parts, full_path: 全路径, op: "replace", prev_digest: 原指, next_text: 替.value, next_digest: 新指})**

`else`
`if true`

`return 失败("eng.invalid_plan", "不支持的工程操作: " + 文本(操作))`

`end`
`end`
`end`
**i = i + 1**

`end`
`return 成功({ready: true, count: 长度(计划), plan: 计划})`

## 应用补丁计划

`params(根目录, 变更列表)`

先执行全量预检，全部通过后才依次写入目标文件；任何预检失败均保证零写入。

**预 = 预检补丁计划(根目录, 变更列表)**

`if not 预.ok`

`return {ok: false, code: 预.code, message: 预.message, written: 0}`

`end`
**计划 = 预.value.plan**

**结果文件 = []**

**i = 0**

`while i < 长度(计划)`

**步 = 计划[i]**

**建 = 确保父目录(根目录, 步.parts)**

`if not 建.ok`

`return 建`

`end`
**写 = 有界写文本(步.full_path, 步.next_text)**

`if not 写.ok`

`return 写`

`end`
**结果文件 = list.append(结果文件, {path: 步.path, bytes: 写.value, digest: 步.next_digest})**

**i = i + 1**

`end`
`return 成功({written: 长度(结果文件), files: 结果文件})`

## 收集产物清单

`params(根目录, 相对路径列表)`

校验并汇总一组工程产物的字节长度与内容指纹，用于交付留证。

`if 类型(根目录) != "Text" or 根目录 == ""`

`return 失败("eng.invalid_root", "工程根目录必须是非空文本")`

`end`
`if 类型(相对路径列表) != "List"`

`return 失败("eng.invalid_plan", "相对路径列表必须是 List")`

`end`
**产物 = []**

**总字节 = 0**

**i = 0**

`while i < 长度(相对路径列表)`

**路校 = 校验工作区路径(相对路径列表[i])**

`if not 路校.ok`

`return 路校`

`end`
**读 = 有界读文本(根目录 + "/" + 路校.value.path)**

`if not 读.ok`

`return 读`

`end`
**指 = 计算文本指纹(读.value.text).value**

**总字节 = 总字节 + 读.value.bytes**

**产物 = list.append(产物, {path: 路校.value.path, bytes: 读.value.bytes, digest: 指})**

**i = i + 1**

`end`
`return 成功({count: 长度(产物), total_bytes: 总字节, artifacts: 产物})`
