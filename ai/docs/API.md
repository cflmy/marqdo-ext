# marqdo-ext-ai 公共 API

状态：与 `marqdo-ext-ai` 0.1.0 同步的**唯一现行契约**。本文档描述本包实际实现的函数与数据形状；未在本文出现的函数、字段或错误码不属于公开 API。

消费者通过显式 Package 依赖导入（`marqdo.yaml`）：

```yaml
dependencies:
  ai:
    git: https://github.com/cflmy/marqdo-ext/tree/main/ai
    rev: <精确提交>
```

```markdown
---
import:
  ai: "@ai"
---
```

## 1. 推理入口

```text
ai.infer(context: List, input: Map, contract: Map, options: Map) -> Map
```

一次调用对应**一次**逻辑模型请求。本包不重试、不降级、不续写、不检索、不执行模型返回的工具调用、不开启后续轮次。

### 1.1 `context` — 调用者组装的上下文

有序 `List`，每项为 `Map`，只允许以下字段：

| 字段 | 类型 | 必填 | 语义 |
|---|---|---|---|
| `kind` | `Text` | 是 | 用途标签，只允许 `rule`、`knowledge`、`observation`、`input`、`history` |
| `text` | `Text` | 是 | UTF-8 内容，非空 |
| `source` | `Map` | 否 | 来源标识；`label: Text` 必须为短文本；可含 `module_id`、`unit_id`、`source_digest`、`span: {start: Int, end: Int}` |

约束：

- 未知字段、未知 `kind`、非 `Text` 的 `text`、空 `text` 都是 `ai.input_invalid`。
- `source` 只用于本地追溯，模型仅收到不泄漏路径的短标签；不传绝对主机路径。
- 来源身份由调用者保留。`kind` 是调用者的用途标签，**不是**信任凭证；硬性业务规则必须由程序另行独立检查。
- 模型不会收到任何未在 `context`/`input` 中显式提供的数据。

### 1.2 `input` — 当前任务的结构化输入

`Map`。支持 JSON 值域：`Text`、`Bool`、`Int`（安全范围内）、有限 `Float`、`List`、`Map`、`None`。传普通文本使用 `{text: "..."}`。

约束（与 `context` 合并计数，见 §1.5）：不支持的值类型（`Memory`、`Resource`、`PluginHandle`、`FunctionRef`、`Formula`、`Code`）、非有限 `Float`、超出 ±2^53 的 `Int`、超限深度/项数/长度都是 `ai.input_invalid`。

### 1.3 `contract` — 本次允许的返回结构

普通 `Map`（JSON Schema 子集），**不是**新的 Marqdo ABI。发送请求前校验；不支持的关键字整份拒绝（`ai.contract_unsupported`），不静默忽略。

支持的关键字：

| 关键字 | 适用 `type` | 语义 |
|---|---|---|
| `type` | 任意 | `object` / `array` / `string` / `boolean` / `integer` / `number` / `null` |
| `properties` | object | 属性子契约 |
| `required` | object | 必填属性名列表 |
| `additionalProperties` | object | 只支持 `false`（拒绝契约外字段）；缺省按 JSON Schema 语义允许 |
| `items` | array | 元素子契约 |
| `enum` | 任意 | 字面量集合，严格类型匹配 |
| `minItems` / `maxItems` | array | 元素数量上限 |
| `minLength` / `maxLength` | string | Unicode 码点数上限 |
| `minimum` / `maximum` | integer / number | 数值范围（按既有精确比较语义） |

不支持的形态（例如 `$ref`、`oneOf`/`anyOf`/`allOf`、`not`、`patternProperties`、`pattern`、`format`、递归/条件 schema）→ `ai.contract_unsupported`。

`type` 为 `string` 时是**文本生成契约**：成功值直接是经 `maxLength` 校验的 `Text`，不把自然语言当程序执行。其他 `type` 要求模型返回**单个完整 JSON 值**，本地严格解析后校验：拒绝 JSON 之外的多余内容、重复键、超过 16 层嵌套、超限输出。

结构合法不证明语义正确；跨字段与领域规则由调用者程序再验证。`reason` 一类模型解释始终是模型输出，不是推理证明或计算证据。

### 1.4 `options` — 由调用者固定的运行配置

只允许以下字段；未知字段是 `ai.input_invalid`：

| 字段 | 类型 | 必填 | 语义 |
|---|---|---|---|
| `config` | `Map` | 是 | 模型服务配置（见下） |
| `limits` | `Map` | 否 | 本次上限（见下） |

`config`：

| 字段 | 类型 | 必填 | 语义 |
|---|---|---|---|
| `endpoint` | `Text` | 是 | `host:port`；禁止 scheme、路径、用户信息、空白 |
| `transport` | `Text` | 是 | `tls`（默认生产）或 `tcp`（仅显式本地/测试） |
| `model` | `Text` | 是 | 实际模型标识，非空 |
| `path` | `Text` | 否 | 缺省 `/v1/chat/completions`；必须以 `/` 开头、不含空白/CRLF |
| `credential_env` | `Text` | 否 | 读取凭证用的环境变量名（`[A-Za-z_][A-Za-z0-9_]*`）。读取需要宿主 `--allow-env` 授权；失败是 `ai.model_unconfigured` |

`limits`（缺省见 §1.5）：

| 字段 | 类型 | 缺省 | 语义 |
|---|---|---|---|
| `max_response_bytes` | `Int` | 16384 | 响应字节上限（16 KiB），不得超过该值 |
| `max_output_bytes` | `Int` | 16384 | 模型输出文本/JSON 上限（字节） |
| `max_tokens` | `Int` | 不发送 | 请求的 `max_tokens`，正整数 |
| `temperature` | `Float` | 不发送 | 有限浮点，仅作为请求参数；不承诺可复现性 |

`options` 是**可信调用者**事先固定的数据。模型输出永不回写 `options`：端点、认证头、代理、TLS 校验、模型名、预算都不能由模型或上下文改变。

### 1.5 预算（本包固定，不可由模型提高）

| 项 | 上限 |
|---|---|
| `context` 文本 + `input` JSON 编码总字节 | 65536（64 KiB） |
| `contract` JSON 编码字节 | 16384（16 KiB） |
| 模型响应体 | 16384（16 KiB） |
| 模型输出（文本/JSON） | 16384 字节 |
| JSON 结构深度 | 16 层 |
| JSON 数组/对象单项数量 | 256 |
| 单次 `infer` 模型请求次数 | 1 |

有效上限始终取调用者、本包、HTTP/ABI/宿主限制的较小者。超限显式失败，不悄悄截断为有效输出。

### 1.6 返回结果

成功：

```json
{"ok": true,
 "value": {"status": "selected"},
 "meta": {"model": "deepseek-flash", "finish": "stop",
           "request_id": "<provider id if supplied>",
           "usage": {"input_tokens": 120, "output_tokens": 20}}}
```

`meta` 只放实际获得的字段；缺失字段不出现。`request_id` 只是服务端标识，不是证明。`usage` 不估算、不伪造。

失败：

```json
{"ok": false, "code": "ai.output_invalid",
 "message": "模型返回未满足本次输出契约。",
 "details": {"retryable": false}}
```

失败结果**不携带**任何可被误用为已校验 `value` 的字段。

错误码（本包冻结）：

| 码 | 含义 | 可恢复 |
|---|---|---|
| `ai.input_invalid` | `context`/`input`/`options` 形状或值不合法 | 否（调用者修正） |
| `ai.contract_unsupported` | `contract` 使用不支持的 schema 形态/关键字 | 否 |
| `ai.model_unconfigured` | 缺少配置或凭证（环境变量缺失/未授权） | 否（配置后重试） |
| `ai.transport` | 传输层返回的可恢复失败 | 视具体 |
| `ai.rate_limited` | 服务端限流（HTTP 429） | 是 |
| `ai.provider_rejected` | 服务端拒绝/其他非成功状态、内容过滤 | 视具体 |
| `ai.output_invalid` | 输出不是单个合法 JSON 值、含重复键/非有限值、或未满足契约 | 否 |
| `ai.output_truncated` | 输出或响应超过上限、或 `finish_reason=length` | 是（缩小输出） |
| `ai.budget_exceeded` | 输入/契约/响应触发本包预算 | 否（缩小输入） |

权限拒绝、加载/ABI/预算宿主错误、阻塞式连接/读超时等由 CLI 作为权威 `RuntimeError` 报告，本包不假装捕获。`pure` 模式拒绝网络；`project` 模式需要精确的 `--allow-net <HOST>` 与（用凭证时的）`--allow-env <NAME>` 授权。

## 2. 便捷函数

都复用同一 `infer`、同一契约校验、同一预算与错误族；不新增执行模型。

```text
ai.classify(context: List, input: Map, labels: List, options: Map) -> Map
```

`labels` 为 1..64 个非空 `Text`。输出契约：`{"type":"object", "properties":{"label":{"type":"string","enum":<labels>}}, "required":["label"], "additionalProperties":false}`。成功 `value` 为 `{label: Text}`。

```text
ai.select(context: List, input: Map, candidates: List, options: Map) -> Map
```

`candidates` 为 1..64 个非空且互不相同的临时编号 `Text`（模型可见的局部编号，不是知识身份）。输出契约：

```json
{"type":"object",
 "properties":{
   "status":{"type":"string","enum":["selected","insufficient","clarify"]},
   "keys":{"type":"array","items":{"type":"string","enum":<candidates>},"maxItems":8},
   "reason":{"type":"string","maxLength":300}},
 "required":["status","keys","reason"],
 "additionalProperties":false}
```

成功 `value` 为 `{status, keys, reason}`。程序必须自行校验：编号归属与重复、数量、`status` 与 `keys` 的一致性、以及后续读取权限/快照/预算。本包不读取文档、不解析 Markdown、不执行被选中的任何内容。

```text
ai.infer_stream(context: List, input: Map, contract: Map, options: Map) -> Map
ai.parse_stream(sse_text: Text, max_output_bytes: Int = 16384) -> Map
```

`infer_stream` 复用同一输入/契约/预算与错误族，发送 `stream: true` 与 `Accept: text/event-stream`，按有界响应读取后解析 OpenAI Chat Completions SSE 增量并对拼接结果执行完整契约校验；成功返回 `{ok: true, value, chunks, meta}`。`parse_stream` 为纯离线 OpenAI SSE 事件解析器（与通用 HTTP SSE 分帧解耦），拒绝缺失 `[DONE]`、工具调用增量、`finish_reason=length`/`content_filter` 与超限输出。

## 3. 模型协议范围

首版只实现一条协议：**OpenAI-compatible Chat Completions 最小文本请求**（一次 POST，非流式，`stream: false`）。

- 请求：`messages` 为固定指令 + JSON 数据边界；不携带工具目录；不启用 function calling。
- 响应：只接受 `choices[0].message.content` 文本；`tool_calls`/`function_call` 非空、多 choice、缺失 `content` 都是 `ai.output_invalid`，**不会**被执行。部分推理模型额外返回 `reasoning_content` 等字段；本包不消费、不记录、不将其视为输出。
- `finish_reason`：`stop` 正常；`length` → `ai.output_truncated`；`content_filter` → `ai.provider_rejected`；其他未知值 → `ai.output_invalid`。
- 非流式完整响应校验后才返回。实时 token 事件、SSE server、增量观察、取消传播不在首版范围（见 `docs/STATUS.md`）。
- 服务端结构化输出（`response_format`）不使用：最小协议只保证返回文本，本地严格解析与校验是唯一保证。

凭证不是上下文：本包只按 `config.credential_env` 名称读取宿主已授权的环境变量，构造一次性 `Authorization` 头；凭证值不进入模型消息、`meta`、错误消息、Observation 或日志。

## 4. 明确不做

不提供 `Agent`/`Workflow`/`Graph`/`Node`/`ContextManager`/`MemoryManager`/RAG/向量检索/独立 Markdown parser/索引器/知识图谱；不新增语言标记；不隐式联网检索；不自动执行工具；不提供任意 shell/eval；不维护会话状态；不负责模型训练、供应商 SDK 全集、图像/语音、任务调度或知识市场。
