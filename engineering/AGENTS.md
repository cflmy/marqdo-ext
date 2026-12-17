<!-- marqdo:repo-conventions v1 -->
# AGENTS.md — engineering

全局规范唯一来源：[marqdo 仓库开发规范](https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md)。本文件只写本仓边界，不复制全局规范或合同正文。

## 1. 本仓定位与唯一权威

- catalog ID：`engineering`；父级：`marqdo-ext`；角色：extension（显式 Package，不进入默认 Stdlib Bundle）；状态：active。
- 职责/本仓拥有：多文件零写入工程预检、唯一局部替换、过期摘要与 .git 保护路径拒绝及产物清单汇总；唯一包入口 `marqdo.yaml` 与 `index.mq.md`。
- 本仓不拥有：单文稿锚点模型（归 marqdo-ext-document）、归档编解码（归 marqdo-ext-archive）或隐式 Git 命令执行。
- 权威输入/合同：真实 CLI `MARQDO_BIN` + 显式 `MARQDO_STDLIB_DIR` Bundle；消费者通过 `marqdo.yaml` + `marqdo.lock` 显式导入 `@engineering`。

## 2. 必做 / 禁止

| 必做 | 禁止 |
| --- | --- |
| 只在本仓职责内修改，新增能力先附正反例与可操作错误码 | 实现其它仓库功能，复制 parser/实现/合同 |
| 用临时消费者经 `marqdo lock` 与真实 CLI 跑独立验收 | mock、字符串检查或原型冒充真实验收/PASS |
| 依赖使用固定 SHA/摘要与显式输入，保持默认拒绝与零隐式副作用 | 依赖父仓 checkout、兄弟仓相对路径、浮动分支 |
| 未运行写 `UNVERIFIED`，保持公共投影零私网/零凭据 | 伪造 entry/版本/CI 徽章/gitlink/发布资产 |
| 记录 SHA、制品摘要、平台、命令、退出码 | 提交密钥、凭证、构建产物或本地绝对路径 |
| 跨仓变更走 C2 → B2 → A2 晋升 | 自动 tag/release/合并，或直接改父仓/兄弟仓 |

- 不新增第二 catalog/manifest/lock/版本表/发布流程；不为单功能拆仓或建空壳仓。
- 不在本仓登记其它仓库后代路径；治理树最多两级 gitlink。

## 3. 构建、测试与证据

- CI/验收入口：`scripts/test.sh`（非交互、失败非零、不打印秘密，含不兼容版本范围锁拒绝负例与领域正反例）。
- 输入与依赖：真实 CLI `MARQDO_BIN` + `MARQDO_STDLIB_DIR`（直接标准库导入：std:fs/file、std:text/utf8）。
- 交付：显式 Marqdo Package 源码（`marqdo.yaml` + `index.mq.md`）+ 独立断言。
- 证据：候选 SHA、依赖/制品 SHA-256、平台/工具链、命令与退出码、日志位置、测试范围；FAIL/UNVERIFIED 不得写成 PASS。

## 4. 工单路由

- 语言/包锁定/运行时权限 → `marqdo-cli`；扩展领域装配 → `marqdo-ext`；本包领域语义 → 本仓。
- 通用流程遵循 [智能体开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md#智能体领取与交付工单)。
