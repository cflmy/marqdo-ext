---
import:
  json: "./json.mq.md"
  bytes: "./bytes.mq.md"
  contract: "./contract.mq.md"
  context: "./context.mq.md"
  protocol: "./protocol.mq.md"
  stream: "./stream.mq.md"
  transport: "./transport.mq.md"
---

# @exec infer

## 失败

`params(码, 消息)`

`return {ok: false, code: 码, message: 消息, details: {"retryable": false}}`

## 标识符合法

`params(文本)`

`if 类型(文本) != "Text"`

`return false`

`end`
**点 = text.codepoints(文本)**

`if 长度(点) == 0`

`return false`

`end`
**首码 = 点[0]**

`if not ((首码 >= 65 and 首码 <= 90) or (首码 >= 97 and 首码 <= 122) or 首码 == 95)`

`return false`

`end`
**下标 = 0**

`while 下标 < 长度(点)`

**码点 = 点[下标]**

`if not ((码点 >= 65 and 码点 <= 90) or (码点 >= 97 and 码点 <= 122) or (码点 >= 48 and 码点 <= 57) or 码点 == 95)`

`return false`

`end`
**下标 = 下标 + 1**

`end`
`return true`

## 键子集

`params(映射, 允许)`

**键 = map.keys(映射)**

**下标 = 0**

`while 下标 < 长度(键)`

**位置 = 0**

**命中 = false**

`while 位置 < 长度(允许)`

`if 允许[位置] == 键[下标]`

**命中 = true**

`end`
**位置 = 位置 + 1**

`end`
`if not 命中`

`return {ok: false, message: "未知字段 " + 键[下标]}`

`end`
**下标 = 下标 + 1**

`end`
`return {ok: true}`

## 正整数

`params(值, 名称, 下限, 上限)`

`if 类型(值) != "Int"`

`return {ok: false, message: 名称 + " 必须是 Int"}`

`end`
`if 值 < 下限 or 值 > 上限`

`return {ok: false, message: 名称 + " 超出允许范围"}`

`end`
`return {ok: true}`

## 校验配置

`params(配置)`

`if 类型(配置) != "Map"`

`return {ok: false, message: "config 必须是 Map"}`

`end`
**键检查 = 键子集(配置, ["endpoint", "transport", "model", "path", "credential_env"])**

`if not 键检查.ok`

`return 键检查`

`end`
`if not map.has(配置, "endpoint") or not map.has(配置, "transport") or not map.has(配置, "model")`

`return {ok: false, message: "config 需要 endpoint、transport 与 model"}`

`end`
`if 类型(map.get(配置, "endpoint")) != "Text"`

`return {ok: false, message: "endpoint 必须是 Text"}`

`end`
`if not protocol.端点合法(map.get(配置, "endpoint"))`

`return {ok: false, message: "endpoint 必须是 host:port"}`

`end`
**传输 = map.get(配置, "transport")**

`if 传输 != "tls" and 传输 != "tcp"`

`return {ok: false, message: "transport 只支持 tls 或 tcp"}`

`end`
**模型 = map.get(配置, "model")**

`if 类型(模型) != "Text" or 长度(text.codepoints(模型)) == 0`

`return {ok: false, message: "model 必须是非空 Text"}`

`end`
`if 长度(text.codepoints(模型)) > 256`

`return {ok: false, message: "model 过长"}`

`end`
`if map.has(配置, "path")`

`if not protocol.路径合法(map.get(配置, "path"))`

`return {ok: false, message: "path 必须以 / 开头且不含空白"}`

`end`
`end`
`if map.has(配置, "credential_env")`

`if not 标识符合法(map.get(配置, "credential_env"))`

`return {ok: false, message: "credential_env 必须是环境变量名"}`

`end`
`end`
`return {ok: true}`

## 默认限制

`params()`

`return {"max_response_bytes": 16384, "max_output_bytes": 16384}`

## 校验限制

`params(限制)`

`if 类型(限制) != "Map"`

`return {ok: false, message: "limits 必须是 Map"}`

`end`
**键检查 = 键子集(限制, ["max_response_bytes", "max_output_bytes", "max_tokens", "temperature"])**

`if not 键检查.ok`

`return 键检查`

`end`
**结果 = 默认限制()**

`if map.has(限制, "max_response_bytes")`

**检查 = 正整数(map.get(限制, "max_response_bytes"), "max_response_bytes", 1024, 16384)**

`if not 检查.ok`

`return 检查`

`end`
**结果 = map.set(结果, "max_response_bytes", map.get(限制, "max_response_bytes"))**

`end`
`if map.has(限制, "max_output_bytes")`

**检查 = 正整数(map.get(限制, "max_output_bytes"), "max_output_bytes", 1024, 16384)**

`if not 检查.ok`

`return 检查`

`end`
**结果 = map.set(结果, "max_output_bytes", map.get(限制, "max_output_bytes"))**

`end`
`if map.has(限制, "max_tokens")`

**检查 = 正整数(map.get(限制, "max_tokens"), "max_tokens", 1, 8192)**

`if not 检查.ok`

`return 检查`

`end`
**结果 = map.set(结果, "max_tokens", map.get(限制, "max_tokens"))**

`end`
`if map.has(限制, "temperature")`

`if 类型(map.get(限制, "temperature")) != "Float"`

`return {ok: false, message: "temperature 必须是 Float"}`

`end`
`if json.是非有限(map.get(限制, "temperature"))`

`return {ok: false, message: "temperature 必须有限"}`

`end`
**结果 = map.set(结果, "temperature", map.get(限制, "temperature"))**

`end`
`return {ok: true, 限制: 结果}`

## 校验选项

`params(选项)`

`if 类型(选项) != "Map"`

`return {ok: false, message: "options 必须是 Map"}`

`end`
**键检查 = 键子集(选项, ["config", "limits"])**

`if not 键检查.ok`

`return 键检查`

`end`
`if not map.has(选项, "config")`

`return {ok: false, message: "options 缺少 config"}`

`end`
**配置检查 = 校验配置(map.get(选项, "config"))**

`if not 配置检查.ok`

`return 配置检查`

`end`
**限制 = 默认限制()**

`if map.has(选项, "limits")`

**限制检查 = 校验限制(map.get(选项, "limits"))**

`if not 限制检查.ok`

`return 限制检查`

`end`
**限制 = 限制检查.限制**

`end`
`return {ok: true, 配置: map.get(选项, "config"), 限制: 限制}`

## 读取凭证

`params(配置)`

`if not map.has(配置, "credential_env")`

`return {ok: true, value: ""}`

`end`
**名称 = map.get(配置, "credential_env")**

**读取 = resource.request("env.get", [名称])**

`if not 读取.ok`

`return 失败("ai.model_unconfigured", "凭证环境变量缺失或未授权")`

`end`
`if 类型(读取.value) != "Text"`

`return 失败("ai.model_unconfigured", "凭证环境变量不是文本")`

`end`
`if 长度(text.codepoints(读取.value)) == 0`

`return 失败("ai.model_unconfigured", "凭证环境变量为空")`

`end`
`return {ok: true, value: 读取.value}`

## 统一失败

`params(结果)`

确保失败结果带一致的 details，且不携带 value。

`if 结果.ok`

`return 结果`

`end`
**输出 = {"ok": false, "code": 结果.code, "message": 结果.message}**

`if map.has(结果, "details")`

**输出 = map.set(输出, "details", 结果.details)**

`else`
`if true`

**输出 = map.set(输出, "details", {"retryable": false})**

`end`
`end`
`return 输出`

## 推理

`params(上下文, 输入, 契约, 选项)`

一次调用对应一次逻辑模型请求；不重试、不降级、不执行模型返回的工具调用。

**选项检查 = 校验选项(选项)**

`if not 选项检查.ok`

`return 失败("ai.input_invalid", 选项检查.message)`

`end`
**配置 = 选项检查.配置**

**限制 = 选项检查.限制**

**上下文检查 = context.校验上下文(上下文)**

`if not 上下文检查.ok`

`return 统一失败(上下文检查)`

`end`
**输入检查 = json.值合法(输入, 0)**

`if not 输入检查.ok`

`return 失败("ai.input_invalid", 输入检查.message)`

`end`
**契约检查 = contract.检查契约(契约, 0)**

`if not 契约检查.ok`

`return 失败("ai.contract_unsupported", 契约检查.message)`

`end`
**契约字节 = bytes.字节数(json.编码(契约))**

`if 契约字节 > 16384`

`return 失败("ai.budget_exceeded", "输出契约超过 16 KiB")`

`end`
**凭证 = 读取凭证(配置)**

`if not 凭证.ok`

`return 统一失败(凭证)`

`end`
**请求体 = protocol.请求体(配置, 上下文, 输入, 契约, 限制)**

`if not 请求体.ok`

`return 统一失败(请求体)`

`end`
**体字节 = bytes.编码(请求体.文本)**

**组装 = protocol.组装请求(配置, 体字节, 凭证.value)**

`if not 组装.ok`

`return 统一失败(组装)`

`end`
**交换 = transport.发送(map.get(配置, "endpoint"), map.get(配置, "transport"), 组装.请求字节, map.get(限制, "max_response_bytes"))**

`if not 交换.ok`

`return 统一失败(交换)`

`end`
**结果 = protocol.解析响应(配置, 交换.状态, 交换.头, 交换.体, 契约, 限制)**

`return 统一失败(结果)`

## 流式推理

`params(上下文, 输入, 契约, 选项)`

一次流式逻辑模型请求（stream=true）：与非流式推理共享输入、契约与预算检查，解析 SSE 增量并校验最终契约，不重试、不降级、不执行工具调用。

**选项检查 = 校验选项(选项)**

`if not 选项检查.ok`

`return 失败("ai.input_invalid", 选项检查.message)`

`end`
**配置 = 选项检查.配置**

**限制 = 选项检查.限制**

**上下文检查 = context.校验上下文(上下文)**

`if not 上下文检查.ok`

`return 统一失败(上下文检查)`

`end`
**输入检查 = json.值合法(输入, 0)**

`if not 输入检查.ok`

`return 失败("ai.input_invalid", 输入检查.message)`

`end`
**契约检查 = contract.检查契约(契约, 0)**

`if not 契约检查.ok`

`return 失败("ai.contract_unsupported", 契约检查.message)`

`end`
**契约字节 = bytes.字节数(json.编码(契约))**

`if 契约字节 > 16384`

`return 失败("ai.budget_exceeded", "输出契约超过 16 KiB")`

`end`
**凭证 = 读取凭证(配置)**

`if not 凭证.ok`

`return 统一失败(凭证)`

`end`
**请求体 = protocol.流式请求体(配置, 上下文, 输入, 契约, 限制)**

`if not 请求体.ok`

`return 统一失败(请求体)`

`end`
**体字节 = bytes.编码(请求体.文本)**

**组装 = protocol.组装流式请求(配置, 体字节, 凭证.value)**

`if not 组装.ok`

`return 统一失败(组装)`

`end`
**交换 = transport.发送(map.get(配置, "endpoint"), map.get(配置, "transport"), 组装.请求字节, map.get(限制, "max_response_bytes"))**

`if not 交换.ok`

`return 统一失败(交换)`

`end`
**结果 = stream.解析流式响应(配置, 交换.状态, 交换.头, 交换.体, 契约, 限制)**

`return 统一失败(结果)`
