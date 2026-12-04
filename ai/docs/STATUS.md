# marqdo-ext-ai 实现与验证状态

状态基线：2026-11-29（Asia/Shanghai）。本文件区分**已实现**、**已用真实 CLI 验证**、**UNVERIFIED** 与**被上游阻塞**四类事实；未运行项不写成 PASS。证据见 `docs/evidence/` 与各次 CI 日志。

## 1. 交付摘要

| 项 | 状态 | 说明 |
|---|---|---|
| 公开 API（`infer`/`classify`/`select`） | 已实现 | 契约见 [API.md](API.md) |
| 单一模型协议（OpenAI-compatible 非流式） | 已实现 | ADR 0001 |
| 严格 JSON（重复键/深度/安全整数/有限浮点） | 已实现 | 词法预检为临时守卫；官方 Bundle 0.3.0 已提供 `json.严格解析`，本包切换待正式 Bundle/CI 镜像发布（AI-U2b） |
| 输出契约子集校验 | 已实现 | `lib/contract.mq.md` |
| 可恢复错误族 | 已实现 | 10 个冻结码；宿主错误仍为 CLI RuntimeError |
| 本地 fixture 集成（真实 CLI + 真实 TCP + 真实 HTTP） | 已验证 | 39 个候选 case + 白盒单元（rc.6 与 rc.5 CI 镜像均 PASS） |
| 真实模型 smoke（TLS，真实凭证） | 已验证（本地，含瞬时失败） | 2026-11-30 真实请求 4 次尝试：3 次瞬时 TLS 读错误、1 次 PASS（model/finish/label 校验）；报告 `docs/evidence/real-model-2026-11-30/real-model-smoke.json`；CI 默认 UNVERIFIED |
| 独立 CI（rc.5 ci-shell 镜像） | 见 §5 | Woodpecker 流水线已提交 |
| 两个独立示范 | 部分 | 采购建议闭环可用；量子物理确定性可用；量子**自主锚点选择→读取→判断→计算→解释**闭环已由 CLI #24 候选解锁（候选 lane `scripts/candidate_document_cycle.sh`） |
| 父仓激活 / 发行 | 未开始 | 由父仓 AI-I1 按 C2 → B2 → A2 决定 |

## 2. 上游阻塞（必须如实保留）

| 编号 | 仓库 | 缺口 | 证据 | 影响 |
|---|---|---|---|---|
| AI-U1（[marqdo-cli#24](https://github.com/cflmy/marqdo-cli/issues)） | `marqdo-cli` | **已解除**：CLI #24 合并 `afea4f947473ae4cd5688e53a6545cce7f327b2f` 提供 `document.outline`/`document.read`（同一 prepare 快照、精确 span/digest、结构化失败） | `docs/evidence/2026-11-30-ai-u1-document-cycle.md` | ext-ai 候选 lane 已验证「选择锚点→精确读取→判断」闭环；默认 CI 镜像仍无该 builtin，故候选 lane 与默认套件分离 |
| AI-U2（[marqdo-ext-http#13](https://github.com/cflmy/marqdo-ext/issues)） | `marqdo-ext-http` | **已解除**：字节预算修复已合并（`8fe0bee24c92a5a71747b67fa4f9265993c110b7`），本包 lock 已重 pin 到合并提交；6 头请求可在默认预算下重复构造 | `docs/evidence/2026-11-30-bundle03-strict-and-http-pin.md` | 多步真实推理的传输预算阻塞解除；真实 loopback 多请求领域测试由 ext-http#3 跟踪 |
| AI-U2b（[marqdo-std-data#13](https://github.com/cflmy/marqdo-std/issues)） | `marqdo-std-data` | 上游已解除：官方 Bundle 0.3.0（根 main `51c335e5`）提供 `json.严格解析`；本包切换需等该 Bundle/CI 镜像正式可用，当前保留词法兜底 | `docs/evidence/2026-11-30-bundle03-strict-and-http-pin.md` | 严格 JSON 语义唯一来源已回到数据组件；本包不再扩展词法扫描范围 |
| AI-U3 真实模型稳定性 | `marqdo-cli` / 网关 | 早期 4 次尝试中 3 次瞬时 `tls read failed: Resource temporarily unavailable`；2026-11-30 使用 Bundle 0.3.0/HTTP 合并提交后真实 smoke 首次尝试 PASS | `docs/evidence/2026-11-30-bundle03-strict-and-http-pin.md` | 不作为稳定 CI 门禁；继续记录更多环境样本 |

## 3. 门禁状态（工单 §13.2，逐项）

判定口径：PASS 只在**同候选、真实执行**后记录；BLOCKED = 依赖上述上游工单；UNVERIFIED = 未在真实环境执行。

### A. 架构与公共契约

| 编号 | 状态 | 依据 |
|---|---|---|
| A01 | PASS | `scripts/ci.sh` 在临时消费者工程中冷启动；不读父仓/兄弟仓源码 |
| A02 | PASS | 无 Agent/Workflow/ContextManager/独立 Markdown parser/语言标记；控制流为普通文稿 |
| A03 | PASS | 依赖仅 CLI + `marqdo-ext-http` + 默认 Bundle；干净环境核心 fixture 通过 |
| A04 | PASS | 单一协议/接口；lock v4 固定 HTTP 精确提交；无历史协议分支 |
| A05 | PASS | `check`/import 无模型调用；unit 与 no-request case 断言请求数 0 |
| A06 | PASS | 真实 CLI 公开 `call` 执行示例；规则与推理点在同一文稿 |
| A07 | PASS | HTTP/JSON/权限复用公共能力；传输仅编排 `resource.open`；ADR 0001 |
| A08 | PASS | README/STATUS/manifest/ADR 与实现一致；候选接口不写成已存在 |

### C. 上下文与锚点

| 编号 | 状态 | 依据 |
|---|---|---|
| C01 | PASS（候选） | `document.outline` 返回同一快照的 Unit/Anchor 目录；候选 lane `document_cycle` 以真实 CLI 验证（CLI `afea4f9`） |
| C02 | PARTIAL | 模型只收到调用者传入的有界目录 + 有限编号；读取以显式快照数据验证，非运行期自主读取 |
| C03 | PASS（候选） | `document.read` 返回 exact UTF-8 byte slice 与 unit/anchor；CLI 契约测试覆盖同名不同父/字节边界；ext-ai 候选 lane 验证 anchor 读取（CLI `afea4f9`） |
| C04 | PARTIAL | 未知编号/重复/越权在示例程序中拒绝；`document.read` 现支持 expected_digest，候选示例尚未覆盖过期摘要重定位 |
| C05 | PASS | 引用不自动导入/执行/联网；读取纯知识无模型副作用（模型调用只发生在显式 infer） |
| C06 | PARTIAL | 必选规则由调用者显式提供、程序另做确定性检查；超预算收缩逻辑由调用者程序承担（示例演示） |
| C07 | PASS | 上下文/输入为普通数据；两次 infer 不自动携带历史 |
| C08 | PARTIAL | 候选 lane 中锚点读取与直接文本走同一 classify 输入形态；同内容双路径一致性专项尚未补 |
| C09 | PARTIAL | 单次 infer 固定 1 请求且调用者显式预算；多轮扩充受 AI-U2 限制 |

### I. 智能推理与执行

| 编号 | 状态 | 依据 |
|---|---|---|
| I01 | PASS | 真实 CLI 经真实 TCP 路径请求 127.0.0.1 fixture，严格校验后返回；请求计数断言 |
| I02 | PASS（本地）/ UNVERIFIED（CI） | 真实 TLS 模型服务单次推理 smoke PASS（证据：`2026-11-29-acceptance.md` §3）；CI 无凭证，不写成 PASS |
| I03 | PASS | 文本/有限选择/结构化判断契约；不支持 schema、额外字段、重复键、非法类型、未知枚举、超限输出均拒绝 |
| I04 | PASS | 结果回到普通分支；局部候选由程序绑定；`tool_calls`/任意函数名不获得执行权 |
| I05 | PASS | 固定 fixture 响应下重复执行分支与确定性计算一致；远端非确定性未被隐藏 |
| I06 | PASS | 单次 infer = 1 请求；fixture 请求计数证明无隐式循环/重试 |
| I07 | PASS | 拒绝/截断/传输失败/服务端错误均有真实结果；失败不触发后续计算 |
| I08 | PASS（候选） | 候选 lane `document_cycle` 完成「选择锚点→精确读取→模型判断→确定性计算→解释」（真实 CLI `afea4f9` + fixture 模型；读取原文进入请求体、命中次数与解释串断言）；真实模型部分按 AI-U3 单独记录 |
| I09 | PASS | 采购 B01–B08 由 fixture + 确定性检查覆盖：预算/有效期/独立核验/人工确认不可由模型修改 |

### S. 安全、预算与证据

| 编号 | 状态 | 依据 |
|---|---|---|
| S01 | PASS | 缺少 `--allow-net`/`--allow-env` 时请求计数 0 或 CLI 失败；pure 模式拒绝 |
| S02 | PARTIAL | 端点只接受显式 `host:port`，无重定向/代理/URL；TLS 校验由 CLI 平台根负责；无效证书/未配置端点由 CLI 权威拒绝（本地无私有 CA 开关） |
| S03 | PASS | 模型只收到显式 context/input；fixture 断言未选供应商价格/核验标志未发送 |
| S04 | PASS | 恶意上下文/模型工具调用不改变配置、权限、预算或执行分支；硬约束由程序检查 |
| S05 | PASS | 输入/契约/响应/深度/列表长度/请求次数均有上限，超限显式失败 |
| S06 | PARTIAL | 单次有界读取与关闭已实现；阻塞读的取消/超时由 CLI 5s 宿主超时决定，远端是否计费不承诺 |
| S07 | PASS | 凭证不进入文稿/lock/fixture/日志/meta/模型输入；错误消息不含认证头；未声称 project 是 OS 沙箱 |
| S08 | PASS | JSON 数字 round-trip 测试；非有限值与超安全整数拒绝；句柄/代码不接受 |
| S09 | PASS | 真实 Observation 终态、返回值与 Analysis 摘要绑定；不伪造 token/变量事件 |
| S10 | PARTIAL | 无 telemetry/上传；独立消费者安装与 fail-closed 已测；完整最小授权矩阵见 §3 其余项 |

### R. 发行与跨仓

| 编号 | 状态 | 依据 |
|---|---|---|
| R01 | 见 §5 | 独立 CI 覆盖静态检查 + 单元 + fixture 集成 + 安全负例 |
| R02 | 未开始 | 需父仓在依赖（HTTP 等）状态满足后按 C2 → B2 → A2 激活；本仓不自行 tag/release |
| R03 | 未验证 | 依赖 Knowledge 公开输出实际组合，条件性 P1 |
| R04 | 未开始 | 独立研究计划为 P1，另行跟踪 |

## 4. 真实模型 smoke 状态

真实模型接入机制（TLS 客户端、平台根证书、`--allow-net`、`--allow-env` 读取凭证、Authorization 头、响应本地校验）已用 `llm.cflmy.cn:443` 的**无凭证 401 探针**与**带凭证单次推理**在本地验证；凭证值不落盘、不打印。证据：`docs/evidence/2026-11-29-acceptance.md` §3（`finish=stop`，模型标识一致，本地 enum 契约校验通过）。该服务为推理模型，响应含 `reasoning_content`，本包只消费 `message.content`。CI 不配置模型凭证，因此 CI 中默认为 `UNVERIFIED`，不得写成 PASS。

复现入口：`scripts/real_model_smoke.sh`（需 `MARQDO_AI_MODEL_ENDPOINT`、`MARQDO_AI_MODEL`、凭证环境变量名与联网授权）。其证据只记录配置标识、时间、成功/失败与本地校验状态。

## 5. CI 状态

- Woodpecker：`.woodpecker/ci.yml`（发布镜像 `marqdo-ci-shell:3.0.0-rc.5@sha256:8184439a…`），push/PR/manual 触发，执行 `scripts/ci.sh`。
- 本地等价验证：同一镜像内运行 `scripts/ci.sh` 全部 39 个 case PASS（`docs/evidence/2026-11-29-acceptance.md` §2）。
- 远程 Woodpecker 已激活仓库（repo id 22）。首个同提交流水线：[pipeline #1](https://github.com/cflmy/marqdo/actions)，commit `b7ed1f6ec52f3ed334c39e245d01ad5df8d3ca28`，event `manual`，workflow `ci` → `test` 成功（clone + test 两步 success）。后续 push 触发流水线以同仓日志为准。

## 6. 已知限制（非阻塞完整首版的部分）

- 单次 `infer` 只发一个请求；重试/降级/续写由调用者在显式预算内组织。
- 响应/输出上限 16 KiB（ADR 0001 §5），非工单建议的 256 KiB。
- 实时 token 事件、SSE server、增量 Observation、跨进程取消传播为 deferred；不建立私有 AI-to-View/MQDH 协议。
- 严格 JSON 重复键检测仍为临时词法预检；Bundle 0.3.0 已提供 `json.严格解析`，待正式 Bundle/CI 镜像发布后一次性切换（切换已在本地候选验证）。
