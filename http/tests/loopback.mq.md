---
import:
  http: "@http"
---

# @exec 回环

## 写字节

`params(资源, 字节)`

**内存 = memory.new(1, 1)**

**下标 = 0**

`while 下标 < 长度(字节)`

**内存[下标] = 字节[下标]**

**下标 = 下标 + 1**

`end`

`return resource.write(资源, 内存, 0, 长度(字节))`

## 读全部

`params(资源)`

**结果 = []**

**继续 = true**

`while 继续`

**内存 = memory.new(1, 1)**

**读 = resource.read(资源, 内存, 0, 65536)**

`if not 读.ok`

`return 读`

`end`

**数 = 读.value.count**

**下标 = 0**

`while 下标 < 数`

**结果 = list.append(结果, 内存[下标])**

**下标 = 下标 + 1**

`end`

`if 读.value.eof or 数 == 0`

**继续 = false**

`else`
`if true`

**忽略 = 0**

`end`
`end`

`end`

`return {ok: true, value: 结果}`

## 交换

`params(端口, 方法, 路径, 头, 体)`

**请求字节 = http.构建请求字节(方法, 路径, 头, http.文本字节(体))**

**打开 = resource.open("tcp", "127.0.0.1:" + 文本(端口), ["read", "write"])**

**写 = 写字节(打开, 请求字节)**

`if not 写.ok`

`return 写`

`end`

**读 = 读全部(打开)**

**关闭 = resource.close(打开)**

`if not 读.ok`

`return 读`

`end`

**响应 = http.解析响应字节(读.value)**

`if not 响应.ok`

`return 响应`

`end`

**正文 = http.字节文本(响应.value.body)**

`if not 正文.ok`

`return 正文`

`end`

`return {ok: true, 状态: 响应.value.status, 正文: 正文.value}`

## main

`params()`

**端口读 = resource.request("env.get", ["HTTP_TEST_PORT"])**

`if not 端口读.ok`

`return [false, 0, "", false, 0, ""]`

`end`

**端口 = 整数(端口读.value)**

**一 = 交换(端口, "GET", "/one", [["Host", "example.test"]], "")**

**二 = 交换(端口, "POST", "/two", [["Host", "example.test"], ["Content-Length", "2"]], "ok")**

`return [一.ok, 一.状态, 一.正文, 二.ok, 二.状态, 二.正文]`
