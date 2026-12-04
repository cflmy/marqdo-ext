# marqdo-ext-ai 架构

状态：与 0.1.0 实现同步。公共契约以 [API.md](API.md) 为唯一权威；本文件说明分层、依赖方向与边界。

## 1. 依赖方向

```text
                      人类 / MQDH / 其他应用（阅读、生成、call）
                                    │
                           普通 Marqdo 文稿
              人类确认规则 + 锚点选择 + 上下文数据
                  分支 / 循环 / 普通函数组合
                       │                         │
                       │                         └── 普通 Std / Ext 函数
                       ▼
                 marqdo-ext-ai（本包）
        index.mq.md：infer / classify / select
                       │
        lib/infer.mq.md：选项校验 → 上下文/输入/契约 → 一次请求 → 结果归一
                       │
        lib/protocol.mq.md：OpenAI-compatible 请求/响应映射与本地校验
                       │
        lib/transport.mq.md：resource.open("tcp"|"tls") + 有界读写
                       │
        marqdo-ext-http（报文构建/解析，固定提交）
                       │
        CLI 通用资源能力（TLS/TCP、权限、预算、Observation）
                       │
                    模型服务
```

箭头只表示消费者使用公共能力。Knowledge、View、Prove、Lint、MQDH 不是本包依赖，本包也不读取它们的存储、配置或运行态。

## 2. 分层职责

| 层 | 文件 | 职责 | 不负责 |
|---|---|---|---|
| 公开入口 | `index.mq.md` | 只有 `infer`/`classify`/`select` 三个函数签名与委托 | 实现细节、第二套语义 |
| 编排 | `lib/infer.mq.md` | 选项/配置校验、凭证读取、预算顺序、错误归一 | 协议字节布局、文档读取 |
| 数据契约 | `lib/context.mq.md`、`lib/contract.mq.md` | 上下文形状校验；JSON Schema 子集本地校验 | 领域语义、提示语正确性 |
| 普通数据 | `lib/json.mq.md`、`lib/bytes.mq.md` | 严格 JSON 解析（重复键/深度/值域）、UTF-8 字节转换、ASCII 头名比较 | 通用 JSON 解析器实现（复用 `std:data/json`） |
| 模型协议 | `lib/protocol.mq.md` | 唯一 OpenAI-compatible Chat Completions 文本请求/响应映射、错误分类、meta | 多供应商 SDK、流式 token、工具执行 |
| 传输 | `lib/transport.mq.md` | `resource.open` 打开 TCP/TLS，写一次请求，按上限读取，关闭 | HTTP 报文解析（`marqdo-ext-http`）、凭证、重定向 |
| 便捷函数 | `lib/methods.mq.md` | `classify`/`select` 的契约构造，全部委托 `infer` | 新执行模型 |
| 示例 | `examples/` | 确定性物理计算、目录选择、采购建议（消费者工程内运行） | 公开 API、第二套协议 |
| 验证 | `tests/`、`scripts/` | 白盒单元、fixture 集成、负例、请求内容断言 | 生产实现 |

## 3. 一次推理的数据流

1. 调用者构造 `context`（必选规则、已选知识、观察）与 `input`；两者都是普通 List/Map。
2. `ai.infer` 校验 `options.config`（endpoint/transport/model/path/credential_env）与 `limits`；未知字段或非法值 → `ai.input_invalid`。
3. 校验 `context` 形状与 `input` 普通 JSON 值域（有限浮点、安全整数、深度/项数上限）→ `ai.input_invalid`。
4. 校验输出契约：只接受冻结的 JSON Schema 子集，不支持的关键字整份拒绝 → `ai.contract_unsupported`。
5. 若配置了 `credential_env`，用 `resource.request("env.get")` 读取宿主已授权的环境变量；失败 → `ai.model_unconfigured`。凭证只用于一次 `Authorization` 头。
6. `protocol` 构造固定指令 + JSON 数据边界 + 契约的请求体；预算检查（context+input ≤ 64 KiB，契约 ≤ 16 KiB）。
7. `transport` 打开 TCP/TLS 流，写入请求（`marqdo-ext-http` 构建报文），按 `max_response_bytes` 有界读取，关闭流；HTTP 报文解析与 chunked 解码由 `marqdo-ext-http` 负责。
8. `protocol` 校验状态码、响应体、`choices` 单元素、`message.content`、`finish_reason`；拒绝 `tool_calls`/`function_call`；对文本契约直接校验有界文本，否则严格解析单个 JSON 值并按契约校验。
9. 返回 `{ok:true, value, meta}`；可恢复失败返回 `{ok:false, code, message, details}`，不携带 `value`。

## 4. 权限与安全边界

- 网络、环境变量、预算都是宿主授权；`pure` 模式拒绝网络，`project` 模式需要精确 `--allow-net <HOST>` 与 `--allow-env <NAME>`。缺授权由 CLI fail-closed。
- 模型输出是不可信数据：结构合法不证明语义正确；`reason` 不是推理证明；工具调用/代码/路径不会被执行。
- 凭证不进入上下文、模型消息、meta、错误消息、Observation 或日志。
- `context` 的 `source` 只用于本地追溯，模型只收到短 `source_label`；本包不拼接 URL/路径去读取任何内容。
- 硬性业务规则必须由程序独立检查；本包只在 prompt 中说明数据边界，安全不依赖提示语。

## 5. 关键取舍

| 取舍 | 原因 | 记录 |
|---|---|---|
| 单一 OpenAI-compatible 非流式协议 | 首个真实接入链路，避免多供应商 SDK 与流式复杂度 | ADR 0001 |
| 不使用服务端 `response_format`，本地严格解析 | 最小协议只保证文本；不假定供应商 schema 支持 | ADR 0001 |
| 响应/输出上限 16 KiB | 现行 HTTP Package 以 `List<Int>` 字节列表暴露报文，逐字节追加是平方级成本；256 KiB 在本运行时不可承受。属可下调的真实公共限制 | ADR 0001 / STATUS |
| 文档目录/章节读取不在本包实现 | 运行期文档访问属 CLI 通用能力；本包只消费普通数据 | STATUS AI-U1 |
| 严格 JSON 重复键检查在本包做词法预检 | `std:data/json` 无重复键检测；已登记 AI-U2b，待上游严格模式后移除 | ADR 0001 / STATUS |

## 6. 不实现

不新增 Agent/Workflow/Graph/Node/Chain/Crew 执行模型，不新增 `@agent`/`@skill`/`@prompt` 语言标记；不建 ContextManager/MemoryManager/RAG/向量数据库、独立 Markdown parser、索引器或知识图谱；不启动隐式 Agent Loop，不自动执行工具、递归读取文档、访问文件或修改项目；不提供任意 shell/eval；不负责模型训练、权重管理、全套供应商 SDK、图像/语音、网页智能体、自动插件安装、长期会话、多租户或任务调度。
