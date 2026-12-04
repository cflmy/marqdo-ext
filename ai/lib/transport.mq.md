---
import:
  http: "@http"
  protocol: "./protocol.mq.md"
---

# @exec transport

## 错误

`params(码, 消息, 可恢复)`

`return {ok: false, code: 码, message: 消息, details: {"retryable": 可恢复}}`

## 写入全部

`params(句柄, 字节)`

**长度值 = 长度(字节)**

`if 长度值 == 0`

`return {ok: true, value: 0}`

`end`
**页 = (长度值 + 65535) // 65536**

**内存 = memory.new(页, 页)**

**下标 = 0**

`while 下标 < 长度值`

**内存[下标] = 字节[下标]**

**下标 = 下标 + 1**

`end`
**写入 = resource.write(句柄, 内存, 0, 长度值)**

`if not 写入.ok`

`return 写入`

`end`
`return {ok: true, value: 写入.value.count}`

## 追加块

`params(结果, 内存, 起, 止)`

把小段 Memory 字节追加为一个子列表再合并，避免逐字节 append 造成平方级拷贝。

**子 = []**

**下标 = 起**

`while 下标 < 止`

**子 = list.append(子, 内存[下标])**

**下标 = 下标 + 1**

`end`
`return list.concat(结果, 子)`

## 读取全部

`params(句柄, 上限)`

**结果 = []**

**已读 = 0**

**结尾 = false**

**截断 = false**

**内存 = memory.new(1, 1)**

`while not 结尾 and not 截断`

**剩余 = 上限 - 已读**

`if 剩余 <= 0`

**截断 = not 结尾**

`else`
`if true`

**本限 = 8192**

`if 剩余 < 本限`

**本限 = 剩余**

`end`
**读取 = resource.read(句柄, 内存, 0, 本限)**

`if not 读取.ok`

`return {ok: false, 读取: 读取}`

`end`
**数量 = 读取.value.count**

**结尾 = 读取.value.eof**

**偏移 = 0**

`while 偏移 < 数量`

**止 = 偏移 + 128**

`if 止 > 数量`

**止 = 数量**

`end`
**结果 = 追加块(结果, 内存, 偏移, 止)**

**偏移 = 止**

`end`
**已读 = 已读 + 数量**

`if 数量 == 0 and not 结尾`

**截断 = true**

`end`
`end`
`end`
`end`
`if 截断`

`return {ok: false, 截断: true}`

`end`
`return {ok: true, 字节: 结果}`

## 发送

`params(端点, 种类, 请求字节, 上限)`

用 CLI 通用资源能力打开 TCP/TLS 流，写入一次完整请求，按上限读取响应，
关闭流并用 HTTP 组件解析报文。连接失败、权限拒绝等宿主错误由 CLI 作为权威
RuntimeError 报告；本函数只返回读取/解析阶段的可恢复结果。

`if 上限 < 1`

`return 错误("ai.budget_exceeded", "响应上限必须为正", false)`

`end`
**句柄 = resource.open(种类, 端点, ["read", "write"])**

**写入 = 写入全部(句柄, 请求字节)**

`if not 写入.ok`

**关闭 = resource.close(句柄)**

`return 错误("ai.transport", "请求写入失败", false)`

`end`
**读取 = 读取全部(句柄, 上限)**

**关闭 = resource.close(句柄)**

`if not 读取.ok`

`if 读取.截断`

`return 错误("ai.output_truncated", "模型响应超过字节上限", true)`

`end`
`return 错误("ai.transport", "响应读取失败", false)`

`end`
**响应 = http.解析响应字节(读取.字节)**

`if not 响应.ok`

`return 错误("ai.transport", "HTTP 响应解析失败: " + 响应.code, false)`

`end`
**体 = 响应.value.body**

`return {ok: true, 状态: 响应.value.status, 头: 响应.value.headers, 体: 体}`
