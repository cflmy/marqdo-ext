---
import:
  fs_lib: "std:fs/file"
---

# @exec storage

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 校验对象键

`params(键)`

校验对象存储键：禁止空键、前导/尾随斜杠、空段、反斜杠、控制字符、驱动器前缀以及 . / .. 路径穿越段。

`if 类型(键) != "Text" or 键 == ""`

`return 失败("storage.invalid_key", "对象键必须是非空文本")`

`end`
**点 = text.codepoints(键)**

`if 点[0] == 47 or 点[长度(点) - 1] == 47`

`return 失败("storage.path_escape", "对象键不能以 / 开头或结尾")`

`end`
`if 长度(点) >= 2 and 点[1] == 58`

`return 失败("storage.path_escape", "对象键不能包含驱动器前缀")`

`end`
**段 = ""**

**段表 = []**

**i = 0**

`while i < 长度(点)`

**c = 点[i]**

`if c < 32 or c == 127 or c == 92`

`return 失败("storage.path_escape", "对象键包含非法控制字符或反斜杠")`

`end`
`if c == 47`

`if 段 == "" or 段 == "." or 段 == ".."`

`return 失败("storage.path_escape", "对象键包含非法或越界路径段")`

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

`return 失败("storage.path_escape", "对象键包含非法或越界路径段")`

`end`
**段表 = list.append(段表, 段)**

`return 成功({key: 键, parts: 段表})`

## 校验字节

`params(字节表)`

`if 类型(字节表) != "List" or 长度(字节表) > 8388608`

`return 失败("storage.invalid_bytes", "对象内容必须是上限 8 MiB 的字节列表")`

`end`
**i = 0**

`while i < 长度(字节表)`

**b = 字节表[i]**

`if 类型(b) != "Int" or b < 0 or b > 255`

`return 失败("storage.invalid_bytes", "对象字节必须是 0..=255 整数")`

`end`
**i = i + 1**

`end`
`return 成功(长度(字节表))`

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

## 写入对象

`params(根目录, 键, 字节列表)`

在受限 根目录 内写入无损二进制对象；越界键或非法字节在触及文件系统前拒绝。

`if 类型(根目录) != "Text" or 根目录 == ""`

`return 失败("storage.invalid_root", "存储根目录必须是非空文本")`

`end`
**键校 = 校验对象键(键)**

`if not 键校.ok`

`return 键校`

`end`
**字校 = 校验字节(字节列表)**

`if not 字校.ok`

`return 字校`

`end`
**建 = 确保父目录(根目录, 键校.value.parts)**

`if not 建.ok`

`return 建`

`end`
**总长 = 字校.value**

**页 = (总长 + 65535) // 65536**

`if 页 < 1`

**页 = 1**

`end`
**内存 = memory.new(页, 页)**

**i = 0**

`while i < 总长`

**`内存[i] = 字节列表[i]`**

**i = i + 1**

`end`
**目标 = 根目录 + "/" + 键**

**流 = resource.open("file", 目标, ["write"])**

**写 = resource.write(流, 内存, 0, 总长)**

**关 = resource.close(流)**

`if not 写.ok`

`return 写`

`end`
`if not 关.ok`

`return 关`

`end`
`return 成功({key: 键, bytes: 写.value.count})`

## 读取对象

`params(根目录, 键)`

无损读取受限 根目录 内对象字节；越界键立即拒绝，不访问文件系统。

`if 类型(根目录) != "Text" or 根目录 == ""`

`return 失败("storage.invalid_root", "存储根目录必须是非空文本")`

`end`
**键校 = 校验对象键(键)**

`if not 键校.ok`

`return 键校`

`end`
**目标 = 根目录 + "/" + 键**

**查 = fs_lib.存在(目标)**

`if not 查.ok`

`return 查`

`end`
`if not 查.value`

`return 失败("storage.not_found", "对象不存在: " + 键)`

`end`
**流 = resource.open("file", 目标, ["read"])**

**内存 = memory.new(1, 128)**

**已读 = 0**

**结束 = false**

**错误 = None**

`while not 结束 and 错误 == None`

`if 已读 >= memory.size(内存) * 65536`

`if memory.size(内存) >= 128`

**错误 = 失败("storage.too_large", "对象超过 8 MiB 上限")**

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
**字节 = []**

**i = 0**

`while i < 已读`

**字节 = list.append(字节, 内存[i])**

**i = i + 1**

`end`
`return 成功(字节)`

## 删除对象

`params(根目录, 键)`

`if 类型(根目录) != "Text" or 根目录 == ""`

`return 失败("storage.invalid_root", "存储根目录必须是非空文本")`

`end`
**键校 = 校验对象键(键)**

`if not 键校.ok`

`return 键校`

`end`
`return fs_lib.删除(根目录 + "/" + 键)`
