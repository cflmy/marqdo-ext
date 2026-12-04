<!-- marqdo:repo-conventions v1 -->
# AGENTS.md — ai

全局规范唯一来源：[marqdo 仓库开发规范](https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md)。本文件只写本仓边界，不复制全局规范或合同正文。

## 1. 本仓定位与唯一权威

- catalog ID：`ai`；父级：根（catalog 当前 `planned`）；角色：extension（显式 Package）。
- 职责/本仓拥有：模型协议数据、受控推理原语、输入/输出契约校验、可恢复 AI 错误族、两个示范文稿。
- 本仓不拥有：通用 HTTP 报文编解码（`marqdo-ext-http`）、TLS/TCP 与权限（`marqdo-cli` 通用资源能力）、JSON/UTF-8（默认 Bundle）、文档解析与运行期文档读取（CLI）、知识检索（Knowledge）、应用装配（MQDH/View）。
- 权威合同：本仓 [docs/API.md](docs/API.md)；上游契约：CLI Package/lock/资源能力、`marqdo-ext-http` 公开函数。
- 唯一模型协议范围：OpenAI-compatible Chat Completions 最小文本请求（非流式），冻结在 ADR 0001。

## 2. 必做 / 禁止

| 必做 | 禁止 |
| --- | --- |
| 只在本仓职责内修改，先开本仓工单 | 实现其它仓库功能，复制 parser/HTTP/JSON 实现或合同 |
| 用真实 CLI/制品与独立期望测试 | mock 服务冒充产品协议；字符串检查冒充真实验收/PASS |
| 依赖使用固定 SHA 与显式输入 | 依赖父仓 checkout、兄弟仓相对路径、浮动分支 |
| 未运行写 `UNVERIFIED` | 伪造 entry/版本/CI 徽章/gitlink/发布资产 |
| 记录 SHA、制品摘要、平台、命令、退出码 | 提交密钥、凭证、构建产物或本地绝对路径 |
| 跨仓变更走 C2 → B2 → A2 晋升 | 自动 tag/release/合并，或直接改父仓/兄弟仓 |

- 不新增第二 catalog/manifest/lock/版本表/发布流程；不建 Agent/Workflow/ContextManager 第二执行模型；不新增语言标记。
- 模型输出一律按不可信数据处理；工具调用、代码、路径不获得执行权。
- 凭证值不得出现在文稿、锁、fixture、日志、Observation、错误消息或模型输入。

## 3. 构建、测试与证据

- CI/验收入口：`scripts/ci.sh`（非交互、失败非零、不打印秘密、只写声明输出；构建与发布权限分离）。
- 输入与依赖：`MARQDO_BIN`（verified CLI）、`MARQDO_STDLIB_DIR`（installed Bundle）；`marqdo.yaml` 固定 HTTP 依赖精确提交。
- 交付：显式 Package 源码 + 真实安装/lock/run 正反例证据；真实模型 smoke 为可选独立入口。
- 证据：候选 SHA、依赖/制品 SHA-256、平台/工具链、命令与退出码、日志位置、测试范围；FAIL/UNVERIFIED 不得写成 PASS。见 [docs/STATUS.md](docs/STATUS.md) 与 `docs/evidence/`。

## 4. 工单路由

- 通用文档目录/章节读取缺口 → `marqdo-cli`（AI-U1：[marqdo-cli#24](https://github.com/cflmy/marqdo-cli/issues)）。
- HTTP 字节编码/受控传输能力缺口 → `marqdo-ext-http`（AI-U2：[marqdo-ext-http#13](https://github.com/cflmy/marqdo-ext/issues)）。
- 严格 JSON 重复键/深度模式缺口 → `marqdo-std-data`（AI-U2b：[marqdo-std-data#13](https://github.com/cflmy/marqdo-std/issues)）。
- 模型协议/领域语义/示例 → 本仓；激活与跨仓组合 → 根 catalog/父仓候选（AI-I1/AI-I2）。
