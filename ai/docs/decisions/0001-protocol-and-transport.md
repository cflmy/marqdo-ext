# ADR 0001：单模型协议、受控传输与首版边界

状态：Accepted
日期：2026-11-29
关联：工单 `marqdo-ext-ai#2`（AI-01/AI-02/AI-07）、`marqdo-ext-http#3`、`marqdo-cli` 通用资源能力

## 背景

本包首版需要一条真实模型接入链路，同时保持最小机制：普通 Marqdo 文稿表达控制流，AI 扩展只提供受控推理原语。候选依赖为已实现的 `marqdo-ext-http`（报文编解码）与 CLI 通用 `resource.open("tcp"|"tls")`；尚无标准库网络客户端。

## 决定

1. **协议**：首版只实现 OpenAI-compatible Chat Completions 最小文本请求（单次 POST，`stream:false`）。请求固定为一个 `system` 指令消息（数据边界 + 契约）与一个 `user` JSON 数据消息；不使用 `response_format`、工具目录或 function calling。
2. **响应校验**：只接受单个 `choices` 元素、`message.content` 文本、已知 `finish_reason`；`tool_calls`/`function_call` 一律 `ai.output_invalid`，不执行。文本契约直接返回经 `maxLength` 校验的文本；结构化契约要求单个完整 JSON 值并本地严格解析（重复键、深度 16、安全整数、有限浮点）。
3. **传输**：本包用 CLI 通用资源能力打开 TCP/TLS 流并写入一次完整请求，按上限读取并关闭；HTTP 报文构建、状态行/头/体解析与 chunked 解码全部委托 `marqdo-ext-http`，不在本包复制。TLS 证书校验由 CLI（rustls + 平台根）负责；本项目不提供私有 CA 的 CLI 开关，因此离线集成 fixture 使用 127.0.0.1 明文 TCP，真实模型 smoke 使用 TLS。
4. **凭证**：不新增配置文件或凭证库。`options.config.credential_env` 只给出环境变量名，运行时用宿主已授权的 `resource.request("env.get")` 读取，构造一次性 `Authorization` 头；值不进入模型消息、meta、错误消息、fixture 或日志。缺少授权时 CLI fail-closed。
5. **预算下调**：响应/输出上限从工单建议的 256 KiB 下调为 16 KiB（可在 1–16 KiB 内由调用者收紧）。理由：现行 HTTP Package 以 `List<Int>` 暴露报文，逐字节追加在本运行时是平方级成本；在默认 5M fuel 与 64 MiB 内存预算下无法安全处理 256 KiB 响应。该限制记录在 STATUS，并作为受控交换能力的缺口登记给 HTTP 组件。
6. **严格 JSON 预检**：`std:data/json` 不检测重复键（探针：`{"a":1,"a":2}` 静默 last-wins；`1e400` 解析为 Infinity）。本包在 `lib/json.mq.md` 做有界词法预检（重复键 + 深度）并对值域做有限性/安全整数检查；值解析仍调用 `std:data/json`。该预检是临时安全守卫，待 `marqdo-std-data` 提供严格模式后移除（AI-U2b）。
7. **不做**：多供应商 SDK、流式 token 事件、SSE server、自动重试/降级、隐式 Agent Loop、工具自动执行、文档读取、会话状态、第二套包格式或运行协议。

## 后果

- 首版能完成：一次真实模型请求、严格本地校验、可恢复错误族、确定性 fixture 集成、本仓独立 CI。
- 首版不能完成：同一程序运行内多次真实模型请求（HTTP 依赖的固定 8 MiB 字节编码与字节列表成本导致默认预算下不可行，登记 AI-U2）；运行期自主文档目录/章节读取（CLI 能力缺口，登记 AI-U1）；实时 token/取消传播（公共 ABI 尚未承诺，deferred）。
- 真实模型 smoke 需要维护者提供凭证与联网授权；无凭证时记录 `UNVERIFIED`，不伪造成功。

## 复核

若 `marqdo-ext-http` 提供内存友好/有界交换，或 CLI 提供通用文档读取，本 ADR 的对应临时机制与预算必须重新评审并一次性切换，不保留双实现。
