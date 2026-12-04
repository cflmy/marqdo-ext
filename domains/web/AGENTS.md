# AGENTS.md — marqdo-ext-web 协作约定

<!-- marqdo:repo-conventions v1 -->

生态级仓库开发规范：https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md


本文件约束在本仓库工作的 AI Agent 与开发者。**作者面规则以 [docs/WEB-DESIGN.md](docs/WEB-DESIGN.md) 为准，领域流程以 [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) 为准**；本文件只写协作纪律，不复制合同正文。

## 1. 先读什么

1. [README.md](README.md) 确认本仓定位（领域聚合，非生产实现）。
2. [docs/WEB-DESIGN.md](docs/WEB-DESIGN.md) 确认作者合同；任何涉及 `.mq.md` 语义、命令、退出码、安全、handoff 的判断以它为准。
3. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) 确认组件关系、依赖规则、激活门禁、候选晋升与工单路由。
4. 涉及跨仓时读根仓库 [AGENTS.md](https://github.com/cflmy/marqdo/blob/main/AGENTS.md)、[架构](https://github.com/cflmy/marqdo/blob/main/docs/ARCHITECTURE.md)、[开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md)、[迁移台账](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md)。

## 2. 事实边界（违反即返工）

- 领域与 **Design/Preview 已 active**（catalog 登记真实 `entry`，gitlink 固定已验收候选）；`web-components` 仍 `planned`，不登记 entry。功能入口/制品/PASS 证据以各仓实际候选为准。
- 未实际运行的验收一律标 `UNVERIFIED`；`examples/research-workspace` 的六个文件尚未在真实 CLI/Design/Preview 上运行。
- 本仓库是聚合仓库：不实现 renderer/parser/数据库驱动，不复制子仓库源码，不把业务逻辑藏在“集成脚本”里。
- 依赖（`requires`）已按真实构建核实；`planned` 子组件 gitlink 仅固定开发提交，不计完成率。

## 3. 修改规则

- **作者面语义变更**（标题/表格/布局/场景/命令/退出码/安全/handoff）只能通过本仓库 ADR 或 Issue，随后同步 `docs/WEB-DESIGN.md`、`examples/`、`tests/`，并与 Design/Preview 配对候选一次切换；不得并列维护第二份现行规范或旧协议 fallback。
- Design 是唯一解释实现；Preview 不能另加一套解析规则；不得要求 CLI 新增 Web 专属语法/关键字/字段/parser。
- 文档用中文、结论式表达；明确区分“现行合同 vs 计划实现”“已验证 vs UNVERIFIED”“责任仓库 vs 消费者”。
- 组件仓库的 `README.md`/`AGENTS.md` 只需链接本仓合同，不复制正文。
- 不修改根仓库 tracked 文件，不把 Web 后代路径登记到根 `components.toml`；根只登记 `web` domain。

## 4. 提交前检查

- 改动是否落在本仓库职责内（合同/指南/示例/测试夹具/装配脚本/ADR）？
- 是否引入未验证的实现声明、伪造入口、复制源码或第二份合同？
- 合同/示例/测试是否互相一致？示例是否保持规范原文（若修改需有 ADR 依据）？
- 是否给出了可复现命令、候选 SHA、平台与结果；失败与跳过项是否明确标记？
- 跨组件组合是否按 C2（组件）→ B2（领域）→ A2（根）顺序，且先推送子仓库提交再更新 gitlink？
