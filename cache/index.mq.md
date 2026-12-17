
# @exec cache

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 新建

`params(最大条目 = 1024)`

创建有界内存缓存值对象（纯值语义，时间戳由调用方显式传入以保证确定性测试）。

`if 类型(最大条目) != "Int" or 最大条目 < 1`

`return 失败("cache.invalid_capacity", "最大条目数必须是正整数")`

`end`
`return 成功({max_entries: 最大条目, entries: {}})`

## 清理过期

`params(缓存, 现在毫秒)`

移除所有已到期（expires_at <= 现在毫秒）的条目，返回新缓存。

`if 类型(缓存) != "Map" or not map.has(缓存, "entries") or not map.has(缓存, "max_entries")`

`return 失败("cache.invalid_store", "输入不是有效的缓存对象")`

`end`
`if 类型(现在毫秒) != "Int"`

`return 失败("cache.invalid_time", "现在毫秒 必须是整数")`

`end`
**原表 = 缓存.entries**

**键表 = map.keys(原表)**

**新表 = {}**

**i = 0**

`while i < 长度(键表)`

**k = 键表[i]**

**项 = map.get(原表, k)**

`if 项.expires_at == None or 项.expires_at > 现在毫秒`

**新表 = map.set(新表, k, 项)**

`end`
**i = i + 1**

`end`
`return 成功({max_entries: 缓存.max_entries, entries: 新表})`

## 写入

`params(缓存, 键, 值, 生存毫秒 = None, 现在毫秒 = 0)`

写入键值对；生存毫秒为 None 表示不过期，否则必须为正整数。
写入新键前先清理已过期条目；若仍达到 max_entries 上限则返回 cache.capacity_exceeded。

`if 类型(键) != "Text" or 键 == ""`

`return 失败("cache.invalid_key", "缓存键必须是非空文本")`

`end`
`if 类型(现在毫秒) != "Int"`

`return 失败("cache.invalid_time", "现在毫秒 必须是整数")`

`end`
**到期 = None**

`if 生存毫秒 != None`

`if 类型(生存毫秒) != "Int" or 生存毫秒 <= 0`

`return 失败("cache.invalid_ttl", "生存毫秒 必须是正整数或 None")`

`end`
**到期 = 现在毫秒 + 生存毫秒**

`end`
**清 = 清理过期(缓存, 现在毫秒)**

`if not 清.ok`

`return 清`

`end`
**表 = 清.value.entries**

`if not map.has(表, 键) and 长度(map.keys(表)) >= 清.value.max_entries`

`return 失败("cache.capacity_exceeded", "缓存已达到最大条目上限")`

`end`
**新表 = map.set(表, 键, {value: 值, expires_at: 到期})**

`return 成功({max_entries: 清.value.max_entries, entries: 新表})`

## 读取

`params(缓存, 键, 现在毫秒 = 0)`

按显式时间戳读取缓存；命中返回 {ok: true, hit: true, value}，缺失或已到期返回 {ok: true, hit: false, value: None}。

`if 类型(缓存) != "Map" or not map.has(缓存, "entries")`

`return 失败("cache.invalid_store", "输入不是有效的缓存对象")`

`end`
`if 类型(键) != "Text" or 键 == ""`

`return 失败("cache.invalid_key", "缓存键必须是非空文本")`

`end`
`if 类型(现在毫秒) != "Int"`

`return 失败("cache.invalid_time", "现在毫秒 必须是整数")`

`end`
**表 = 缓存.entries**

`if not map.has(表, 键)`

`return {ok: true, hit: false, value: None}`

`end`
**项 = map.get(表, 键)**

`if 项.expires_at != None and 项.expires_at <= 现在毫秒`

`return {ok: true, hit: false, value: None}`

`end`
`return {ok: true, hit: true, value: 项.value}`

## 删除

`params(缓存, 键)`

`if 类型(缓存) != "Map" or not map.has(缓存, "entries")`

`return 失败("cache.invalid_store", "输入不是有效的缓存对象")`

`end`
`return 成功({max_entries: 缓存.max_entries, entries: map.remove(缓存.entries, 键)})`

## 数量

`params(缓存, 现在毫秒 = 0)`

**清 = 清理过期(缓存, 现在毫秒)**

`if not 清.ok`

`return 清`

`end`
`return 成功(长度(map.keys(清.value.entries)))`
