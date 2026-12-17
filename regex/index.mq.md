
# @exec regex
## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 包含

`params(列表, 值)`

**结果 = false**

**下标 = 0**

`while 下标 < 长度(列表) and not 结果`

`if 列表[下标] == 值`

**结果 = true**

`else`
`if true`

**忽略 = 0**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return 结果`

## 去头

`params(列表)`

**结果 = []**

**下标 = 1**

`while 下标 < 长度(列表)`

**结果 = list.append(结果, 列表[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 设置最后

`params(列表, 值)`

**结果 = []**

**下标 = 0**

`while 下标 < 长度(列表)`

`if 下标 + 1 == 长度(列表)`

**结果 = list.append(结果, 值)**

`else`
`if true`

**结果 = list.append(结果, 列表[下标])**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return 结果`

## 片段

`params(点, 起点, 终点)`

**结果 = ""**

**下标 = 起点**

`while 下标 < 终点`

**结果 = 结果 + text.from_codepoint(点[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 是数字

`params(码点)`

`return 码点 >= 48 and 码点 <= 57`

## 是单词字符

`params(码点)`

`return (码点 >= 48 and 码点 <= 57) or (码点 >= 65 and 码点 <= 90) or (码点 >= 97 and 码点 <= 122) or 码点 == 95`

## 是空白字符

`params(码点)`

`return 码点 == 9 or 码点 == 10 or 码点 == 11 or 码点 == 12 or 码点 == 13 or 码点 == 32`

## 简写令牌

`params(名称, 否定)`

`return {kind: "shorthand", value: 名称, neg: 否定, min: 1, max: 1}`

## 字面令牌

`params(码点)`

包含数量词，默认恰好一次。

`return {kind: "literal", value: 码点, neg: false, min: 1, max: 1}`

## 任意令牌

`params()`

`return {kind: "any", value: 0, neg: false, min: 1, max: 1}`

## 类令牌

`params(集合, 否定)`

`return {kind: "class", value: 集合, neg: 否定, min: 1, max: 1}`

## 锚点令牌

`params(方向)`

`return {kind: "anchor", value: 方向, neg: false, min: 1, max: 1}`

## 设置量词

`params(令牌, 码点)`

`if 码点 == 42`

`return {kind: 令牌.kind, value: 令牌.value, neg: 令牌.neg, min: 0, max: -1}`

`else`
`if 码点 == 43`

`return {kind: 令牌.kind, value: 令牌.value, neg: 令牌.neg, min: 1, max: -1}`

`end`
`end`
`return {kind: 令牌.kind, value: 令牌.value, neg: 令牌.neg, min: 0, max: 1}`

## 编译类

`params(点, 位置)`

**当前 = 位置 + 1**

**否定 = false**

`if 当前 < 长度(点) and 点[当前] == 94`

**否定 = true**

**当前 = 当前 + 1**

`else`
`if true`

**忽略否定 = 0**

`end`
`end`
**集合 = []**

**完成 = false**

**错误 = ""**

`while 当前 < 长度(点) and not 完成 and 错误 == ""`

**码点 = 点[当前]**

`if 码点 == 93`

**完成 = true**

**当前 = 当前 + 1**

`else`
`if 码点 == 92`

`if 当前 + 1 >= 长度(点)`

**错误 = "regex.invalid"**

`else`
`if true`

**集合 = list.append(集合, 点[当前 + 1])**

**当前 = 当前 + 2**

`end`
`end`
`else`
`if 当前 + 2 < 长度(点) and 点[当前 + 1] == 45 and 点[当前 + 2] != 93`

**开始 = 码点**

**结束 = 点[当前 + 2]**

`if 开始 > 结束`

**错误 = "regex.invalid"**

`else`
`if true`

**值 = 开始**

`while 值 <= 结束`

**集合 = list.append(集合, 值)**

**值 = 值 + 1**

`end`
**当前 = 当前 + 3**

`end`
`end`
`else`
`if true`

**集合 = list.append(集合, 码点)**

**当前 = 当前 + 1**

`end`
`end`
`end`
`end`
`end`
`if not 完成`

`return 失败("regex.invalid", "字符类未闭合")`

`else`
`if 错误 != ""`

`return 失败(错误, "字符类范围无效")`

`end`
`end`
`return 成功({set: 集合, neg: 否定, next: 当前})`

## 编译

`params(点, 位置)`

**令牌表 = []**

**当前 = 位置**

**错误 = ""**

**代码 = ""**

`while 当前 < 长度(点) and 错误 == ""`

**码点 = 点[当前]**

`if 码点 == 94`

**令牌表 = list.append(令牌表, 锚点令牌("start"))**

**当前 = 当前 + 1**

`else`
`if 码点 == 36`

**令牌表 = list.append(令牌表, 锚点令牌("end"))**

**当前 = 当前 + 1**

`else`
`if 码点 == 91`

**类结果 = 编译类(点, 当前)**

`if not 类结果.ok`

**错误 = 类结果.code**

**代码 = 类结果.message**

`else`
`if true`

**令牌表 = list.append(令牌表, 类令牌(类结果.value.set, 类结果.value.neg))**

**当前 = 类结果.value.next**

`end`
`end`
`else`
`if 码点 == 92`

`if 当前 + 1 >= 长度(点)`

**错误 = "regex.invalid"**

**代码 = "转义缺少字符"**

`else`
`if true`

**转义码 = 点[当前 + 1]**

`if 转义码 == 100`

**令牌表 = list.append(令牌表, 简写令牌("d", false))**

`else`
`if 转义码 == 68`

**令牌表 = list.append(令牌表, 简写令牌("d", true))**

`else`
`if 转义码 == 119`

**令牌表 = list.append(令牌表, 简写令牌("w", false))**

`else`
`if 转义码 == 87`

**令牌表 = list.append(令牌表, 简写令牌("w", true))**

`else`
`if 转义码 == 115`

**令牌表 = list.append(令牌表, 简写令牌("s", false))**

`else`
`if 转义码 == 83`

**令牌表 = list.append(令牌表, 简写令牌("s", true))**

`else`
`if true`

**令牌表 = list.append(令牌表, 字面令牌(转义码))**

`end`
`end`
`end`
`end`
`end`
`end`
`end`
**当前 = 当前 + 2**

`end`
`end`
`else`
`if 码点 == 46`

**令牌表 = list.append(令牌表, 任意令牌())**

**当前 = 当前 + 1**

`else`
`if 码点 == 40 or 码点 == 41 or 码点 == 124`

**错误 = "regex.unsupported"**

**代码 = "不支持分组或选择"**

`else`
`if 码点 == 42 or 码点 == 43 or 码点 == 63`

**错误 = "regex.invalid"**

**代码 = "量词没有前一项"**

`else`
`if true`

**令牌表 = list.append(令牌表, 字面令牌(码点))**

**当前 = 当前 + 1**

`end`
`end`
`end`
`end`
`end`
`end`
`end`
`end`
`while 错误 == "" and 当前 < 长度(点) and (点[当前] == 42 or 点[当前] == 43 or 点[当前] == 63)`

**令牌表 = 设置最后(令牌表, 设置量词(令牌表[长度(令牌表) - 1], 点[当前]))**

**当前 = 当前 + 1**

`while 当前 < 长度(点) and (点[当前] == 42 or 点[当前] == 43 or 点[当前] == 63)`

**错误 = "regex.invalid"**

**代码 = "连续量词无效"**

`end`
`end`
`end`
`if 错误 != ""`

`return 失败(错误, 代码)`

`end`
`return 成功(令牌表)`

## 单字符匹配

`params(令牌, 码点)`

**类别 = 令牌.kind**

`if 类别 == "any"`

`return true`

`else`
`if 类别 == "literal"`

`return 令牌.value == 码点`

`else`
`if 类别 == "class"`

`return 包含(令牌.value, 码点) != 令牌.neg`

`else`
`if 类别 == "shorthand"`

**命中 = false**

`if 令牌.value == "d"`

**命中 = 是数字(码点)**

`else`
`if 令牌.value == "w"`

**命中 = 是单词字符(码点)**

`else`
`if 令牌.value == "s"`

**命中 = 是空白字符(码点)**

`end`
`end`
`end`
`return 命中 != 令牌.neg`

`end`
`end`
`end`
`end`
`return false`

## 尝试匹配

`params(令牌, 下标, 当前, 点, 位置, 次数, 要求结束)`

**下限 = 当前.min**

**上限 = 当前.max**

`if 次数 >= 下限 and 匹配序列(令牌, 下标 + 1, 点, 位置, 要求结束)`

`return true`

`else`
`if 上限 >= 0 and 次数 >= 上限`

`return false`

`else`
`if 位置 < 长度(点) and 单字符匹配(当前, 点[位置])`

`return 尝试匹配(令牌, 下标, 当前, 点, 位置 + 1, 次数 + 1, 要求结束)`

`end`
`end`
`end`
`return false`

## 匹配序列

`params(令牌, 下标, 点, 位置, 要求结束)`

`if 下标 >= 长度(令牌)`

`if 要求结束`

`return 位置 == 长度(点)`

`end`
`return true`

`end`
**当前 = 令牌[下标]**

`if 当前.kind == "anchor"`

`if 当前.value == "start" and 位置 == 0`

`return 匹配序列(令牌, 下标 + 1, 点, 位置, 要求结束)`

`else`
`if 当前.value == "end" and 位置 == 长度(点)`

`return 匹配序列(令牌, 下标 + 1, 点, 位置, 要求结束)`

`end`
`end`
`return false`

`end`
`return 尝试匹配(令牌, 下标, 当前, 点, 位置, 0, 要求结束)`

## 匹配

`params(模式, 文本)`

编译后要求整个文本匹配。支持 ^、$、.、*、+、?、
[...] 和 \\ 转义；不支持分组和选择。

**编译结果 = 编译(text.codepoints(模式), 0)**

`if not 编译结果.ok`

`return 编译结果`

`end`
`return {ok: true, value: 匹配序列(编译结果.value, 0, text.codepoints(文本), 0, true)}`

## 搜索

`params(模式, 文本)`

**编译结果 = 编译(text.codepoints(模式), 0)**

`if not 编译结果.ok`

`return 编译结果`

`end`
**令牌 = 编译结果.value**

**点 = text.codepoints(文本)**

**下标 = 0**

**结果 = false**

`while 下标 <= 长度(点) and not 结果`

`if 匹配序列(令牌, 0, 点, 下标, false)`

**结果 = true**

`else`
`if true`

**忽略 = 0**

`end`
`end`
**下标 = 下标 + 1**

`end`
`return 成功(结果)`

## 扩展匹配

`params(模式, 文本)`

使用宿主正则引擎（支持分组、选择、\\d 等）判断是否匹配。模式无效时
返回 regex.invalid。仅项目模式；纯 .mq.md 子集仍由 匹配/搜索 提供。

`return resource.request("regex.match", [模式, 文本])`

## 扩展搜索

`params(模式, 文本)`

`return resource.request("regex.match", [模式, 文本])`

## 捕获

`params(模式, 文本)`

返回 {ok:true, value:{matched:Bool, groups:List<Text|None>}}。下标 0 是
完整匹配；未参与匹配的分组是 None。

`return resource.request("regex.captures", [模式, 文本])`

## 匹配终点

`params(令牌, 下标, 点, 位置)`

贪婪计算从 位置 出发匹配 令牌[下标..] 的最长终点；不匹配返回 -1。

`if 下标 >= 长度(令牌)`

`return 位置`

`end`
**当前 = 令牌[下标]**

`if 当前.kind == "anchor"`

`if 当前.value == "start" and 位置 == 0`

`return 匹配终点(令牌, 下标 + 1, 点, 位置)`

`end`
`if 当前.value == "end" and 位置 == 长度(点)`

`return 匹配终点(令牌, 下标 + 1, 点, 位置)`

`end`
`return -1`

`end`
**下限 = 当前.min**

**上限 = 当前.max**

**最多 = 0**

`while 位置 + 最多 < 长度(点) and (上限 < 0 or 最多 < 上限) and 单字符匹配(当前, 点[位置 + 最多])`

**最多 = 最多 + 1**

`end`
**尝试 = 最多**

`while 尝试 >= 下限`

**终点 = 匹配终点(令牌, 下标 + 1, 点, 位置 + 尝试)**

`if 终点 >= 0`

`return 终点`

`end`
**尝试 = 尝试 - 1**

`end`
`return -1`

## 从位置查找

`params(令牌, 点, 起点)`

**位置 = 起点**

`while 位置 <= 长度(点)`

**终点 = 匹配终点(令牌, 0, 点, 位置)**

`if 终点 >= 0`

`return {matched: true, start: 位置, stop: 终点}`

`end`
**位置 = 位置 + 1**

`end`
`return {matched: false, start: -1, stop: -1}`

## 查找

`params(模式, 输入)`

在纯正则子集中查找首个匹配，返回 {ok: true, value: {matched, text, start, stop}}。
支持 ^、$、.、*、+、?、[...]、\\d/\\D/\\w/\\W/\\s/\\S 与转义；不支持分组与选择。

**编译结果 = 编译(text.codepoints(模式), 0)**

`if not 编译结果.ok`

`return 编译结果`

`end`
**点 = text.codepoints(输入)**

**命中 = 从位置查找(编译结果.value, 点, 0)**

`if not 命中.matched`

`return 成功({matched: false, text: None, start: -1, stop: -1})`

`end`
`return 成功({matched: true, text: 片段(点, 命中.start, 命中.stop), start: 命中.start, stop: 命中.stop})`

## 查找全部

`params(模式, 输入)`

在纯正则子集中按从左到右不重叠顺序查找全部匹配，返回 {ok: true, value: List<Text>}。
遇到空匹配时自动推进 1 个 Unicode 标量，避免死循环。

**编译结果 = 编译(text.codepoints(模式), 0)**

`if not 编译结果.ok`

`return 编译结果`

`end`
**令牌 = 编译结果.value**

**点 = text.codepoints(输入)**

**结果 = []**

**位置 = 0**

**继续 = true**

`while 继续 and 位置 <= 长度(点)`

**命中 = 从位置查找(令牌, 点, 位置)**

`if not 命中.matched`

**继续 = false**

`else`
`if true`

**结果 = list.append(结果, 片段(点, 命中.start, 命中.stop))**

`if 命中.stop > 命中.start`

**位置 = 命中.stop**

`else`
`if 命中.stop < 长度(点)`

**位置 = 命中.stop + 1**

`else`
`if true`

**继续 = false**

`end`
`end`
`end`
`end`
`end`
`end`
`return 成功(结果)`

## 替换

`params(模式, 输入, 替换为, 次数 = None)`

按纯正则子集从左到右不重叠替换为字面文本；次数为 None 表示全部替换，0 表示原样返回。
非法模式即使 次数 = 0 也会返回 regex.invalid；非法 次数 返回 regex.invalid_count。

`if 次数 != None`

`if 类型(次数) != "Int" or 次数 < 0`

`return 失败("regex.invalid_count", "替换次数必须是非负整数或 None")`

`end`
`end`
**编译结果 = 编译(text.codepoints(模式), 0)**

`if not 编译结果.ok`

`return 编译结果`

`end`
`if 次数 == 0`

`return 成功(输入)`

`end`
**令牌 = 编译结果.value**

**点 = text.codepoints(输入)**

**限制 = -1**

`if 次数 != None`

**限制 = 次数**

`end`
**结果 = ""**

**已输出 = 0**

**位置 = 0**

**已替 = 0**

**继续 = true**

`while 继续 and 位置 <= 长度(点) and (限制 < 0 or 已替 < 限制)`

**命中 = 从位置查找(令牌, 点, 位置)**

`if not 命中.matched`

**继续 = false**

`else`
`if true`

**结果 = 结果 + 片段(点, 已输出, 命中.start) + 替换为**

**已输出 = 命中.stop**

**已替 = 已替 + 1**

`if 命中.stop > 命中.start`

**位置 = 命中.stop**

`else`
`if 命中.stop < 长度(点)`

**结果 = 结果 + text.from_codepoint(点[命中.stop])**

**已输出 = 命中.stop + 1**

**位置 = 命中.stop + 1**

`else`
`if true`

**继续 = false**

`end`
`end`
`end`
`end`
`end`
`end`
**结果 = 结果 + 片段(点, 已输出, 长度(点))**

`return 成功(结果)`

## 分割

`params(模式, 输入, 最大次数 = None)`

按纯正则子集拆分文本，返回 {ok: true, value: List<Text>}。
最大次数为 None 表示不限；遇到空匹配时自动推进 1 个 Unicode 标量。

`if 最大次数 != None`

`if 类型(最大次数) != "Int" or 最大次数 < 0`

`return 失败("regex.invalid_count", "最大分割次数必须是非负整数或 None")`

`end`
`end`
**编译结果 = 编译(text.codepoints(模式), 0)**

`if not 编译结果.ok`

`return 编译结果`

`end`
`if 最大次数 == 0`

`return 成功([输入])`

`end`
**令牌 = 编译结果.value**

**点 = text.codepoints(输入)**

**限制 = -1**

`if 最大次数 != None`

**限制 = 最大次数**

`end`
**结果 = []**

**段起 = 0**

**位置 = 0**

**已分 = 0**

**继续 = true**

`while 继续 and 位置 <= 长度(点) and (限制 < 0 or 已分 < 限制)`

**命中 = 从位置查找(令牌, 点, 位置)**

`if not 命中.matched`

**继续 = false**

`else`
`if true`

**结果 = list.append(结果, 片段(点, 段起, 命中.start))**

**段起 = 命中.stop**

**已分 = 已分 + 1**

`if 命中.stop > 命中.start`

**位置 = 命中.stop**

`else`
`if 命中.stop < 长度(点)`

**位置 = 命中.stop + 1**

`else`
`if true`

**继续 = false**

`end`
`end`
`end`
`end`
`end`
`end`
**结果 = list.append(结果, 片段(点, 段起, 长度(点)))**

`return 成功(结果)`
