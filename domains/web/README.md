# marqdo-ext-web

Marqdo **Web 逻辑子域**（`extensions/domains/web/`）。本目录属于 `marqdo-ext`
领域聚合，**不新增 gitlink、独立 catalog、`.gitmodules` 或发布线**；Design/Preview
是 `extensions/` 下的独立功能组件，证据与入口由 `extensions/components.toml`
登记。

本目录负责：固定 Web 作者合同、维护组合示例、协调 Design/Preview 的合同变更与
跨组件验收。它不承载生产 renderer/parser，也不复制任何子组件源码。

## 唯一入口

| 文档/入口 | 作用 |
| --- | --- |
| [docs/WEB-DESIGN.md](docs/WEB-DESIGN.md) | **唯一现行 Web 作者合同**：作者写什么、如何被确定性解释、什么被拒绝、命令/退出码/安全/handoff/诊断/变更流程 |
| [docs/ADR-0001-semantic-recoverability.md](docs/ADR-0001-semantic-recoverability.md) | Web 页面语义可恢复性检测与保留机制的架构决策记录（含审稿边界与 E0–E4 状态） |
| [docs/SEMANTIC-RECOVERABILITY.md](docs/SEMANTIC-RECOVERABILITY.md) | 语义图、查询规范、五类提取器对照、诊断契约与成本约束投影工程规范 |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | 本子域的组件关系、依赖规则、候选晋升、三层验收与工单路由 |
| [docs/WEB-04-delivery.md](docs/WEB-04-delivery.md) | WEB-04 三个组合案例与生产交付试验的记录 |
| [examples/research-workspace/](examples/research-workspace/) | §8 科研工作台组合示例（六个 `.mq.md`，原样收录） |
| [examples/doc-site/](examples/doc-site/) | 文档型网站组合示例 |
| [examples/quantum-editor/](examples/quantum-editor/) | 量子编辑器组合示例 |
| [examples/product-variants/](examples/product-variants/) | 多规格商品与库存状态语义可恢复性案例（含 `unverifiable` 区域演示） |
| [examples/research-workbench-app/](examples/research-workbench-app/) | 生产交付试验应用；不是 `web` Tool 的运行依赖 |
| `scripts/domain-acceptance.sh` | 领域组合验收入口（需要显式 `MARQDO_BIN`、已构建 `MARQDO_WEB_TOOL_JSON` 与浏览器夹具） |

## 目录

```text
extensions/domains/web/
├── README.md
├── AGENTS.md
├── docs/                 # 作者合同、领域流程、WEB-04 记录
├── examples/             # 组合示例与生产交付试验
└── scripts/              # 领域组合验收入口
```

## 当前事实

- Design (`web-design`) 与 Preview (`web-preview`) 在 `extensions/components.toml`
  中为 `active`，各自拥有 `entry = scripts/ci.sh` 和独立仓库；本目录不登记
  `entry`。
- 根 `components.toml` 只登记 `extensions` 领域；Web 不新增根级 domain 记录。
- `scripts/domain-acceptance.sh` 依赖 `tests/preview-browser.mjs`；该夹具在当前
  checkout 中不存在，脚本尚未运行，状态为 **UNVERIFIED**。不得把它写成 PASS。
- `examples/research-workspace` 等示例是组合输入；示例存在不等于 Design/Preview
  已对该候选完成真实运行验收。

## 边界

- 不实现 renderer、Markdown/语言 parser、数据库驱动或生产业务；不复制子组件源码。
- 不在本目录新增第二份作者合同；`docs/WEB-DESIGN.md` 是唯一作者面权威。
- 不把 Web 后代路径登记到根 `components.toml`，不新增第三级 gitlink。
- 生产框架与真实网络、数据库、认证属于 `examples/research-workbench-app` 或目标
  应用，不属于 `web` Tool 的运行时。
