# Web 领域开发与治理

本文件说明 `marqdo-ext-web` 作为 Web 领域聚合仓库的职责、子组件关系、依赖规则、激活门禁、候选晋升、三层验收与工单路由。**作者面规则不在本文件**：唯一现行作者合同是 [WEB-DESIGN.md](WEB-DESIGN.md)。两者分工固定，不得互相复制成第二份现行规范。

## 0. 当前事实与状态边界

- Web 领域整体状态为 `planned`。领域仓维护合同和示例，`design/`、`preview/` 固定两个独立仓库的开发提交，`web-components` 仍是计划子组件。
- 根仓库在 `extensions/web` 登记领域。功能实现、实际入口、领域验收和发布仍按激活门禁推进。
- 本仓库当前只允许治理内容：合同、指南、示例、跨组件集成测试夹具、发布装配脚本、ADR。**禁止**在本仓库建立生产级 renderer、解析器、数据库驱动或其他子组件实现，也禁止把子仓库源码复制进普通目录。
- 根仓库当前只有六个一级 active 组件（CLI、Conformance、View、Knowledge、Prove、Lint），没有 active domain。根校准入口见 [迁移台账](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md)、[架构](https://github.com/cflmy/marqdo/blob/main/docs/ARCHITECTURE.md)、[开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md)、[仓库任务](https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-TASKS.md)。
- 本文出现的“将/目标/计划”都不是已实现事实；PASS 只属于绑定候选源码与制品身份的真实运行结果。

## 1. 领域与子组件关系

领域聚合只拥有固定组合、合同、综合示例、跨组件验收与发布协调；功能组件拥有各自源码、构建、测试与制品。目标结构与职责：

```text
marqdo-ext-web/                 # 聚合，不含生产实现
├── design/                    # marqdo-web-design（planned gitlink）
├── preview/                   # marqdo-web-preview（planned gitlink）
├── docs/WEB-DESIGN.md         # 唯一 Web 作者合同（本文件同级）
├── docs/DEVELOPMENT.md        # 本文件
├── examples/                  # 完整组合案例，不是官方运行实现
├── tests/integration/         # 跨组件、浏览器、交付验收（未来）
├── scripts/integration.sh     # 领域验收入口（未来，未创建前不得被引用）
├── components.toml
└── .gitmodules
```

| 仓库/组件 | 产物与接口 | 职责 | 禁止 |
| --- | --- | --- | --- |
| Ext-Web（本仓，`web`） | 固定组合、合同、综合验收 | 定义领域作者面和设计原则；协调变更及发布 | 实现第二个 Design/Preview；伪造 `entry`/`tool.json`/版本 |
| Design（`web-design`） | 独立 Rust library（建议 package `marqdo-web-design`） | 公共 Analysis 读取及校验；文档解释；组件/依赖图；诊断、handoff Markdown | 启动服务、渲染 DOM、读密钥、调用 LLM、复制 CLI parser |
| Preview（`web-preview`） | 独立 executable + `tool.json`，`web` 唯一工具入口 | 消费 Design 公开 API，生成安全离线 HTML 预览及通用有限状态交互 | 自己再解释布局表、写任务专用 JS、启动生产服务器 |
| Components（`web-components`，后续） | 可复用 `.mq.md` 设计模板或真实可选库 | 普通组件样式、设计样例、复用与独立验收 | 扩展 renderer 私有标签以适配单个组件 |

设计交付（handoff）属于 Design，不另立 Handoff/Style/Layout/Animation 仓库。首批仅 Design、Preview 两个功能仓库；若组件库只有少量模板，先放领域 `examples/` 或 Preview 的通用测试 fixture，只有出现至少两个独立真实复用模板及稳定合同后才准入 `components`（WEB-06），且不阻塞首版。

## 2. 依赖规则

`components.toml` 只登记**直接子组件**；Gitlink 是提交身份唯一权威，`.gitmodules` 是权威远端唯一记录，catalog 不重复 SHA、远端和实际语言包锁。计划依赖不得冒充实际依赖。

| 规则 | 内容 |
| --- | --- |
| 领域自身 | `kind = "domain"`、`requires = []`、无运行入口、无 `tool.json`；领域组合输入由 active 子树决定 |
| Design | `requires = ["cli"]`；独立 Rust library，消费 CLI 公共 Analysis 3；不依赖 Preview |
| Preview | `requires = ["cli", "web-design"]`；依赖 Design 的精确发布 crate 或 Git revision，并由 `Cargo.lock` 固定 |
| Tool 依赖例外 | Tool 可依赖**显式声明的独立领域库制品**（如 Preview→Design），不能依赖其他 Tool 私有实现或主仓库路径 |
| 禁止 | `requires` 指向 domain；active 依赖 planned；循环 DAG；`../design` 式永久路径依赖；直接依赖 CLI 私有 Rust crate；同名重复权威实现 |
| 独立构建 | Design/Preview 各自 clone/build；组合候选允许 CI 以明确 dependency override 验证，但发布必须以锁文件固定真实依赖身份，不能把测试 override 伪装成发布组合 |

`components.toml` 中三条记录当前都是 `state = "planned"`，因此**没有** `entry`。状态晋升与 `entry` 一起更新，只发生在对应真实入口、独立 CI 和候选提交可获取之后。

## 3. 激活门禁（planned → active）

一个 Web 子组件从 planned 晋升 active，必须同时满足：

1. 真实责任仓库已存在并推送到 `https://github.com/cflmy/<name>`；远端、默认分支和权限可核查。
2. 已有实际实现而非空壳：公开 API 或工具入口、直接依赖、独立构建可复现。
3. 仓库内存在真实的独立验收入口（建议 `scripts/ci.sh`），从明确的 `MARQDO_BIN`、依赖制品位置和隔离输出目录读取，不自行拉取浮动 CLI 或其他组件 main。
4. 候选提交在组件 CI 真实通过，证据绑定提交 SHA、平台、工具链、依赖制品 digest、命令与日志。
5. Design 的解析/模型/诊断路径和 Preview 的 `tool.json`（`schema = "marqdo.cli-tool"`、`command = "web"`、`api_revision = 1`、`analysis = 3`）是真实文件，不是示例或占位。
6. Design/Preview 作为配对候选在同一组合中验证通过；Preview 不复制 Design 的解析规则。
7. 本仓库 `components.toml` 更新 state/entry，并在 `.gitmodules`/gitlink 中锁定已推送的精确 SHA；领域 CI 真实通过。
8. 最后才在根仓库以精确领域提交挂入 `extensions/web` 的 `kind = "domain"` 记录并运行递归校验与受影响组合验收。

里程碑对应关系（编号是规范内计划 ID，不是远程工单号）：

| ID / 责任仓 | 范围 | 当前状态 |
| --- | --- | --- |
| WEB-00 / Ext-Web | 固定 §6–§7 设计合同、示例、真实 Analysis 原型验证、明确候选 Rust API | 合同与 §8 示例已落库；真实 CLI/原型验证（W-M0）未执行 → `UNVERIFIED` |
| WEB-01 / web-design | Analysis 3 消费、精确组件引用、递归布局/场景模型、诊断、源身份 | 未开始（planned） |
| WEB-02 / web-preview | 通用渲染器、离线制品、模拟场景、响应式、XSS/安全、Tool 包 | 未开始（planned） |
| WEB-03 / web-design | handoff、组件/依赖图、独立单组件交付、漂移标识 | 未开始（planned） |
| WEB-04 / Ext-Web | 三个组合设计案例、真实浏览器、一个生产框架交付试验及边界报告 | 未开始（planned） |
| WEB-05 / 根 + Ext-Web | 精确候选推送、递归接入、冷安装独立 Tool、生态验收 | 未开始（planned） |
| WEB-06 / components | 至少两个独立真实复用模板及稳定合同后创建；不阻塞首版 | 未开始（planned） |

首版里程碑：W-M0 技术风险验证 → W-M1 设计编译 → W-M2 交互预览 → W-M3 交付 → W-M4 发布。复杂前端、真网络、WASM、动画、生产框架互操作生成、Components 子仓库及多智能体调度全部是后续独立任务，不得成为首版无限延期的理由。

## 4. 候选晋升流程（组件 → 领域 → 根）

固定三层递进，逐层使用真实候选，不允许跳层或把未推送提交写进父层：

1. **组件候选 C2**：在功能仓库提交 PR，跑独立 CI；记录正/负例、授权边界、固定依赖、打包 smoke、真实 CLI 制品。审核通过后推送精确提交（可获取、非浮动分支）。
2. **领域候选 B2**：在本仓库 PR 中新增/更新真实子模块（`git submodule add https://github.com/cflmy/marqdo-ext/blob/main/web-design/.git design` 等），在领域候选内 `git -C design checkout --detach "$DESIGN_SHA"` 锁定 C2；同步更新 `components.toml` 与 `.gitmodules`。运行领域组合验收：`tests/integration`、真实浏览器夹具、跨组件接口、handoff、示例回归。领域 PR 通过后推送并得到 `WEB_SHA`。
3. **根候选 A2**：在根仓库 PR 中以 `git submodule add https://github.com/cflmy/marqdo-ext/blob/main/.git extensions/web` 挂入 `WEB_SHA`，更新根 `components.toml` 的 `web` domain 记录，先验证嵌套远端再检出，运行根递归校验和受影响组合验收。

约束：

- 先推送子仓库提交，再在父层提交精确 gitlink；禁止 `git submodule update --remote` 在发布/验收中追踪浮动分支；子模块 detached HEAD 只用于复现与集成，开发在子仓库独立分支进行。
- 同一工具契约或组合切换需要同时更新多个组件时，在一个候选组合中提交整组 gitlink，一次切换，不并列维护新旧两份。
- 领域/根候选失败时不晋升；回退用新提交恢复上一组通过的 gitlink，不重写子仓库历史。
- 只修改本轮相关治理文件和集成脚本，不借机重构 CLI、Knowledge、Prove、View、Lint 的功能代码。
- 文档改动若不能证明不影响合同，不能缩减测试；作者合同变更必须配对实际消费者（Design/Preview）同候选验证，只留 Git 历史。

## 5. 三层验收与证据

| 层 | 本次 Web 领域的具体内容 | 证据 |
| --- | --- | --- |
| 组件 CI | Design：格式/静态检查、单元、真实 CLI contract、负例、诊断、handoff、打包；Preview：渲染/E2E、真实浏览器、XSS、冷安装、Tool 打包 | 候选 SHA、平台、CLI/Design 制品 digest、命令、日志、CI URL |
| 领域 CI（B2） | 固定本领域子 gitlink 与跨领域输入；复用同 SHA/同制品/同环境证据，再跑领域专属组合：§8 示例、三案例、递归/实例独立性、浏览器、handoff、独立组件预览 | 领域 SHA、子 gitlink、组合命令、日志、制品摘要 |
| 生态 CI（A2） | 检出固定递归树、验证跨领域闭包、基础冷安装、公共 conformance、跨域组合与发布；planned 不计入 PASS | 根 SHA、领域 SHA、叶子 SHA、制品摘要、环境、完整日志 |

- 同样候选的有效证据可复用；身份不匹配必须重跑，不重复运行全部测试三次。
- 任何必需 FAIL 或 `UNVERIFIED` 阻止对应阶段验收；mock、原型或模拟测试不能冒充生产验收。
- 主仓库的校验入口是 `python3 scripts/check-layout.py --checkouts`（递归展开、active/gitlink 一致、planned 无实现文件、依赖 DAG）。Web 领域自己的 `scripts/integration.sh` 尚未创建；在真实创建并通过前，`components.toml` 不得声明 `entry`，CI 也不得引用它。

## 6. 工单路由

先固定根 SHA、领域 SHA、叶子 SHA、CLI 制品及最小复现，找**第一个违反公开合同的所有者**，不按错误最终显示的仓库定责；每个真实缺陷只有一个主要责任工单。

| 症状 | 责任仓库 |
| --- | --- |
| Design 解析/模型/诊断/handoff 缺陷，或未按合同解释作者面 | `marqdo-web-design` |
| Preview 渲染、安全、CSP、离线制品、Tool 包/安装缺陷 | `marqdo-web-preview` |
| 作者面语义歧义、示例与合同不一致、领域组合/跨组件接口冲突 | 本仓库（`marqdo-ext-web`），先 ADR/Issue 明确语义 |
| CLI Analysis 公开字段/协议缺陷 | CLI（仅在排除 Design 使用错误、保留最小 fixture 与实际 Analysis 后） |
| 根 gitlink、跨领域集成、发行组合、治理校验 | 根仓库 `marqdo` |
| 生产框架实现缺陷（科研任务台等） | 相应生产应用仓库，不在 Web 工具内 workaround |

工单按根仓库 `.gitea/ISSUE_TEMPLATE/change.md` 的结构记录：责任与范围、环境与复现（平台、各层 SHA、最小输入、命令、实际/预期）、验收（正例/负例/授权边界/消费者回归）、交付（PR、精确提交、CI 与集成 PR）。跨仓阻塞在上游开关联工单，在消费者记录回归条件。

禁止：在根或聚合脚本加入 workaround、复制协议或绕开权限；把设计领域可解释的问题推给 CLI 新增专属语法/字段/parser。

## 7. 本地开发命令与边界

当前阶段（仅有合同与示例）可做：

```bash
git fetch origin && git reset --hard origin/main   # 本仓库工作副本
ls docs examples tests                               # 只读检查
```

尚未可用、只有在真实激活后才允许写入文档或 CI 的命令：Design/Preview 的 `cargo test`/`scripts/ci.sh`、领域 `scripts/integration.sh`、根 `python3 scripts/check-layout.py --checkouts`、`bash scripts/integration.sh`、`marqdo tool install .../tool.json`。任何现在执行这些命令的“PASS”都是伪造的。

边界提醒：

- 本仓库不得出现生产实现；测试夹具、小型集成脚本不属于业务逻辑迁移通道。
- 本仓库不提供运行时入口，也不需要另一份 `tool.json`；`web` 命令的唯一工具入口属于 Preview。
- 浏览器端不运行 WASM；预览不连数据库/网络；复杂视觉与业务留在生产框架。
- 文档用中文，结论式表达；必须区分“现行合同 vs 计划实现”“已验证 vs UNVERIFIED”“责任仓库 vs 消费者”。

## 8. 文档与合同治理

- [WEB-DESIGN.md](WEB-DESIGN.md) 是唯一现行作者合同；[DEVELOPMENT.md](DEVELOPMENT.md)（本文件）是领域治理与开发指南。组件仓库的 `README.md`/`AGENTS.md` 只链接这两份文件，不复制正文。
- 本仓库 `examples/` 是示例，不是官方运行实现；示例未经真实 CLI 验证时标记 `UNVERIFIED`，且不得声称 PASS。
- 根仓库规范文本只作为本轮实施输入/历史 ADR，完成后治理规则合并进根 `docs/ARCHITECTURE.md`、`docs/DEVELOPMENT.md`、`AGENTS.md` 与 `docs/MIGRATION.md`，不能形成第二份现行规范。
- 合同语义变更流程见 WEB-DESIGN.md §11：本仓库 ADR/Issue → 配对 Design/Preview 候选 → 同步合同/示例/测试 → 一次切换，无旧作者面兼容路径。
