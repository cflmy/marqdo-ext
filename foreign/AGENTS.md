# AGENTS.md — marqdo-ext-foreign

<!-- marqdo:repo-conventions v1 -->

生态级仓库开发规范：https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md

## 本仓定位与唯一权威

- catalog ID：`foreign`；父级：`marqdo-ext`；角色：extension（显式 Package）。
- 本仓拥有：外联高级封装、任务参数/结果校验、顺序批量编排、结果整理、稳定错误码的
  用户指引、Provider 使用文档与示例。
- 本仓不拥有：进程启动/监督/取消、权限、超时与输出预算、Provider 探测与摘要校验、
  Foreign Wire、Bash/PowerShell 解释器映射、第二套任务调度器。以上属于 `marqdo-cli`。
- 权威上游合同：`marqdo-cli` 的 `spec/foreign.md`、`spec/evaluation.md`、
  `docs/adr/0044-process-resource-operation.md` 与
  `docs/adr/0078-bounded-process-supervision-and-tasks.md`。
- 本仓公开入口：`index.mq.md`；实现分模块在 `lib/`。

## 知识文档查找

先用 `marqdo knowledge query "Foreign 外联库迁移对照表" --exact --slice document` 查找[迁移指南](docs/MIGRATION.md)，再按来源核对当前入口、实现与正反例。查其他知识用对应术语替换查询词。生态工作区在根目录按根 `docs/KNOWLEDGE-INDEX.md` 编译、检查、重查。独立 checkout 可在本仓运行 `marqdo knowledge compile . --exclude 'examples/**' --exclude 'tests/**'` 和 `marqdo knowledge check .`，示例与测试由临时消费者装配。不要提交 `.marqdo/`。

## 必做 / 禁止

| 必做 | 禁止 |
| --- | --- |
| 只用现行 `foreign.*` / `process.*` 公共能力组合 | 复制监督器、Wire、注册表或新建 IPC/服务 |
| 执行前校验，失败给下标与下一步 | 把未执行或失败写成成功，或静默丢弃失败项 |
| 批量顺序与输入一致 | 在拓展库偷偷建立线程池/并发调度 |
| 真实 CLI + 真实 Provider 验收 | mock 冒充 Provider；字符串检查冒充 PASS |
| 未运行写 `UNVERIFIED` | 伪造 entry/版本/CI/PASS/发布资产 |
| 文档写清权限、环境、预算、失败原因 | 自动授权、自动下载运行时、把进程隔离称沙箱 |

- 不得覆盖核心 `foreign.run` / `foreign.call` 的含义；导入别名必须是 `foreign_tools`
  一类独立名称。
- 不得把 token、密钥或敏感环境变量写入文稿、锁、fixture、日志或 Observation。
- 不在本仓维护第二份 catalog/manifest/lock/发布流程。

## 构建、测试与证据

- 验收入口：`scripts/ci.sh`，显式输入 `MARQDO_BIN` 与 `MARQDO_STDLIB_DIR`。
- 期望值来自真实 Observation 终值；修改公开行为必须单独评审并更新文档。
- 记录候选 SHA、CLI/Bundle 版本、平台、命令、退出码与日志位置。
- 当前平台证据：Linux x86_64；其他平台未运行即 `UNVERIFIED`。

## 工单路由

- 进程监督、权限、Provider 注册、Wire、超时/输出预算缺口 → `marqdo-cli`。
- 本包函数、校验、批量、整理、指引与文档 → 本仓工单。
- catalog/激活/组合验收 → `marqdo-ext` 与根仓。
