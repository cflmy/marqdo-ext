---
import:
  utf8: "std:text/utf8"
  fs_lib: "std:fs/file"
---

# @exec compress
## 压缩

`params(文本)`

把 UTF-8 文本压缩为 gzip 字节列表（List<Int>，0–255）。输入上限
8 MiB；结果确定（不写入时间戳/文件名）。

`return resource.request("compress.gzip", [文本])`

## 解压

`params(字节列表)`

解压 gzip 字节列表并校验 UTF-8。输出上限 8 MiB；坏 gzip 返回
compress.invalid，非 UTF-8 返回 compress.not_utf8。

`return resource.request("compress.gunzip", [字节列表])`

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 文本转字节

`params(内容)`

**点 = text.codepoints(内容)**

**页 = (长度(点) * 4 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
**内存 = memory.new(页, 页)**

**总长 = utf8.编码(内容, 内存, 0)**

**结果 = []**

**下标 = 0**

`while 下标 < 总长`

**结果 = list.append(结果, 内存[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 字节转文本

`params(字节表)`

**总长 = 长度(字节表)**

`if 总长 == 0`

`return 成功("")`

`end`
**页 = (总长 + 65535) // 65536**

**内存 = memory.new(页, 页)**

**下标 = 0**

`while 下标 < 总长`

**`内存[下标] = 字节表[下标]`**

**下标 = 下标 + 1**

`end`
`return utf8.解码(内存, 0, 总长)`

## 切片字节

`params(字节表, 起, 止)`

**结果 = []**

**下标 = 起**

`while 下标 < 止 and 下标 < 长度(字节表)`

**结果 = list.append(结果, 字节表[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 读小端16

`params(字节表, 偏移)`

`return 字节表[偏移] + 字节表[偏移 + 1] * 256`

## 读小端32

`params(字节表, 偏移)`

`return 字节表[偏移] + 字节表[偏移 + 1] * 256 + 字节表[偏移 + 2] * 65536 + 字节表[偏移 + 3] * 16777216`

## 写小端16

`params(值)`

`return [值 % 256, 值 // 256 % 256]`

## 写小端32

`params(值)`

`return [值 % 256, 值 // 256 % 256, 值 // 65536 % 256, 值 // 16777216 % 256]`

## 按位异或32

`params(甲, 乙)`

**结果 = 0**

**权 = 1**

**左 = 甲**

**右 = 乙**

**位 = 0**

`while 位 < 32`

`if (左 % 2) != (右 % 2)`

**结果 = 结果 + 权**

`end`
**左 = 左 // 2**

**右 = 右 // 2**

**权 = 权 * 2**

**位 = 位 + 1**

`end`
`return 结果`

## 计算CRC32

`params(字节表)`

计算标准 IEEE 802.3 CRC-32（多项式 0xEDB88320）。

**crc = 4294967295**

**下标 = 0**

`while 下标 < 长度(字节表)`

**低 = crc % 256**

**高 = crc - 低**

**新低 = 0**

**权 = 1**

**甲 = 低**

**乙 = 字节表[下标]**

**位 = 0**

`while 位 < 8`

`if (甲 % 2) != (乙 % 2)`

**新低 = 新低 + 权**

`end`
**甲 = 甲 // 2**

**乙 = 乙 // 2**

**权 = 权 * 2**

**位 = 位 + 1**

`end`
**crc = 高 + 新低**

**轮 = 0**

`while 轮 < 8`

`if crc % 2 == 1`

**crc = 按位异或32(crc // 2, 3988292384)**

`else`
`if true`

**crc = crc // 2**

`end`
`end`
**轮 = 轮 + 1**

`end`
**下标 = 下标 + 1**

`end`
`return 4294967295 - crc`

## 校验相对路径

`params(路径)`

校验归档内路径：禁止空路径、前导 /、反斜杠、NUL、驱动器前缀与 . / .. 段。

`if 类型(路径) != "Text" or 路径 == ""`

`return 失败("archive.path_traversal", "归档条目路径不能为空")`

`end`
**点 = text.codepoints(路径)**

`if 点[0] == 47`

`return 失败("archive.path_traversal", "归档条目不能使用绝对路径: " + 路径)`

`end`
`if 长度(点) >= 2 and 点[1] == 58`

`return 失败("archive.path_traversal", "归档条目不能包含驱动器前缀: " + 路径)`

`end`
**段 = ""**

**段表 = []**

**下标 = 0**

`while 下标 < 长度(点)`

**码 = 点[下标]**

`if 码 == 0 or 码 == 92`

`return 失败("archive.path_traversal", "归档条目路径包含非法分隔符或 NUL: " + 路径)`

`end`
`if 码 == 47`

`if 段 == "" or 段 == "." or 段 == ".."`

`return 失败("archive.path_traversal", "归档条目包含非法或穿越路径段: " + 路径)`

`end`
**段表 = list.append(段表, 段)**

**段 = ""**

`else`
`if true`

**段 = 段 + text.from_codepoint(码)**

`end`
`end`
**下标 = 下标 + 1**

`end`
**是目录 = 点[长度(点) - 1] == 47**

`if not 是目录`

`if 段 == "" or 段 == "." or 段 == ".."`

`return 失败("archive.path_traversal", "归档条目包含非法或穿越路径段: " + 路径)`

`end`
**段表 = list.append(段表, 段)**

`end`
**规范 = ""**

**位 = 0**

`while 位 < 长度(段表)`

`if 位 > 0`

**规范 = 规范 + "/"**

`end`
**规范 = 规范 + 段表[位]**

**位 = 位 + 1**

`end`
`return 成功({path: 规范, is_dir: 是目录, parts: 段表})`

## 打包ZIP字节

`params(条目表)`

把 [{path: Text, bytes: List<Int>}] 打包为标准无压缩（Method 0）ZIP 字节列表。
打包前同样校验路径安全、重复条目与字节范围（0..=255）。

`if 类型(条目表) != "List"`

`return 失败("archive.invalid_entries", "条目表必须是 List")`

`end`
**已见 = {}**

**本地段 = []**

**中央段 = []**

**数量 = 0**

**下标 = 0**

`while 下标 < 长度(条目表)`

**项 = 条目表[下标]**

`if 类型(项) != "Map" or not map.has(项, "path") or not map.has(项, "bytes")`

`return 失败("archive.invalid_entries", "每个条目必须包含 path 与 bytes")`

`end`
**路径校 = 校验相对路径(map.get(项, "path"))**

`if not 路径校.ok`

`return 路径校`

`end`
`if 路径校.value.is_dir`

`return 失败("archive.invalid_entries", "文件条目路径不能以 / 结尾")`

`end`
**规范路径 = 路径校.value.path**

`if map.has(已见, 规范路径)`

`return 失败("archive.duplicate_entry", "ZIP 包含重复条目: " + 规范路径)`

`end`
**已见 = map.set(已见, 规范路径, true)**

**数据 = map.get(项, "bytes")**

`if 类型(数据) != "List"`

`return 失败("archive.invalid_entries", "条目 bytes 必须是字节列表")`

`end`
**检 = 0**

`while 检 < 长度(数据)`

**b = 数据[检]**

`if 类型(b) != "Int" or b < 0 or b > 255`

`return 失败("archive.invalid_entries", "条目字节必须是 0..=255 整数")`

`end`
**检 = 检 + 1**

`end`
**名字节 = 文本转字节(规范路径)**

**名长 = 长度(名字节)**

**数长 = 长度(数据)**

**crc = 计算CRC32(数据)**

**本地偏移 = 长度(本地段)**

**本地头 = list.concat([80, 75, 3, 4, 20, 0, 0, 8, 0, 0, 0, 0, 33, 0], list.concat(写小端32(crc), list.concat(写小端32(数长), list.concat(写小端32(数长), list.concat(写小端16(名长), [0, 0])))))**

**本地段 = list.concat(本地段, list.concat(本地头, list.concat(名字节, 数据)))**

**中央头 = list.concat([80, 75, 1, 2, 20, 3, 20, 0, 0, 8, 0, 0, 0, 0, 33, 0], list.concat(写小端32(crc), list.concat(写小端32(数长), list.concat(写小端32(数长), list.concat(写小端16(名长), list.concat([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 164, 129], 写小端32(本地偏移)))))))**

**中央段 = list.concat(中央段, list.concat(中央头, 名字节))**

**数量 = 数量 + 1**

**下标 = 下标 + 1**

`end`
**中央偏移 = 长度(本地段)**

**中央大小 = 长度(中央段)**

**尾记录 = list.concat([80, 75, 5, 6, 0, 0, 0, 0], list.concat(写小端16(数量), list.concat(写小端16(数量), list.concat(写小端32(中央大小), list.concat(写小端32(中央偏移), [0, 0])))))**

`return 成功(list.concat(本地段, list.concat(中央段, 尾记录)))`

## 解包ZIP字节

`params(字节列表, 选项 = None)`

预检并解包 ZIP 字节列表（当前支持 Method 0 无压缩条目），返回
{ok: true, value: List<{path, bytes, is_dir}>}。
严格预检 EOCD、中央目录、路径穿越、Unix 符号链接、重复条目、展开预算（max_bytes 默认 8 MiB、
max_entries 默认 1024）及 CRC-32 完整性；任一项失败返回可恢复错误且不返回部分结果。

`if 类型(字节列表) != "List"`

`return 失败("archive.corrupt_zip", "ZIP 数据必须是字节列表")`

`end`
**最大字节 = 8388608**

**最大条目 = 1024**

`if 选项 != None`

`if 类型(选项) != "Map"`

`return 失败("archive.invalid_options", "选项必须是 Map 或 None")`

`end`
`if map.has(选项, "max_bytes")`

**mb = map.get(选项, "max_bytes")**

`if 类型(mb) != "Int" or mb < 0`

`return 失败("archive.invalid_options", "max_bytes 必须是非负整数")`

`end`
**最大字节 = mb**

`end`
`if map.has(选项, "max_entries")`

**me = map.get(选项, "max_entries")**

`if 类型(me) != "Int" or me < 0`

`return 失败("archive.invalid_options", "max_entries 必须是非负整数")`

`end`
**最大条目 = me**

`end`
`end`
**总长 = 长度(字节列表)**

`if 总长 < 22`

`return 失败("archive.corrupt_zip", "ZIP 文件过短，缺少 EOCD")`

`end`
**eocd = -1**

**扫 = 总长 - 22**

**下界 = 总长 - 65557**

`if 下界 < 0`

**下界 = 0**

`end`
`while 扫 >= 下界 and eocd < 0`

`if 字节列表[扫] == 80 and 字节列表[扫 + 1] == 75 and 字节列表[扫 + 2] == 5 and 字节列表[扫 + 3] == 6`

**注释长 = 读小端16(字节列表, 扫 + 20)**

`if 扫 + 22 + 注释长 == 总长`

**eocd = 扫**

`end`
`end`
**扫 = 扫 - 1**

`end`
`if eocd < 0`

`return 失败("archive.corrupt_zip", "未找到有效的 ZIP EOCD 签名")`

`end`
**条目数 = 读小端16(字节列表, eocd + 10)**

**中央大小 = 读小端32(字节列表, eocd + 12)**

**中央偏移 = 读小端32(字节列表, eocd + 16)**

`if 条目数 > 最大条目`

`return 失败("archive.too_many_entries", "ZIP 条目数超过预算上限")`

`end`
`if 中央偏移 + 中央大小 > eocd`

`return 失败("archive.corrupt_zip", "ZIP 中央目录范围越界")`

`end`
**已见 = {}**

**累计字节 = 0**

**结果 = []**

**位 = 中央偏移**

**序号 = 0**

`while 序号 < 条目数`

`if 位 + 46 > 中央偏移 + 中央大小`

`return 失败("archive.corrupt_zip", "ZIP 中央目录记录截断")`

`end`
`if 字节列表[位] != 80 or 字节列表[位 + 1] != 75 or 字节列表[位 + 2] != 1 or 字节列表[位 + 3] != 2`

`return 失败("archive.corrupt_zip", "ZIP 中央目录签名无效")`

`end`
**制版 = 读小端16(字节列表, 位 + 4)**

**方法 = 读小端16(字节列表, 位 + 10)**

**期望CRC = 读小端32(字节列表, 位 + 16)**

**压后长 = 读小端32(字节列表, 位 + 20)**

**原长 = 读小端32(字节列表, 位 + 24)**

**名长 = 读小端16(字节列表, 位 + 28)**

**扩展长 = 读小端16(字节列表, 位 + 30)**

**注长 = 读小端16(字节列表, 位 + 32)**

**外属性 = 读小端32(字节列表, 位 + 38)**

**本地偏 = 读小端32(字节列表, 位 + 42)**

`if 位 + 46 + 名长 + 扩展长 + 注长 > 中央偏移 + 中央大小`

`return 失败("archive.corrupt_zip", "ZIP 中央目录扩展字段越界")`

`end`
**创建系统 = 制版 // 256**

**unix模式 = 外属性 // 65536**

`if 创建系统 == 3 and (unix模式 // 4096) == 10`

`return 失败("archive.symlink_forbidden", "安全预检拒绝 ZIP 中的符号链接条目")`

`end`
**名文本 = 字节转文本(切片字节(字节列表, 位 + 46, 位 + 46 + 名长))**

`if not 名文本.ok`

`return 失败("archive.corrupt_zip", "ZIP 条目名不是合法 UTF-8")`

`end`
**路径校 = 校验相对路径(名文本.value)**

`if not 路径校.ok`

`return 路径校`

`end`
**规范路径 = 路径校.value.path**

`if map.has(已见, 规范路径)`

`return 失败("archive.duplicate_entry", "安全预检拒绝 ZIP 中的重复条目: " + 规范路径)`

`end`
**已见 = map.set(已见, 规范路径, true)**

`if 方法 != 0`

`return 失败("archive.unsupported_method", "当前纯 ZIP 解包仅支持无压缩 Method 0 条目")`

`end`
`if 压后长 != 原长`

`return 失败("archive.corrupt_zip", "无压缩条目的压缩长度与原始长度不一致")`

`end`
**累计字节 = 累计字节 + 原长**

`if 累计字节 > 最大字节`

`return 失败("archive.budget_exceeded", "ZIP 展开总字节数超过预算上限")`

`end`
`if 本地偏 + 30 > 中央偏移`

`return 失败("archive.corrupt_zip", "ZIP 本地文件头越界")`

`end`
`if 字节列表[本地偏] != 80 or 字节列表[本地偏 + 1] != 75 or 字节列表[本地偏 + 2] != 3 or 字节列表[本地偏 + 3] != 4`

`return 失败("archive.corrupt_zip", "ZIP 本地文件头签名无效")`

`end`
**本名长 = 读小端16(字节列表, 本地偏 + 26)**

**本扩长 = 读小端16(字节列表, 本地偏 + 28)**

**数据起 = 本地偏 + 30 + 本名长 + 本扩长**

`if 数据起 + 压后长 > 中央偏移`

`return 失败("archive.corrupt_zip", "ZIP 条目数据越界")`

`end`
**条目数据 = 切片字节(字节列表, 数据起, 数据起 + 压后长)**

`if 计算CRC32(条目数据) != 期望CRC`

`return 失败("archive.corrupt_zip", "ZIP 条目 CRC-32 校验失败: " + 规范路径)`

`end`
**结果 = list.append(结果, {path: 规范路径, bytes: 条目数据, is_dir: 路径校.value.is_dir, parts: 路径校.value.parts})**

**位 = 位 + 46 + 名长 + 扩展长 + 注长**

**序号 = 序号 + 1**

`end`
`return 成功(结果)`

## 读文件原始字节

`params(路径)`

**流 = resource.open("file", 路径, ["read"])**

**内存 = memory.new(1, 128)**

**已读 = 0**

**结束 = false**

**错误 = None**

`while not 结束 and 错误 == None`

`if 已读 >= memory.size(内存) * 65536`

`if memory.size(内存) >= 128`

**错误 = 失败("archive.budget_exceeded", "文件超过 8 MiB 上限")**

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
**结果 = []**

**下标 = 0**

`while 下标 < 已读`

**结果 = list.append(结果, 内存[下标])**

**下标 = 下标 + 1**

`end`
`return 成功(结果)`

## 写文件原始字节

`params(路径, 字节列表)`

**总长 = 长度(字节列表)**

**页 = (总长 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
**内存 = memory.new(页, 页)**

**下标 = 0**

`while 下标 < 总长`

**`内存[下标] = 字节列表[下标]`**

**下标 = 下标 + 1**

`end`
**流 = resource.open("file", 路径, ["write"])**

**写入 = resource.write(流, 内存, 0, 总长)**

**关闭 = resource.close(流)**

`if not 写入.ok`

`return 写入`

`end`
`if not 关闭.ok`

`return 关闭`

`end`
`return 成功({count: 写入.value.count})`

## 去除目录前缀

`params(完整路径, 前缀)`

**完整点 = text.codepoints(完整路径)**

**前缀点 = text.codepoints(前缀)**

`if 长度(完整点) > 长度(前缀点) and 完整点[长度(前缀点)] == 47`

**匹配 = true**

**位 = 0**

`while 位 < 长度(前缀点) and 匹配`

`if 完整点[位] != 前缀点[位]`

**匹配 = false**

`end`
**位 = 位 + 1**

`end`
`if 匹配`

**结果 = ""**

**位 = 长度(前缀点) + 1**

`while 位 < 长度(完整点)`

**结果 = 结果 + text.from_codepoint(完整点[位])**

**位 = 位 + 1**

`end`
`return 结果`

`end`
`end`
`return 完整路径`

## 打包ZIP目录

`params(源目录, 目标文件)`

遍历项目内 源目录 下的全部普通文件（跳过符号链接），打包为无压缩 ZIP 写入 目标文件。

**遍历 = fs_lib.遍历(源目录)**

`if not 遍历.ok`

`return 遍历`

`end`
**条目表 = []**

**下标 = 0**

`while 下标 < 长度(遍历.value)`

**相对源 = 遍历.value[下标]**

**读路径 = 相对源**

**检查 = fs_lib.存在(读路径)**

`if not 检查.ok`

`return 检查`

`end`
`if not 检查.value`

**读路径 = 源目录 + "/" + 相对源**

`end`
**归档名 = 去除目录前缀(相对源, 源目录)**

**字节 = 读文件原始字节(读路径)**

`if not 字节.ok`

`return 字节`

`end`
**条目表 = list.append(条目表, {path: 归档名, bytes: 字节.value})**

**下标 = 下标 + 1**

`end`
**打包 = 打包ZIP字节(条目表)**

`if not 打包.ok`

`return 打包`

`end`
**写出 = 写文件原始字节(目标文件, 打包.value)**

`if not 写出.ok`

`return 写出`

`end`
`return 成功({entries: 长度(条目表), bytes: 写出.value.count})`

## 确保父目录

`params(目标根, 路径段, 含末段)`

**当前 = 目标根**

**建根 = fs_lib.存在(当前)**

`if not 建根.ok`

`return 建根`

`end`
`if not 建根.value`

**创建 = fs_lib.创建目录(当前)**

`if not 创建.ok`

`return 创建`

`end`
`end`
**上限 = 长度(路径段) - 1**

`if 含末段`

**上限 = 长度(路径段)**

`end`
**位 = 0**

`while 位 < 上限`

**当前 = 当前 + "/" + 路径段[位]**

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
**位 = 位 + 1**

`end`
`return 成功(true)`

## 解包ZIP到目录

`params(源文件, 目标目录, 选项 = None)`

先把 源文件 完整读入并执行全部安全预检（穿越/符号链接/重复项/预算/CRC-32）与已存在目标检查，
全部通过后才创建 目标目录 并写出文件；任一步预检失败不留下任何部分输出。

**允许覆盖 = false**

`if 选项 != None and 类型(选项) == "Map" and map.has(选项, "overwrite")`

**ov = map.get(选项, "overwrite")**

`if 类型(ov) != "Bool"`

`return 失败("archive.invalid_options", "overwrite 必须是 Bool")`

`end`
**允许覆盖 = ov**

`end`
**原始 = 读文件原始字节(源文件)**

`if not 原始.ok`

`return 原始`

`end`
**解包 = 解包ZIP字节(原始.value, 选项)**

`if not 解包.ok`

`return 解包`

`end`
**条目表 = 解包.value**

`if not 允许覆盖`

**查位 = 0**

`while 查位 < 长度(条目表)`

**项 = 条目表[查位]**

`if not 项.is_dir`

**目标路径 = 目标目录 + "/" + 项.path**

**存在 = fs_lib.存在(目标路径)**

`if not 存在.ok`

`return 存在`

`end`
`if 存在.value`

`return 失败("archive.target_exists", "目标文件已存在，已中止解包且未改动现有文件: " + 目标路径)`

`end`
`end`
**查位 = 查位 + 1**

`end`
`end`
**写位 = 0**

**文件数 = 0**

`while 写位 < 长度(条目表)`

**项 = 条目表[写位]**

`if 项.is_dir`

**建 = 确保父目录(目标目录, 项.parts, true)**

`if not 建.ok`

`return 建`

`end`
`else`
`if true`

**建 = 确保父目录(目标目录, 项.parts, false)**

`if not 建.ok`

`return 建`

`end`
**写 = 写文件原始字节(目标目录 + "/" + 项.path, 项.bytes)**

`if not 写.ok`

`return 写`

`end`
**文件数 = 文件数 + 1**

`end`
`end`
**写位 = 写位 + 1**

`end`
`return 成功({files: 文件数, entries: 长度(条目表)})`
