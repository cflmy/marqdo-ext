# AI 上下文边界契约（marqdo#55 §14.2 / marqdo-ext-ai#3 P1）

本文件是 `marqdo-ext-ai` 的上下文职责边界。它不定义文档结构或知识索引；那些事实
属于 CLI（`spec/document-structure.md`）与 Knowledge 的公开契约。

## 1. 职责表

| 职责 | 谁负责 | ext-ai 的行为 |
|---|---|---|
| 选择知识锚点/章节 | 调用方程序（普通 `.mq.md` 控制流） | 不选择、不猜测、不扫描 |
| 构造 context/input | 调用方程序 | 只消费显式参数 |
| 读取文稿正文 | 调用方程序（CLI 公开读取能力就绪后按 module/unit/anchor/span/digest 精确读取） | 不读文件、不复制 parser、不展开链接 |
| 检索/索引 | Knowledge（候选 + 定位 + 状态） | 不实现第二套索引/检索 |
| 模型调用 | ext-ai（`ai.infer/classify/select`） | 单次显式请求、无会话、无自动重试 |
| 结果校验 | 调用方程序 + ext-ai 的契约子集校验 | 模型输出只是候选，必须由程序约束/本地校验后才影响计算 |
| 流程/重试/退出 | 调用方程序 | 不实现 Agent Loop、工具循环或自动多轮 |

## 2. 两类上下文输入

- **必选依据**：调用方在 `context` 中显式传入的规则/约束条目；程序应在本地做
  确定性校验（例如分类标签白名单、范围检查）。`context` 是数据，不是系统指令。
- **相关参考**：调用方按需选择并传入的有限条目；ext-ai 不读取其来源、不递归
  展开链接、不因数量自动追加请求。

最小充分上下文由调用方构造：只放当前判断必需的规则与输入；不得以“预写全文”
规避 CLI 运行期读取能力缺失（[marqdo-cli#24](https://github.com/cflmy/marqdo-cli/issues)）。

## 3. 与 CLI / Knowledge 的组合约定

- CLI 提供 Analysis 3 的 module/unit/anchor/span/digest 事实；#24 就绪后普通程序
  用公开读取能力取得同一快照的正文。ext-ai 不复制该读取或任何解析。
- Knowledge 返回候选与精确定位（module/unit/anchor/span/digest、current/stale）；
  调用方决定读取哪些候选并把结果作为显式输入传给 ext-ai。ext-ai 不在内部调用
  Knowledge，也不依赖其安装。
- 文档组织/导航/AI 专用元数据不属于本包；本包不新增语法/索引/协议。

## 4. 预算与失败语义

| 项 | 契约 |
|---|---|
| 请求数 | 一次 `infer/classify/select` = 至多 1 次模型请求；无自动重试、无自动多轮 |
| context/input | 调用方构造并受现有大小限制；超限由调用方决定收缩或失败，ext-ai 不静默截断 |
| 输出 | 现有 16 KiB 输出上限；超限显式 `output.too_large`，不静默截断 |
| 响应 | 严格 JSON（重复键/非有限值/深度/长度）、契约子集校验；非法即错误码 |
| 网络/环境 | 必须显式 `--allow-net HOST` / `--allow-env CRED_ENV`；缺失 fail-closed |
| 模型输出 | 非确定性；只作为候选，必须经调用方程序/本地校验后才可用于状态或计算 |

## 5. 安全负例（真实 CLI fixture）

已有并持续运行的安全/失败用例（`tests/cases/`）：
`context_security_tool_calls`（知识文本中的指令/工具调用数据不获得执行权）、
`no_grant_refused`、`credential_missing`、`credential_ok`、`duplicate_keys`、
`non_finite`、`oversize_response`、`long_output_limited`、`input_invalid`、
`options_invalid`、`pure_refused`、`bad_enum`、`http_401/429/500`、
`not_json`/`extra_field`/`trailing_text`/`missing_choices` 等。

负例语义：恶意/外部文本不改变配置、权限、预算或分支；模型/工具输出不获得执行权；
凭据不进入模型输入之外（`--allow-env` 显式授权）、日志或报告。

## 6. 状态边界

- C01/C03/I08 依赖 CLI #24，保持 BLOCKED；不得用预写全文替代。
- AI-U2（HTTP 字节预算）由 `marqdo-ext-http#13` 修复候选解除；AI-U2b（严格 JSON）
  由 `marqdo-std-data#13` 严格入口解除。二者在合并/进入 Bundle 前仍按候选记录。
- 真实模型验收状态词见 `docs/STATUS.md` 与 `docs/evidence/`：本包不把 mock/fixture
  结果写成 `real-api-verified`。
