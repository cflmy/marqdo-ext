---
import:
  http: "@http"
---

# @exec http

## main

**响应文本 = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n"**

**响应 = http.解析响应(响应文本)**

**请求 = http.构建请求("POST", "/echo", [["Host", "example.test"], ["Content-Length", "2"]], "ok")**

**响应字节 = http.解析响应字节(http.文本字节("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n6\r\n你好\r\n0\r\n\r\n"))**

**正文 = http.字节文本(响应字节.value.body)**

**请求字节 = http.构建请求字节("POST", "/", [], [65, 66])**

**请求文本 = http.字节文本(请求字节)**

**头列表 = [["Host", "example.test"], ["Authorization", "Bearer x"], ["Content-Type", "application/json"], ["Content-Length", "2"], ["Connection", "close"], ["Accept", "application/json"]]**

**次数 = 0**

**末长度 = 0**

**末文本 = ""**

`while 次数 < 8`

**请求字节 = http.构建请求字节("POST", "/v1/chat", 头列表, [123, 125])**

**末长度 = 长度(请求字节)**

**末文本 = http.字节文本(请求字节).value**

**次数 = 次数 + 1**

`end`

**错误响应 = http.解析响应字节(http.文本字节("HTTP/1.1 200 OK\r\nContent-Type: text/plain"))**

**坏分块 = http.解析响应字节(http.文本字节("HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nab"))**

**错误文本 = http.解析响应("HTTP/1.1 200 OK\r\n")**

`return [响应.状态, 响应.原因, 响应.头["Content-Type"], 响应.体, 请求, 响应字节.value.status, 正文.value, 请求文本.value, 次数, 末长度, 末文本, 错误响应.ok, 错误响应.code, 坏分块.ok, 坏分块.code, 错误文本.状态]`
