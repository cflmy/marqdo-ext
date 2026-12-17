---
import:
  json: "./json.mq.md"
  bytes: "./bytes.mq.md"
  contract: "./contract.mq.md"
  protocol: "./protocol.mq.md"
---

# @exec stream

OpenAI-compatible Chat Completions SSE 模型事件解析（与通用 HTTP SSE 分帧解耦）。
只做确定性协议解析与本地严格校验，绝不执行模型返回的任何内容或工具调用增量。

## 错误

`params(码, 消息, 可恢复)`

`return {ok: false, code: 码, message: 消息, details: {"retryable": 可恢复}}`

## 拆行

`params(内容)`

**点 = text.codepoints(内容)**

**总长 = 长度(点)**

**行表 = []**

**当前 = ""**

**i = 0**

`while i < 总长`

**c = 点[i]**

`if c == 13`

`if i + 1 < 总长 and 点[i + 1] == 10`

**i = i + 1**

`end`
**行表 = list.append(行表, 当前)**

**当前 = ""**

`else`
`if c == 10`

**行表 = list.append(行表, 当前)**

**当前 = ""**

`else`
`if true`

**当前 = 当前 + text.from_codepoint(c)**

`end`
`end`
`end`
**i = i + 1**

`end`
`if 当前 != ""`

**行表 = list.append(行表, 当前)**

`end`
`return 行表`

## 提取数据载荷

`params(行)`

若为 SSE data 行返回 {matched: true, data: 载荷文本}，否则返回 {matched: false}。

**点 = text.codepoints(行)**

`if 长度(点) < 5`

`return {matched: false}`

`end`
`if 点[0] != 100 or 点[1] != 97 or 点[2] != 116 or 点[3] != 97 or 点[4] != 58`

`return {matched: false}`

`end`
**起 = 5**

`if 起 < 长度(点) and 点[起] == 32`

**起 = 起 + 1**

`end`
**载荷 = ""**

**i = 起**

`while i < 长度(点)`

**载荷 = 载荷 + text.from_codepoint(点[i])**

**i = i + 1**

`end`
`return {matched: true, data: 载荷}`

## 解析流式事件

`params(流文本, 输出上限 = 16384)`

严格解析 OpenAI Chat Completions SSE 文本（对应 net-openai-sse）：
1. 忽略空行与 SSE 注释行；
2. 遇到 data: [DONE] 结束流，未见 [DONE] 拒绝（ai.output_truncated）；
3. 拒绝工具调用增量（delta.tool_calls / delta.function_call）、超限输出与截断/过滤 finish_reason；
4. 按顺序收集文本增量 chunks 与完整 content，并保留 model / request_id / finish / usage 元数据。

`if 类型(流文本) != "Text"`

`return 错误("ai.output_invalid", "SSE 流内容必须是文本", false)`

`end`
`if 类型(输出上限) != "Int" or 输出上限 < 1`

`return 错误("ai.budget_exceeded", "输出上限必须是正整数", false)`

`end`
**行表 = 拆行(流文本)**

**增量列表 = []**

**累积内容 = ""**

**累积字节 = 0**

**模型名 = None**

**请求标识 = None**

**结束原因 = None**

**用量 = None**

**已结束 = false**

**i = 0**

`while i < 长度(行表) and not 已结束`

**行 = 行表[i]**

**取 = 提取数据载荷(行)**

`if 取.matched`

**载荷 = 取.data**

`if 载荷 == "[DONE]"`

**已结束 = true**

`else`
`if true`

**解 = json.严格解析(载荷, 16384)**

`if not 解.ok`

`return 错误(解.code, "SSE 事件 JSON 无效: " + 解.message, false)`

`end`
**块 = 解.value**

`if 类型(块) != "Map"`

`return 错误("ai.output_invalid", "SSE 事件载荷不是对象", false)`

`end`
`if map.has(块, "model") and 类型(map.get(块, "model")) == "Text" and map.get(块, "model") != ""`

**模型名 = map.get(块, "model")**

`end`
`if map.has(块, "id") and 类型(map.get(块, "id")) == "Text" and map.get(块, "id") != ""`

`if 长度(text.codepoints(map.get(块, "id"))) <= 256`

**请求标识 = map.get(块, "id")**

`end`
`end`
**用 = protocol.用法元数据(块)**

`if 用.ok and 类型(用.value) == "Map"`

**用量 = 用.value**

`end`
`if not map.has(块, "choices") or 类型(map.get(块, "choices")) != "List"`

`return 错误("ai.output_invalid", "SSE 事件缺少 choices 列表", false)`

`end`
**选择 = map.get(块, "choices")**

`if 长度(选择) > 1`

`return 错误("ai.output_invalid", "SSE 事件 choices 不允许多个元素", false)`

`end`
`if 长度(选择) == 1`

**首项 = 选择[0]**

`if 类型(首项) != "Map"`

`return 错误("ai.output_invalid", "SSE choice 不是对象", false)`

`end`
`if map.has(首项, "delta") and map.get(首项, "delta") != None`

**增量 = map.get(首项, "delta")**

`if 类型(增量) != "Map"`

`return 错误("ai.output_invalid", "SSE delta 不是对象", false)`

`end`
`if map.has(增量, "tool_calls") and 增量.tool_calls != None`

`if 类型(增量.tool_calls) == "List" and 长度(增量.tool_calls) > 0`

`return 错误("ai.output_invalid", "流式输出不接受模型工具调用", false)`

`end`
`end`
`if map.has(增量, "function_call") and 增量.function_call != None`

`return 错误("ai.output_invalid", "流式输出不接受模型函数调用", false)`

`end`
`if map.has(增量, "content") and 增量.content != None`

`if 类型(增量.content) != "Text"`

`return 错误("ai.output_invalid", "SSE delta.content 不是文本", false)`

`end`
**片段 = 增量.content**

`if 片段 != ""`

**段字节 = bytes.字节数(片段)**

`if 累积字节 + 段字节 > 输出上限`

`return 错误("ai.output_truncated", "流式模型输出超过字节上限", true)`

`end`
**累积字节 = 累积字节 + 段字节**

**累积内容 = 累积内容 + 片段**

**增量列表 = list.append(增量列表, 片段)**

`end`
`end`
`end`
`if map.has(首项, "finish_reason") and map.get(首项, "finish_reason") != None`

**原 = map.get(首项, "finish_reason")**

`if 类型(原) != "Text"`

`return 错误("ai.output_invalid", "SSE finish_reason 不是文本", false)`

`end`
**因校 = protocol.完成原因(原)**

`if not 因校.ok`

`return 因校`

`end`
**结束原因 = 原**

`end`
`end`
`end`
`end`
`end`
**i = i + 1**

`end`
`if not 已结束`

`return 错误("ai.output_truncated", "SSE 流缺少 [DONE] 结束标记", true)`

`end`
`if 结束原因 == None`

`return 错误("ai.output_invalid", "SSE 流缺少有效 finish_reason", false)`

`end`
**值 = {"content": 累积内容, "chunks": 增量列表, "chunk_count": 长度(增量列表), "finish": 结束原因, "done": true}**

`if 模型名 != None`

**值 = map.set(值, "model", 模型名)**

`end`
`if 请求标识 != None`

**值 = map.set(值, "request_id", 请求标识)**

`end`
`if 用量 != None`

**值 = map.set(值, "usage", 用量)**

`end`
`return {ok: true, value: 值}`

## 解析流式响应

`params(配置, 状态, 头, 体字节, 契约, 限制)`

**上限 = map.get(限制, "max_output_bytes")**

`if 状态 < 200 or 状态 > 299`

`return protocol.状态错误(状态)`

`end`
`if 长度(体字节) > map.get(限制, "max_response_bytes")`

`return 错误("ai.output_truncated", "流式模型响应超过字节上限", true)`

`end`
**正文 = bytes.解码(体字节)**

`if not 正文.ok`

`return 错误("ai.transport", "流式模型响应不是合法 UTF-8", false)`

`end`
**流 = 解析流式事件(正文.value, 上限)**

`if not 流.ok`

`return 流`

`end`
**内容 = 流.value.content**

`if 长度(text.codepoints(内容)) == 0`

`return 错误("ai.output_invalid", "流式模型输出内容为空", false)`

`end`
**元数据 = {"model": map.get(配置, "model"), "finish": 流.value.finish}**

`if map.has(流.value, "model")`

**元数据 = map.set(元数据, "model", 流.value.model)**

`end`
`if map.has(流.value, "request_id")`

**元数据 = map.set(元数据, "request_id", 流.value.request_id)**

`end`
`if map.has(流.value, "usage")`

**元数据 = map.set(元数据, "usage", 流.value.usage)**

`end`
`if protocol.校验文本契约(契约)`

**校验 = contract.校验值(内容, 契约)**

`if not 校验.ok`

`return 校验`

`end`
`return {ok: true, value: 内容, chunks: 流.value.chunks, meta: 元数据}`

`end`
**结构化 = json.严格解析(内容, 上限)**

`if not 结构化.ok`

`return 错误(结构化.code, "流式模型输出不是单个完整 JSON 值", false)`

`end`
**校验 = contract.校验值(结构化.value, 契约)**

`if not 校验.ok`

`return 校验`

`end`
`return {ok: true, value: 结构化.value, chunks: 流.value.chunks, meta: 元数据}`
