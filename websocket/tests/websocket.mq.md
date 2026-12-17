---
import:
  ws: "@websocket"
---

# @exec websocket_test

## main

**接受 = ws.计算接受头("dGhlIHNhbXBsZSBub25jZQ==")**

**请求 = ws.构建握手请求("example.com", "/chat", "dGhlIHNhbXBsZSBub25jZQ==")**

**握手通过 = ws.校验握手响应(101, {"Upgrade": "websocket", "Connection": "Upgrade", "Sec-WebSocket-Accept": "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="}, "dGhlIHNhbXBsZSBub25jZQ==")**

**握手错钥 = ws.校验握手响应(101, {"Upgrade": "websocket", "Connection": "Upgrade", "Sec-WebSocket-Accept": "wrong"}, "dGhlIHNhbXBsZSBub25jZQ==")**

**握手非101 = ws.校验握手响应(200, {"Upgrade": "websocket", "Connection": "Upgrade", "Sec-WebSocket-Accept": "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="}, "dGhlIHNhbXBsZSBub25jZQ==")**

**文本帧 = ws.编码帧(1, ws.文本转字节("hello"), [55, 250, 33, 61])**

**解文本 = ws.解码帧(文本帧.value)**

**关帧 = ws.构造关闭帧(1000, "bye", [1, 2, 3, 4])**

**解关 = ws.解码帧(关帧.value)**

**截断帧 = ws.解码帧([129, 5, 104, 101])**

`return {接受: 接受.value, 握手含版本: 请求.ok, 握手通过: 握手通过.value.accepted, 错钥码: 握手错钥.code, 非101码: 握手非101.code, 文本解回: ws.字节转文本(解文本.value.payload).value, 文本掩码: 解文本.value.masked, 关码: 解关.value.close_code, 关因: 解关.value.close_reason, 截断码: 截断帧.code}`
