---
import:
  utf8: "std:text/utf8"
---

# @exec http

## 切片字节

`params(字节, 起, 止)`

**结果 = []**

**下标 = 起**

`while 下标 < 止 and 下标 < 长度(字节)`

**结果 = list.append(结果, 字节[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 找子串

`params(字节, 子, 起点)`

**结果 = 0 - 1**

**下标 = 起点**

`while 下标 + 长度(子) <= 长度(字节) and 结果 < 0`

**偏移 = 0**

**匹配 = true**

`while 偏移 < 长度(子) and 匹配`

`if 字节[下标 + 偏移] != 子[偏移]`

**匹配 = false**

`else`
`if true`

**忽略 = 0**

`end`
`end`
**偏移 = 偏移 + 1**

`end`
`if 匹配`

**结果 = 下标**

`else`
`if true`

**忽略 = 0**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return 结果`

## 找字符

`params(字节, 值, 起点)`

**结果 = 0 - 1**

**下标 = 起点**

`while 下标 < 长度(字节) and 结果 < 0`

`if 字节[下标] == 值`

**结果 = 下标**

`else`
`if true`

**忽略 = 0**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return 结果`

## 十六进制值

`params(字节)`

**数值 = 0**

**下标 = 0**

`while 下标 < 长度(字节)`

**值 = 字节[下标]**

`if 值 >= 48 and 值 <= 57`

**数值 = 数值 * 16 + 值 - 48**

`else`
`if 值 >= 65 and 值 <= 70`

**数值 = 数值 * 16 + 值 - 55**

`else`
`if 值 >= 97 and 值 <= 102`

**数值 = 数值 * 16 + 值 - 87**

`else`
`if true`

**忽略 = 0**

`end`
`end`
`end`
`end`
**下标 = 下标 + 1**

`end`
`return 数值`

## 文本字节

`params(文本)`

把 UTF-8 文本编码为字节列表：按实际文本长度申请最小 Memory 页数（UTF-8
最多 4 字节/码点），上限 128 页（8 MiB）。不再每次固定申请 8 MiB，使同一
程序内的多次报文构造共享默认 64 MiB 预算。

**点 = text.codepoints(文本)**

**上界 = 长度(点) * 4**

**页 = (上界 + 65535) // 65536**

`if 页 < 1`
**页 = 1**
`end`
`if 页 > 128`
**页 = 128**
`end`

**内存 = memory.new(页, 页)**

**字节数 = utf8.编码(文本, 内存, 0)**

**结果 = []**

**下标 = 0**

`while 下标 < 字节数`

**结果 = list.append(结果, 内存[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 字节文本

`params(字节)`

把字节列表按 UTF-8 解码为文本，上限 8 MiB。

**长度值 = 长度(字节)**

`if 长度值 == 0`

`return {ok: true, value: ""}`

`end`
**页 = (长度值 + 65535) // 65536**

**内存 = memory.new(页, 页)**

**下标 = 0**

`while 下标 < 长度值`

**内存[下标] = 字节[下标]**

**下标 = 下标 + 1**

`end`
`return utf8.解码(内存, 0, 长度值)`

## 解码分块字节

`params(体)`

**结果 = []**

**位置 = 0**

**错误 = ""**

`while 位置 < 长度(体) and 错误 == ""`

**行尾 = 找子串(体, [13, 10], 位置)**

`if 行尾 < 0`

**错误 = "http.chunked"**

`else`
`if true`

**大小 = 十六进制值(切片字节(体, 位置, 行尾))**

`if 大小 == 0`

**位置 = 长度(体)**

`else`
`if 位置 + 大小 + 4 > 长度(体)`

**错误 = "http.chunked"**

`else`
`if true`

**结果 = list.concat(结果, 切片字节(体, 行尾 + 2, 行尾 + 2 + 大小))**

**位置 = 行尾 + 2 + 大小 + 2**

`end`
`end`
`end`
`end`
`end`
`end`
`if 错误 != ""`

`return {ok: false, code: 错误, message: "分块长度无效"}`

`end`
`return {ok: true, value: 结果}`

## 解析响应字节

`params(字节)`

解析 HTTP/1.1 响应字节。头部按 ASCII 解析，正文保持原始字节；chunked
长度以字节计。成功返回 {ok:true, value:{status, reason, headers, body}}。

**头部结束 = 找子串(字节, [13, 10, 13, 10], 0)**

`if 头部结束 < 0`

`return {ok: false, code: "http.invalid", message: "缺少头部结束"}`

`end`
**头部 = 切片字节(字节, 0, 头部结束)**

**体 = 切片字节(字节, 头部结束 + 4, 长度(字节))**

**行列表 = []**

**行起 = 0**

**下一行 = 找子串(头部, [13, 10], 0)**

`while 下一行 >= 0`

**行列表 = list.append(行列表, 切片字节(头部, 行起, 下一行))**

**行起 = 下一行 + 2**

**下一行 = 找子串(头部, [13, 10], 行起)**

`end`
**行列表 = list.append(行列表, 切片字节(头部, 行起, 长度(头部)))**

`if 长度(行列表) == 0`

`return {ok: false, code: "http.invalid", message: "缺少状态行"}`

`end`
**状态行 = 字节文本(行列表[0])**

`if not 状态行.ok`

`return {ok: false, code: "http.invalid", message: "状态行不是 ASCII"}`

`end`
**状态字节 = 行列表[0]**

**第一空格 = 找字符(状态字节, 32, 0)**

**第二空格 = 找字符(状态字节, 32, 第一空格 + 1)**

`if 第一空格 < 0 or 第二空格 < 0`

`return {ok: false, code: "http.invalid", message: "状态行格式无效"}`

`end`
**状态文本 = 字节文本(切片字节(状态字节, 第一空格 + 1, 第二空格))**

`if not 状态文本.ok`

`return {ok: false, code: "http.invalid", message: "状态码不是 ASCII"}`

`end`
**状态 = 整数(状态文本.value)**

**原因 = 字节文本(切片字节(状态字节, 第二空格 + 1, 长度(状态字节)))**

`if not 原因.ok`

`return {ok: false, code: "http.invalid", message: "原因短语不是 ASCII"}`

`end`
**头 = {}**

**行号 = 1**

`while 行号 < 长度(行列表)`

**行 = 行列表[行号]**

**冒号 = 找字符(行, 58, 0)**

`if 冒号 >= 0`

**名 = 字节文本(切片字节(行, 0, 冒号))**

**值 = 字节文本(切片字节(行, 冒号 + 2, 长度(行)))**

`if 名.ok and 值.ok`

**头 = map.set(头, 名.value, 值.value)**

`else`
`if true`

**忽略 = 0**

`end`
`end`
`else`
`if true`

**忽略 = 0**

`end`
`end`
**行号 = 行号 + 1**

`end`
**传输 = map.get(头, "Transfer-Encoding")**

**解码后 = 体**

`if 传输 == "chunked"`

**分块 = 解码分块字节(体)**

`if not 分块.ok`

`return 分块`

`end`
**解码后 = 分块.value**

`else`
`if true`

**忽略 = 0**

`end`
`end`
`return {ok: true, value: {status: 状态, reason: 原因.value, headers: 头, body: 解码后}}`

## 解析响应

`params(文本)`

兼容文本 API：按字节解析后，把正文按 UTF-8 解码。

**响应 = 解析响应字节(文本字节(文本))**

`if not 响应.ok`

`return {状态: 0, 原因: "", 头: {}, 体: ""}`

`end`
**正文 = 字节文本(响应.value.body)**

`if not 正文.ok`

`return {状态: 响应.value.status, 原因: 响应.value.reason, 头: 响应.value.headers, 体: ""}`

`end`
`return {状态: 响应.value.status, 原因: 响应.value.reason, 头: 响应.value.headers, 体: 正文.value}`

## 构建请求字节

`params(方法, 路径, 头列表, 体字节)`

构建 HTTP/1.1 请求字节。方法、路径、头名/值按 UTF-8 编码；正文使用
传入的字节列表。头部先拼成一个文本再编码一次，避免每个头一次固定内存分配。

**头部 = 方法 + " " + 路径 + " HTTP/1.1" + "\r\n"**

**下标 = 0**

`while 下标 < 长度(头列表)`

**头 = 头列表[下标]**

**头部 = 头部 + 文本(头[0]) + ": " + 文本(头[1]) + "\r\n"**

**下标 = 下标 + 1**

`end`

**头部字节 = 文本字节(头部 + "\r\n")**

`return list.concat(头部字节, 体字节)`

## 构建请求

`params(方法, 路径, 头列表, 体文本)`

兼容文本 API，正文按 UTF-8 编码。

**请求 = 构建请求字节(方法, 路径, 头列表, 文本字节(体文本))**

**文本结果 = 字节文本(请求)**

`if not 文本结果.ok`

`return ""`

`end`
`return 文本结果.value`

## 片段文本

`params(点, 起, 止)`

**结果 = ""**

**下标 = 起**

`while 下标 < 止`

**结果 = 结果 + text.from_codepoint(点[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 去空白

`params(内容)`

**点 = text.codepoints(内容)**

**起 = 0**

**止 = 长度(点)**

`while 起 < 止 and (点[起] == 32 or 点[起] == 9 or 点[起] == 13 or 点[起] == 10)`

**起 = 起 + 1**

`end`
`while 止 > 起 and (点[止 - 1] == 32 or 点[止 - 1] == 9 or 点[止 - 1] == 13 or 点[止 - 1] == 10)`

**止 = 止 - 1**

`end`
`return 片段文本(点, 起, 止)`

## 转小写ASCII

`params(内容)`

**点 = text.codepoints(内容)**

**结果 = ""**

**下标 = 0**

`while 下标 < 长度(点)`

**码 = 点[下标]**

`if 码 >= 65 and 码 <= 90`

**结果 = 结果 + text.from_codepoint(码 + 32)**

`else`
`if true`

**结果 = 结果 + text.from_codepoint(码)**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return 结果`

## 十六进制大写字符

`params(值)`

`if 值 < 10`

`return text.from_codepoint(48 + 值)`

`end`
`return text.from_codepoint(65 + 值 - 10)`

## 单十六进制值

`params(码)`

`if 码 >= 48 and 码 <= 57`

`return 码 - 48`

`end`
`if 码 >= 65 and 码 <= 70`

`return 码 - 55`

`end`
`if 码 >= 97 and 码 <= 102`

`return 码 - 87`

`end`
`return -1`

## 是非保留字节

`params(字节)`

`return (字节 >= 65 and 字节 <= 90) or (字节 >= 97 and 字节 <= 122) or (字节 >= 48 and 字节 <= 57) or 字节 == 45 or 字节 == 46 or 字节 == 95 or 字节 == 126`

## 百分号编码

`params(内容)`

按 RFC 3986 对 UTF-8 字节做百分号编码（保留 A-Z、a-z、0-9、-、.、_、~）。

`if 类型(内容) != "Text"`

`return {ok: false, code: "http.invalid_input", message: "百分号编码输入必须是文本"}`

`end`
**字节表 = 文本字节(内容)**

**结果 = ""**

**下标 = 0**

`while 下标 < 长度(字节表)`

**字节 = 字节表[下标]**

`if 是非保留字节(字节)`

**结果 = 结果 + text.from_codepoint(字节)**

`else`
`if true`

**结果 = 结果 + "%" + 十六进制大写字符(字节 // 16) + 十六进制大写字符(字节 % 16)**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return {ok: true, value: 结果}`

## 百分号解码

`params(内容, 加号为空格 = false)`

解码百分号转义并按 UTF-8 还原文本；非法转义返回 http.invalid_percent。

`if 类型(内容) != "Text"`

`return {ok: false, code: "http.invalid_input", message: "百分号解码输入必须是文本"}`

`end`
**字节表 = 文本字节(内容)**

**输出 = []**

**下标 = 0**

`while 下标 < 长度(字节表)`

**字节 = 字节表[下标]**

`if 字节 == 37`

`if 下标 + 2 >= 长度(字节表)`

`return {ok: false, code: "http.invalid_percent", message: "百分号转义不完整"}`

`end`
**高 = 单十六进制值(字节表[下标 + 1])**

**低 = 单十六进制值(字节表[下标 + 2])**

`if 高 < 0 or 低 < 0`

`return {ok: false, code: "http.invalid_percent", message: "百分号转义包含非十六进制字符"}`

`end`
**输出 = list.append(输出, 高 * 16 + 低)**

**下标 = 下标 + 3**

`else`
`if 加号为空格 and 字节 == 43`

**输出 = list.append(输出, 32)**

**下标 = 下标 + 1**

`else`
`if true`

**输出 = list.append(输出, 字节)**

**下标 = 下标 + 1**

`end`
`end`
`end`
`end`
`return 字节文本(输出)`

## 解析纯整数

`params(内容)`

**点 = text.codepoints(内容)**

`if 长度(点) == 0`

`return {ok: false, value: 0}`

`end`
**数值 = 0**

**下标 = 0**

`while 下标 < 长度(点)`

**码 = 点[下标]**

`if 码 < 48 or 码 > 57`

`return {ok: false, value: 0}`

`end`
**数值 = 数值 * 10 + (码 - 48)**

**下标 = 下标 + 1**

`end`
`return {ok: true, value: 数值}`

## 解析URL

`params(内容)`

解析绝对 URL（scheme://host[:port][path][?query][#fragment]），返回
{ok: true, value: {scheme, host, port, path, query, fragment}}。
拒绝空输入、控制字符、空白、非法协议名、空主机与越界端口。

`if 类型(内容) != "Text" or 内容 == ""`

`return {ok: false, code: "http.invalid_url", message: "URL 必须是非空文本"}`

`end`
**点 = text.codepoints(内容)**

**下标 = 0**

`while 下标 < 长度(点)`

**码 = 点[下标]**

`if 码 <= 32 or 码 == 127`

`return {ok: false, code: "http.invalid_url", message: "URL 不能包含空白或控制字符"}`

`end`
**下标 = 下标 + 1**

`end`
**协议位 = -1**

**下标 = 0**

`while 下标 + 2 < 长度(点) and 协议位 < 0`

`if 点[下标] == 58 and 点[下标 + 1] == 47 and 点[下标 + 2] == 47`

**协议位 = 下标**

`end`
**下标 = 下标 + 1**

`end`
`if 协议位 <= 0`

`return {ok: false, code: "http.invalid_url", message: "URL 缺少 scheme:// 前缀"}`

`end`
**协议 = 转小写ASCII(片段文本(点, 0, 协议位))**

**首协议码 = 点[0]**

`if not ((首协议码 >= 65 and 首协议码 <= 90) or (首协议码 >= 97 and 首协议码 <= 122))`

`return {ok: false, code: "http.invalid_url", message: "URL 协议名必须以字母开头"}`

`end`
**位置 = 协议位 + 3**

**锚点位 = 长度(点)**

**下标 = 位置**

`while 下标 < 长度(点) and 锚点位 == 长度(点)`

`if 点[下标] == 35`

**锚点位 = 下标**

`end`
**下标 = 下标 + 1**

`end`
**片段 = ""**

`if 锚点位 < 长度(点)`

**片段 = 片段文本(点, 锚点位 + 1, 长度(点))**

`end`
**查询位 = 锚点位**

**下标 = 位置**

`while 下标 < 锚点位 and 查询位 == 锚点位`

`if 点[下标] == 63`

**查询位 = 下标**

`end`
**下标 = 下标 + 1**

`end`
**查询 = ""**

`if 查询位 < 锚点位`

**查询 = 片段文本(点, 查询位 + 1, 锚点位)**

`end`
**路径位 = 查询位**

**下标 = 位置**

`while 下标 < 查询位 and 路径位 == 查询位`

`if 点[下标] == 47`

**路径位 = 下标**

`end`
**下标 = 下标 + 1**

`end`
**路径 = ""**

`if 路径位 < 查询位`

**路径 = 片段文本(点, 路径位, 查询位)**

`end`
**权限文本 = 片段文本(点, 位置, 路径位)**

**权点 = text.codepoints(权限文本)**

`if 长度(权点) == 0`

`return {ok: false, code: "http.invalid_url", message: "URL 缺少主机名"}`

`end`
**主机 = ""**

**端口 = None**

`if 权点[0] == 91`

**右括号 = -1**

**下标 = 1**

`while 下标 < 长度(权点) and 右括号 < 0`

`if 权点[下标] == 93`

**右括号 = 下标**

`end`
**下标 = 下标 + 1**

`end`
`if 右括号 <= 1`

`return {ok: false, code: "http.invalid_url", message: "IPv6 主机括号未闭合"}`

`end`
**主机 = 片段文本(权点, 0, 右括号 + 1)**

`if 右括号 + 1 < 长度(权点)`

`if 权点[右括号 + 1] != 58`

`return {ok: false, code: "http.invalid_url", message: "IPv6 主机后只能接 :端口"}`

`end`
**端口解析 = 解析纯整数(片段文本(权点, 右括号 + 2, 长度(权点)))**

`if not 端口解析.ok or 端口解析.value < 1 or 端口解析.value > 65535`

`return {ok: false, code: "http.invalid_port", message: "URL 端口必须是 1..=65535 的整数"}`

`end`
**端口 = 端口解析.value**

`end`
`else`
`if true`

**冒号位 = -1**

**下标 = 0**

`while 下标 < 长度(权点)`

`if 权点[下标] == 58`

**冒号位 = 下标**

`end`
**下标 = 下标 + 1**

`end`
`if 冒号位 >= 0`

**主机 = 片段文本(权点, 0, 冒号位)**

**端口解析 = 解析纯整数(片段文本(权点, 冒号位 + 1, 长度(权点)))**

`if not 端口解析.ok or 端口解析.value < 1 or 端口解析.value > 65535`

`return {ok: false, code: "http.invalid_port", message: "URL 端口必须是 1..=65535 的整数"}`

`end`
**端口 = 端口解析.value**

`else`
`if true`

**主机 = 权限文本**

`end`
`end`
`end`
`end`
`if 主机 == ""`

`return {ok: false, code: "http.invalid_url", message: "URL 主机名不能为空"}`

`end`
`return {ok: true, value: {scheme: 协议, host: 主机, port: 端口, path: 路径, query: 查询, fragment: 片段}}`

## 按码点分割

`params(内容, 分隔码)`

**点 = text.codepoints(内容)**

**结果 = []**

**起 = 0**

**下标 = 0**

`while 下标 < 长度(点)`

`if 点[下标] == 分隔码`

**结果 = list.append(结果, 片段文本(点, 起, 下标))**

**起 = 下标 + 1**

`end`
**下标 = 下标 + 1**

`end`
`return list.append(结果, 片段文本(点, 起, 长度(点)))`

## 解析查询

`params(内容)`

解析 URL 查询串为 Map；单次出现的键值为 Text，重复出现的键值为 List<Text>。
自动跳过前导 ? 并对键和值执行百分号解码（含 + 转空格）。

`if 类型(内容) != "Text"`

`return {ok: false, code: "http.invalid_input", message: "查询串必须是文本"}`

`end`
**点 = text.codepoints(内容)**

**源 = 内容**

`if 长度(点) > 0 and 点[0] == 63`

**源 = 片段文本(点, 1, 长度(点))**

`end`
`if 源 == ""`

`return {ok: true, value: {}}`

`end`
**对表 = 按码点分割(源, 38)**

**结果 = {}**

**下标 = 0**

`while 下标 < 长度(对表)`

**项 = 对表[下标]**

`if 项 != ""`

**项点 = text.codepoints(项)**

**等号 = -1**

**位 = 0**

`while 位 < 长度(项点) and 等号 < 0`

`if 项点[位] == 61`

**等号 = 位**

`end`
**位 = 位 + 1**

`end`
**原键 = 项**

**原值 = ""**

`if 等号 >= 0`

**原键 = 片段文本(项点, 0, 等号)**

**原值 = 片段文本(项点, 等号 + 1, 长度(项点))**

`end`
**解键 = 百分号解码(原键, true)**

`if not 解键.ok`

`return 解键`

`end`
**解值 = 百分号解码(原值, true)**

`if not 解值.ok`

`return 解值`

`end`
**键 = 解键.value**

**值 = 解值.value**

`if map.has(结果, 键)`

**已有 = map.get(结果, 键)**

`if 类型(已有) == "List"`

**结果 = map.set(结果, 键, list.append(已有, 值))**

`else`
`if true`

**结果 = map.set(结果, 键, [已有, 值])**

`end`
`end`
`else`
`if true`

**结果 = map.set(结果, 键, 值)**

`end`
`end`
`end`
**下标 = 下标 + 1**

`end`
`return {ok: true, value: 结果}`

## 格式化查询

`params(映射)`

按键名字典序把 Map 格式化为百分号编码查询串；值为 List 时按列表顺序输出重复键。

`if 类型(映射) != "Map"`

`return {ok: false, code: "http.invalid_input", message: "查询映射必须是 Map"}`

`end`
**键表 = map.keys(映射)**

**片段 = []**

**下标 = 0**

`while 下标 < 长度(键表)`

**键 = 键表[下标]**

**编键 = 百分号编码(键)**

`if not 编键.ok`

`return 编键`

`end`
**值 = map.get(映射, 键)**

`if 类型(值) == "List"`

**项位 = 0**

`while 项位 < 长度(值)`

**编值 = 百分号编码(文本(值[项位]))**

`if not 编值.ok`

`return 编值`

`end`
**片段 = list.append(片段, 编键.value + "=" + 编值.value)**

**项位 = 项位 + 1**

`end`
`else`
`if true`

**编值 = 百分号编码(文本(值))**

`if not 编值.ok`

`return 编值`

`end`
**片段 = list.append(片段, 编键.value + "=" + 编值.value)**

`end`
`end`
**下标 = 下标 + 1**

`end`
**结果 = ""**

**下标 = 0**

`while 下标 < 长度(片段)`

`if 下标 > 0`

**结果 = 结果 + "&"**

`end`
**结果 = 结果 + 片段[下标]**

**下标 = 下标 + 1**

`end`
`return {ok: true, value: 结果}`

## 拆分响应Cookie条目

`params(内容)`

拆分逗号合并的多条 Set-Cookie，跳过 Expires 日期中的逗号。

**点 = text.codepoints(内容)**

**条目 = []**

**起 = 0**

**下标 = 0**

`while 下标 < 长度(点)`

`if 点[下标] == 44`

**后续 = 片段文本(点, 下标 + 1, 长度(点))**

**后点 = text.codepoints(去空白(后续))**

**有等号 = false**

**扫 = 0**

`while 扫 < 长度(后点) and 后点[扫] != 59 and 后点[扫] != 44 and not 有等号`

`if 后点[扫] == 61`

**有等号 = true**

`end`
**扫 = 扫 + 1**

`end`
`if 有等号`

**条目 = list.append(条目, 去空白(片段文本(点, 起, 下标)))**

**起 = 下标 + 1**

`end`
`end`
**下标 = 下标 + 1**

`end`
**条目 = list.append(条目, 去空白(片段文本(点, 起, 长度(点))))**

`return 条目`

## 拆分首等号

`params(内容)`

**点 = text.codepoints(内容)**

**下标 = 0**

`while 下标 < 长度(点)`

`if 点[下标] == 61`

`return {found: true, key: 去空白(片段文本(点, 0, 下标)), value: 去空白(片段文本(点, 下标 + 1, 长度(点)))}`

`end`
**下标 = 下标 + 1**

`end`
`return {found: false, key: 去空白(内容), value: ""}`

## 解析Cookie

`params(内容, 是响应 = false)`

解析请求 Cookie（"a=1; b=2"）或响应 Set-Cookie（含 Path、Domain、Expires、Max-Age、
HttpOnly、Secure、SameSite），返回 {ok: true, value: List<Map>}。

`if 类型(内容) != "Text"`

`return {ok: false, code: "http.invalid_cookie", message: "Cookie 输入必须是文本"}`

`end`
`if 类型(是响应) != "Bool"`

`return {ok: false, code: "http.invalid_cookie", message: "是响应 必须是 Bool"}`

`end`
`if 去空白(内容) == ""`

`return {ok: true, value: []}`

`end`
`if not 是响应`

**段表 = 按码点分割(内容, 59)**

**结果 = []**

**下标 = 0**

`while 下标 < 长度(段表)`

**项 = 去空白(段表[下标])**

`if 项 != ""`

**对 = 拆分首等号(项)**

`if not 对.found or 对.key == ""`

`return {ok: false, code: "http.invalid_cookie", message: "请求 Cookie 缺少有效的 键=值 对"}`

`end`
**结果 = list.append(结果, {name: 对.key, value: 对.value})**

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true, value: 结果}`

`end`
**条目表 = 拆分响应Cookie条目(内容)**

**结果 = []**

**下标 = 0**

`while 下标 < 长度(条目表)`

**条目 = 条目表[下标]**

`if 条目 != ""`

**段表 = 按码点分割(条目, 59)**

**主对 = 拆分首等号(段表[0])**

`if not 主对.found or 主对.key == ""`

`return {ok: false, code: "http.invalid_cookie", message: "Set-Cookie 缺少有效的 名称=值"}`

`end`
**记录 = {name: 主对.key, value: 主对.value, http_only: false, secure: false}**

**属性位 = 1**

`while 属性位 < 长度(段表)`

**原属性 = 去空白(段表[属性位])**

`if 原属性 != ""`

**属性对 = 拆分首等号(原属性)**

**低名 = 转小写ASCII(属性对.key)**

`if 低名 == "httponly"`

**记录 = map.set(记录, "http_only", true)**

`else`
`if 低名 == "secure"`

**记录 = map.set(记录, "secure", true)**

`else`
`if 低名 == "path"`

**记录 = map.set(记录, "path", 属性对.value)**

`else`
`if 低名 == "domain"`

**记录 = map.set(记录, "domain", 属性对.value)**

`else`
`if 低名 == "expires"`

**记录 = map.set(记录, "expires", 属性对.value)**

`else`
`if 低名 == "samesite"`

**记录 = map.set(记录, "same_site", 属性对.value)**

`else`
`if 低名 == "max-age"`

**秒 = 解析纯整数(属性对.value)**

`if 秒.ok`

**记录 = map.set(记录, "max_age", 秒.value)**

`else`
`if true`

`return {ok: false, code: "http.invalid_cookie", message: "Set-Cookie Max-Age 必须是非负整数"}`

`end`
`end`
`end`
`end`
`end`
`end`
`end`
`end`
`end`
`end`
**属性位 = 属性位 + 1**

`end`
**结果 = list.append(结果, 记录)**

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true, value: 结果}`

## 规范换行

`params(内容)`

**点 = text.codepoints(内容)**

**结果 = ""**

**下标 = 0**

`while 下标 < 长度(点)`

`if 点[下标] == 13 and 下标 + 1 < 长度(点) and 点[下标 + 1] == 10`

**结果 = 结果 + "\n"**

**下标 = 下标 + 2**

`else`
`if true`

**结果 = 结果 + text.from_codepoint(点[下标])**

**下标 = 下标 + 1**

`end`
`end`
`end`
`return 结果`

## 提取引号参数

`params(内容, 键名)`

**段表 = 按码点分割(内容, 59)**

**目标 = 转小写ASCII(键名)**

**下标 = 0**

`while 下标 < 长度(段表)`

**对 = 拆分首等号(段表[下标])**

`if 对.found and 转小写ASCII(对.key) == 目标`

**值 = 对.value**

**点 = text.codepoints(值)**

`if 长度(点) >= 2 and 点[0] == 34 and 点[长度(点) - 1] == 34`

`return 片段文本(点, 1, 长度(点) - 1)`

`end`
`return 值`

`end`
**下标 = 下标 + 1**

`end`
`return None`

## 解析多段

`params(正文, 边界)`

解析 multipart/form-data 正文（支持 CRLF 或 LF），返回
{ok: true, value: List<{name, filename, content_type, value}>}。
缺少边界或缺少结束标记 --边界-- 返回可恢复错误。

`if 类型(正文) != "Text"`

`return {ok: false, code: "http.invalid_multipart", message: "多段正文必须是文本"}`

`end`
`if 类型(边界) != "Text" or 边界 == ""`

`return {ok: false, code: "http.invalid_boundary", message: "multipart 边界必须是非空文本"}`

`end`
**规范文 = 规范换行(正文)**

**行表 = 按码点分割(规范文, 10)**

**起界 = "--" + 边界**

**终界 = "--" + 边界 + "--"**

**找到结束 = false**

**分段行 = []**

**当前段 = []**

**段内 = false**

**下标 = 0**

`while 下标 < 长度(行表) and not 找到结束`

**行 = 行表[下标]**

`if 行 == 终界`

`if 段内`

**分段行 = list.append(分段行, 当前段)**

`end`
**找到结束 = true**

`else`
`if 行 == 起界`

`if 段内`

**分段行 = list.append(分段行, 当前段)**

`end`
**当前段 = []**

**段内 = true**

`else`
`if 段内`

**当前段 = list.append(当前段, 行)**

`end`
`end`
`end`
**下标 = 下标 + 1**

`end`
`if not 找到结束`

`return {ok: false, code: "http.invalid_multipart", message: "multipart 缺少结束边界"}`

`end`
**结果 = []**

**段号 = 0**

`while 段号 < 长度(分段行)`

**段行 = 分段行[段号]**

**空行位 = -1**

**位 = 0**

`while 位 < 长度(段行) and 空行位 < 0`

`if 段行[位] == ""`

**空行位 = 位**

`end`
**位 = 位 + 1**

`end`
`if 空行位 < 0`

`return {ok: false, code: "http.invalid_multipart", message: "multipart 分段缺少头部与正文分隔空行"}`

`end`
**名称 = None**

**文件名 = None**

**类型值 = None**

**头位 = 0**

`while 头位 < 空行位`

**头行 = 段行[头位]**

**点 = text.codepoints(头行)**

**冒号 = -1**

**扫 = 0**

`while 扫 < 长度(点) and 冒号 < 0`

`if 点[扫] == 58`

**冒号 = 扫**

`end`
**扫 = 扫 + 1**

`end`
`if 冒号 > 0`

**头名 = 转小写ASCII(去空白(片段文本(点, 0, 冒号)))**

**头值 = 去空白(片段文本(点, 冒号 + 1, 长度(点)))**

`if 头名 == "content-disposition"`

**名称 = 提取引号参数(头值, "name")**

**文件名 = 提取引号参数(头值, "filename")**

`else`
`if 头名 == "content-type"`

**类型值 = 头值**

`end`
`end`
`end`
**头位 = 头位 + 1**

`end`
**体文 = ""**

**体位 = 空行位 + 1**

`while 体位 < 长度(段行)`

`if 体位 > 空行位 + 1`

**体文 = 体文 + "\n"**

`end`
**体文 = 体文 + 段行[体位]**

**体位 = 体位 + 1**

`end`
**结果 = list.append(结果, {name: 名称, filename: 文件名, content_type: 类型值, value: 体文})**

**段号 = 段号 + 1**

`end`
`return {ok: true, value: 结果}`

## 解析SSE

`params(内容)`

按通用 Server-Sent Events 分帧规范解析事件流（不耦合模型事件结构），返回
{ok: true, value: List<{event, data, id, retry}>}。忽略冒号注释行，多行 data 用换行连接。

`if 类型(内容) != "Text"`

`return {ok: false, code: "http.invalid_sse", message: "SSE 输入必须是文本"}`

`end`
**规范文 = 规范换行(内容)**

**行表 = 按码点分割(规范文, 10)**

**事件表 = []**

**事件名 = "message"**

**数据行 = []**

**标识 = None**

**重试 = None**

**有字段 = false**

**下标 = 0**

`while 下标 < 长度(行表)`

**行 = 行表[下标]**

`if 行 == ""`

`if 有字段`

**数据文本 = ""**

**数据位 = 0**

`while 数据位 < 长度(数据行)`

`if 数据位 > 0`

**数据文本 = 数据文本 + "\n"**

`end`
**数据文本 = 数据文本 + 数据行[数据位]**

**数据位 = 数据位 + 1**

`end`
**事件表 = list.append(事件表, {event: 事件名, data: 数据文本, id: 标识, retry: 重试})**

**事件名 = "message"**

**数据行 = []**

**标识 = None**

**重试 = None**

**有字段 = false**

`end`
`else`
`if true`

**点 = text.codepoints(行)**

`if 长度(点) > 0 and 点[0] != 58`

**冒号 = -1**

**扫 = 0**

`while 扫 < 长度(点) and 冒号 < 0`

`if 点[扫] == 58`

**冒号 = 扫**

`end`
**扫 = 扫 + 1**

`end`
**字段名 = 行**

**字段值 = ""**

`if 冒号 >= 0`

**字段名 = 片段文本(点, 0, 冒号)**

**值起 = 冒号 + 1**

`if 值起 < 长度(点) and 点[值起] == 32`

**值起 = 值起 + 1**

`end`
**字段值 = 片段文本(点, 值起, 长度(点))**

`end`
`if 字段名 == "event"`

**事件名 = 字段值**

**有字段 = true**

`else`
`if 字段名 == "data"`

**数据行 = list.append(数据行, 字段值)**

**有字段 = true**

`else`
`if 字段名 == "id"`

**标识 = 字段值**

**有字段 = true**

`else`
`if 字段名 == "retry"`

**数 = 解析纯整数(字段值)**

`if 数.ok`

**重试 = 数.value**

**有字段 = true**

`end`
`end`
`end`
`end`
`end`
`end`
`end`
`end`
**下标 = 下标 + 1**

`end`
`return {ok: true, value: 事件表}`

## 读取头值不区分大小写

`params(头映射, 目标名)`

**目标低 = 转小写ASCII(目标名)**

**键表 = map.keys(头映射)**

**下标 = 0**

`while 下标 < 长度(键表)`

**键 = 键表[下标]**

`if 转小写ASCII(键) == 目标低`

`return map.get(头映射, 键)`

`end`
**下标 = 下标 + 1**

`end`
`return None`

## 写入流字节

`params(流, 字节表)`

**总长 = 长度(字节表)**

**页 = (总长 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
**内存 = memory.new(页, 页)**

**下标 = 0**

`while 下标 < 总长`

**`内存[下标] = 字节表[下标]`**

**下标 = 下标 + 1**

`end`
**已写 = 0**

`while 已写 < 总长`

**本次 = resource.write(流, 内存, 已写, 总长 - 已写)**

`if not 本次.ok`

`return 本次`

`end`
`if 本次.value.count == 0`

`return {ok: false, code: "http.write_zero", message: "底层流写入未推进"}`

`end`
**已写 = 已写 + 本次.value.count**

`end`
`return {ok: true, value: {count: 已写}}`

## 读取流有界字节

`params(流, 最大字节)`

**结果 = []**

**内存 = memory.new(1, 1)**

**继续 = true**

`while 继续`

**读 = resource.read(流, 内存, 0, 65536)**

`if not 读.ok`

`return 读`

`end`
**数 = 读.value.count**

`if 长度(结果) + 数 > 最大字节`

`return {ok: false, code: "http.response_too_large", message: "HTTP 响应大小超过预算上限"}`

`end`
**下标 = 0**

`while 下标 < 数`

**结果 = list.append(结果, 内存[下标])**

**下标 = 下标 + 1**

`end`
`if 读.value.eof or 数 == 0`

**继续 = false**

`end`
`end`
`return {ok: true, value: 结果}`

## 下载到文件

`params(地址, 目标路径, 选项 = None)`

受控下载二进制或文本 HTTP 响应到本地文件。
先完整校验 URL、选项与目标路径，非法参数或未授权时不发起任何网络请求；
先校验响应状态（2xx）、分块/Content-Length 完整性与字节预算，全部通过后再原子写入目标文件，
下载中断或服务端错误时原文件保持不变。

**解析结果 = 解析URL(地址)**

`if not 解析结果.ok`

`return 解析结果`

`end`
**u = 解析结果.value**

`if u.scheme != "http" and u.scheme != "https"`

`return {ok: false, code: "http.unsupported_scheme", message: "仅支持 http 或 https 协议: " + u.scheme}`

`end`
`if 类型(目标路径) != "Text" or 目标路径 == ""`

`return {ok: false, code: "http.invalid_options", message: "目标路径必须是非空文本"}`

`end`
**最大字节 = 8388608**

**额外头 = []**

`if 选项 != None`

`if 类型(选项) != "Map"`

`return {ok: false, code: "http.invalid_options", message: "选项必须是 Map 或 None"}`

`end`
`if map.has(选项, "max_bytes")`

**mb = map.get(选项, "max_bytes")**

`if 类型(mb) != "Int" or mb < 1 or mb > 8388608`

`return {ok: false, code: "http.invalid_options", message: "max_bytes 必须是 1..=8388608 的整数"}`

`end`
**最大字节 = mb**

`end`
`if map.has(选项, "headers")`

**h = map.get(选项, "headers")**

`if 类型(h) != "List"`

`return {ok: false, code: "http.invalid_options", message: "headers 必须是 [名, 值] 列表"}`

`end`
**额外头 = h**

`end`
`end`
**默认端口 = 80**

**传输 = "tcp"**

`if u.scheme == "https"`

**默认端口 = 443**

**传输 = "tls"**

`end`
**端口 = 默认端口**

`if u.port != None`

**端口 = u.port**

`end`
**端点 = u.host + ":" + 文本(端口)**

**请求路径 = u.path**

`if 请求路径 == ""`

**请求路径 = "/"**

`end`
`if u.query != ""`

**请求路径 = 请求路径 + "?" + u.query**

`end`
**头表 = list.concat([["Host", u.host], ["Connection", "close"]], 额外头)**

**请求字节 = 构建请求字节("GET", 请求路径, 头表, [])**

**连接 = resource.open(传输, 端点, ["read", "write"])**

**写 = 写入流字节(连接, 请求字节)**

`if not 写.ok`

**关 = resource.close(连接)**

`return 写`

`end`
**读 = 读取流有界字节(连接, 最大字节 + 65536)**

**关闭连接 = resource.close(连接)**

`if not 读.ok`

`return 读`

`end`
**响应 = 解析响应字节(读.value)**

`if not 响应.ok`

`return 响应`

`end`
**状态 = 响应.value.status**

`if 状态 < 200 or 状态 >= 300`

`return {ok: false, code: "http.http_status", status: 状态, reason: 响应.value.reason, message: "HTTP 响应状态非 2xx，已保留原文件"}`

`end`
**体 = 响应.value.body**

`if 长度(体) > 最大字节`

`return {ok: false, code: "http.response_too_large", message: "HTTP 响应正文超过 max_bytes 上限，已保留原文件"}`

`end`
**声明长度 = 读取头值不区分大小写(响应.value.headers, "content-length")**

`if 声明长度 != None`

**长数 = 解析纯整数(去空白(声明长度))**

`if not 长数.ok`

`return {ok: false, code: "http.invalid", message: "Content-Length 不是有效非负整数，已保留原文件"}`

`end`
`if 长度(体) != 长数.value`

`return {ok: false, code: "http.truncated_body", expected: 长数.value, actual: 长度(体), message: "HTTP 响应正文被截断，已保留原文件"}`

`end`
`end`
**文件 = resource.open("file", 目标路径, ["write"])**

**写文件 = 写入流字节(文件, 体)**

**关文件 = resource.close(文件)**

`if not 写文件.ok`

`return 写文件`

`end`
`if not 关文件.ok`

`return 关文件`

`end`
`return {ok: true, value: {status: 状态, bytes: 长度(体), headers: 响应.value.headers}}`
