---
import:
  http: "@http"
---

# @exec http_download

## 读文件字节

`params(路径)`

**流 = resource.open("file", 路径, ["read"])**

**内存 = memory.new(1, 1)**

**读 = resource.read(流, 内存, 0, 65536)**

**关 = resource.close(流)**

**结果 = []**

**下标 = 0**

`while 下标 < 读.value.count`

**结果 = list.append(结果, 内存[下标])**

**下标 = 下标 + 1**

`end`
`return 结果`

## main

`params()`

**端口 = resource.request("env.get", ["HTTP_TEST_PORT"]).value**

**基址 = "http://127.0.0.1:" + 端口**

**坏地址 = http.下载到文件("not-a-url", "target.bin")**

**坏选项 = http.下载到文件(基址 + "/bin", "target.bin", {max_bytes: 0})**

**成功下载 = http.下载到文件(基址 + "/bin", "target.bin")**

**初始字节 = 读文件字节("target.bin")**

**截断失败 = http.下载到文件(基址 + "/truncated", "target.bin")**

**截断后字节 = 读文件字节("target.bin")**

**服务失败 = http.下载到文件(基址 + "/fail", "target.bin")**

**失败后字节 = 读文件字节("target.bin")**

`return {坏地址码: 坏地址.code, 坏选项码: 坏选项.code, 下载状态: 成功下载.value.status, 下载字节数: 成功下载.value.bytes, 初始字节: 初始字节, 截断码: 截断失败.code, 截断未损: 截断后字节 == [0, 255, 128], 服务码: 服务失败.code, 服务状态: 服务失败.status, 失败未损: 失败后字节 == [0, 255, 128]}`
