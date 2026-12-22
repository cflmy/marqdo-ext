# 开发指南：marqdo-web-preview

本文件描述 `marqdo-web-preview` 接入后的开发、构建、测试与验收合同。仓库当前状态为
`planned`：本文件中的目录、命令、入口和环境变量是**目标合同**，除本文档与
[README](../README.md)、[SECURITY](SECURITY.md)、[AGENTS](../AGENTS.md) 外尚无实现文件，
任何目标命令都不得被记录为已执行或已通过。

权威来源：

- 作者面与组件语义：[`marqdo-ext-web` / docs/WEB-DESIGN.md](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/WEB-DESIGN.md)
- 领域组合与激活流程：[`marqdo-ext-web` / docs/DEVELOPMENT.md](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/DEVELOPMENT.md)
- 设计解释实现与公开 API：[marqdo-web-design](https://github.com/cflmy/marqdo-ext/tree/main/web-design)
- 生态分层与验收：[docs/ARCHITECTURE.md](https://github.com/cflmy/marqdo/blob/main/docs/ARCHITECTURE.md) ·
  [docs/DEVELOPMENT.md](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md) ·
  [docs/MIGRATION.md](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md)

## 1. 状态与激活门禁

当前 `planned`，未接入领域 gitlink。加入第一批实现文件（`Cargo.toml`/`Cargo.lock`、
`src/`、`assets/`、`tool.json`、`scripts/`、`tests/`）前必须同时满足：

| 门禁 | 通过条件 |
| --- | --- |
| 上游 API 可用 | WEB-01 的 Design 候选 API 已冻结到可消费程度；Preview 只用公开类型，不需要复制解释逻辑 |
| 真实输入 | 有固定 `MARQDO_BIN`（候选锁定 RC.4 及以后产品制品）与真实 Design 制品；`check --emit` 的无版本 `marqdo.analysis` 行为已在真实夹具上确认 |
| Tool 协议 | `tool.json` 通过 CLI 现行 Tool revision 1 校验；`tool install`/分发/`remove` 在空 HOME、禁网环境真实通过（W27） |
| 安全负例 | W21–W25 至少一条真实浏览器证据绑定候选 SHA；安全合同不靠字符串检查 |
| 验收入口 | `scripts/ci.sh` 与 `scripts/package-tool.sh` 存在、可执行、真实通过，并记录命令与退出码 |
| 文档一致 | README/AGENTS/DEVELOPMENT/SECURITY 与实际实现、`tool.json`、命令和退出码一致（W36） |
| 领域接入 | 以上通过后，由 `marqdo-ext-web` 以精确提交更新子 gitlink；本仓库不自行改根仓库 |

计划阶段只接受文档改动。不创建空 `src/`、空 `scripts/ci.sh`、占位 `tool.json` 或伪造
`entry` 来“提前占位”；这类文件会被视为伪造实现与验收。

## 2. 计划目录与 crate 结构

单个主要 crate，不按表格、页面或子命令拆 crate。结构来自 Web 领域规范 §11，激活时按实际
实现收敛，但必须保持“`main.rs` 只做宿主接线、渲染与导出分离、资产固定”的边界：

```text
marqdo-web-preview/
├── Cargo.toml / Cargo.lock        # 锁定 marqdo-web-design 真实依赖身份
├── tool.json                      # 激活时由 package-tool.sh 一起产出/校验，当前不存在
├── src/
│   ├── main.rs                    # 3 个子命令、参数、退出码、stdout/stderr
│   ├── cli.rs                     # 入口与输入配置（需要时；不解析设计文档）
│   ├── render.rs                  # Design 模型 → 安全静态结构投影
│   └── export.rs                  # staging、资产校验、CSP、制品写出
├── assets/
│   ├── preview.css                # 固定基础主题与 Grid 布局
│   └── preview.js                 # 固定有限场景运行器（切换、焦点、重置）
├── tests/                         # 真实 CLI/Design 合同、浏览器、XSS、冷安装 fixture
│   ├── browser/                   # 真实 file:// 浏览器驱动与页面断言
│   ├── fixtures/                  # 正例与恶意/边界输入
│   └── evidence/                  # 绑定候选的 evidence manifest 与日志索引
├── scripts/
│   ├── ci.sh                      # 组件验收入口（激活时必须真实通过）
│   └── package-tool.sh            # 生成 Tool revision 1 bundle
├── docs/                          # 本目录（合同与安全文档）
└── README.md / AGENTS.md
```

约束：

- `main.rs` 不解释设计表格；所有表格/章节选择在 Design 中完成。
- `render.rs` 只消费 Design 的结构化模型（定义、实例、槽、布局、场景、来源），不读取
  原始 Markdown，不处理 Analysis 原始 JSON 的语义。
- `preview.js`/`preview.css` 是全部示例共享的固定资产；三个不同领域示例必须复用同一份
  renderer 资产（W31），只允许发布版本变化导致资产 hash 变化。
- 不在 `assets/` 放业务样例数据、任务专用值或页面特定 JS；样例数据来自设计文档。
- 测试 fixture 可以覆盖公共合同，但不得复制生产解释器作为 oracle；期望结果独立编写，
  并优先使用真实 Analysis 与真实浏览器。

## 3. 依赖与消费边界

### 3.1 依赖形式

| 依赖 | 允许 | 禁止 |
| --- | --- | --- |
| `marqdo-web-design` | 精确发布 crate 版本或明确 Git revision，`Cargo.lock` 固定 | `path = "../design"`、跟随 branch、测试 override 进入发布组合 |
| CLI | 通过 Design 间接消费公开 `check --emit` 结果 | 直接依赖 CLI 私有 crate（parser/AST/loader）、复制 resolver |
| Rust 生态 | 通用、有界、无网络/无脚本执行的可审计依赖 | 运行时抓取网络、嵌入浏览器执行、动态插件加载 |

Design 与 Preview 独立 clone/build。CI 允许为配对候选使用明确的依赖 override 验证组合，
但最终发布必须以 Cargo.lock 固定真实依赖身份；不能把 CI override 当作发布依赖（W35）。

### 3.2 只消费 Design API，不自行解释表格

Preview 不重复实现以下任何一项：Markdown 解析、`.mq.md` 章节/表头识别、Link 目标绑定、
`not_loaded` 的候选路径解析、anchor 生成、`UnitId.path`/`source_digest` 计算、场景可达性
与图循环校验、Handoff Markdown 生成。这些都归 Design（WEB-01/WEB-03）。

消费的公开模型以 Design 发布的 API 为准（见其 `docs/API.md`，provisional）；当前计划使用
`Design`、`DesignGraph`、`ComponentDef`、`Instance`、`Scenario`、`SourceRef` 等公开类型。
本地只允许做：

- 参数组合与调用 `load`/`handoff`；
- 布局枚举（`auto`/`1fr`–`12fr`/`120px`–`1200px`）到固定 CSS Grid 的通用映射；
- 场景状态到固定 JS 运行器的通用投影；
- 安全转义、资产复制、CSP、staging、制品写出；
- 诊断与摘要的显示格式（不改写 Design 的诊断代码与来源）。

若 Design 模型缺字段或语义不清：在 `marqdo-web-design` 开工单；若涉及作者面语义，先在
`marqdo-ext-web` 走 ADR，再配对候选。禁止在本仓库复制解析器、猜测 anchor、用文件名搜索
目标或自行解释表格来兜底。

## 4. `tool.json` 合同（目标示例，当前不提交实体）

按 Web 领域规范 §6.2，接入后的清单目标形态为：

```json
{
  "schema": "marqdo.cli-tool",
  "schema_version": 1,
  "name": "marqdo-web-preview",
  "version": "0.1.0",
  "command": "web",
  "entrypoint": "bin/marqdo-web-preview",
  "requires": {
    "protocols": {
      "marqdo.analysis": {
        "features": [
          "marqdo.analysis.document_ast",
          "marqdo.analysis.function_signature"
        ]
      }
    }
  }
}
```

约定：

- 这是**目标清单示例**，`name` 与 `0.1.0` 是规范建议值，不代表已发布或已注册。
- `command` 必须是 `web`，且生态中只能有一个 `web` Tool 入口；本仓库不声明第二个命令。
- `requires.protocols` 只声明实际消费的 `marqdo.analysis` 能力；Observation 不用于首版，因此不声明。
- 不写 `compatibility`、旧协议版本数组或迁移字段；不支持多版本作者面探测。
- `entrypoint` 与实际 bundle 内的二进制路径一致，且是唯一入口；不增加子命令入口脚本。
- 激活时 `tool.json` 与 `scripts/package-tool.sh` 一起进入仓库并通过 CI；本仓库在
  `planned` 阶段不创建该文件，README/本文档中的示例不得被误认为已提交清单。

安装与移除按现行 CLI 协议：`marqdo tool install <path>/tool.json` → `marqdo web ...` →
`marqdo tool remove web`。冷安装验证不改变 CLI 二进制；篡改 bundle 必须被拒绝。

## 5. 三条子命令与宿主职责

三条子命令是唯一作者入口。Preview 负责**宿主侧**接线，Design 负责**设计解释**，CLI 负责
**Tool 分发**。不新增 `web serve`/`web deploy`/`web agent`/`web generate-react`，不新增公共
JSON 命令结果协议。退出码统一为：`0` 成功；`1` 设计/静态校验失败；`2` 参数/环境/工具协议/IO
失败（CLI 自身返回的诊断按其文档保留）。stderr 诊断，stdout 摘要。

| 命令 | Preview 负责 | Design 负责 | CLI（宿主）负责 |
| --- | --- | --- | --- |
| `web check ENTRY --unit ANCHOR [--root DIR] [--semantic-audit] [--query SPEC]... [--extractor ID] [--fail-on-loss] [--format text\|json] [--verify-artifact FILE] [--timing]` | 解析参数；调用 `load` 与可选 `audit_recoverability`/`verify_artifact_consistency`；诊断写 stderr、报告写 stdout；按约定映射退出码 0/1/2 | 真实 `check --emit`、无版本 `marqdo.analysis` 校验、设计模型、语义图、6 类提取器反事实审计与漂移检测 | 发现 `tool.json`、分发 argv、按当前 `marqdo.cli-tool` 处理 |
| `web preview ... --out DIR [--theme light\|dark] [--emit-semantic] [--query SPEC]... [--max-bytes N] [--ablate FLAG]...` | 主题枚举校验；调用 `load`；渲染语义化 HTML `<table>`/`data-*`/Microdata 离线页面；可选写出 `semantic.md`/`semantic.json`；CSP 计算与 staging 原子发布 | 同上，返回递归模型与可选 `SemanticProjection` | 同上 |
| `web handoff ... --out FILE [--semantic-format handoff\|markdown\|json\|json-ld\|flat-json\|benchmark-json] [--query SPEC]... [--max-bytes N] [--ablate FLAG]... [--noise-level 0\|1\|2]` | 校验 `--out`、按格式调用 `handoff`/`project_semantics`/`export_experiment_bundle`、原子写文件、默认不覆盖 | 生成 Markdown 交付内容、强基线、受成本约束语义投影或 E1 配对实验包 | 同上 |

行为约定：

- `--unit` 为精确 anchor（无 `#`）；Preview 原样传给 Design，不扫描整个项目寻找页面。
- `ENTRY` 为项目内 `.mq.md`；`--root` 是显式项目范围，默认由 Design 按其公开规则处理；
  Preview 不把 `--root` 假装成 CLI 的 package root，也不推断跨包路径。
- `preview` 产物为单页离线制品：`index.html` + 必要本地资源（固定 `preview.css`/
  `preview.js` 与经校验的 raster 资产）。不生成开发服务器、热重载或网络请求。
- `check` 只做静态检查，不写出制品；`handoff` 只写派生 Markdown 快照，源文档仍是权威。
- 首版不承诺实时热重载；每次构建从源重新生成。改源后不重生成即显示旧原型属于使用错误，
  不是缓存协议。

## 6. 渲染器、制品与确定性

### 6.1 渲染

- 从 Design 的递归模型构造页面：父级只知道子槽与布局，禁止“父级渲染子级 HTML 字符串后
  拼接”；子组件按精确文档/Unit 身份与根实例 + 槽路径获得独立实例身份。
- 使用固定 HTML shell 与安全构造的静态标记，或 DOM `createElement`/`textContent`；通用 JS
  只做有限状态转换、焦点保持/移动与实例重置；不得执行源文本或 JSON 中的函数。
- 场景：每实例恰有一个初始状态；点击可见按钮改变该实例状态并只更新该实例区域；每实例
  提供重置入口，刷新回到初始状态；按钮明确标注“模拟”，不执行真实创建/提交/保存。
- 布局：所有行以 CSS Grid 实现；`fr` 用 `minmax(0, Nfr)`，`auto` 用 `minmax(0, auto)`；固定
  px 仅在空间允许时使用；默认 768 CSS px 窄屏按声明顺序折为单列；单行最多 12 槽。
- 可访问性：原生标题/表格/列表语义，按钮可键盘操作、可见焦点，状态提示用 `aria-live`；
  390px 下页面不得横向溢出（宽表允许组件内部明确滚动）。
- 静态导航只指向制品中实际存在的锚点或普通安全链接；指向未打包本地文件的原始链接只显示
  为来源提示，不从 `file://` 跳出原型范围。外部跳转必须由用户显式触发，不自动加载远端内容。
- 制品显示清晰的“原型 / 模拟”标识与本轮构建摘要；不显示本地绝对路径或秘密。

### 6.2 制品内容与确定性

- 单页离线优先：不从 `file://` fetch 外部 JSON（避免 CORS）或依赖开发服务器；数据序列化
  必须安全，防止 `</script>` 与 HTML 特殊字符打断容器。
- 若使用内嵌脚本/样式，由制品生成阶段计算 CSP hash；通用 `preview.js` 在所有示例内容不同
  时保持相同 hash（只随发布版本变化）。
- 相同输入 + 相同 CLI 制品 + 相同 Design 依赖身份，必须产生相同设计模型与相同交付内容
  （W28）；模型与 Handoff 的内容确定性是硬要求，预览制品优先做到字节可比。若构建摘要
  包含时间等非确定性内容，必须明确记录在证据中且不得进入安全/执行语义。
- 构建摘要与 evidence 只列真正使用的设计输入；不把完整 Analysis、未选择模块、环境变量或
  依赖源码打包进浏览器。
- 构建失败不产生新的“成功制品”；`--out` 已存在、写入源文件/项目锁/清单、写符号链接目标
  均拒绝，失败不删除用户既有目录。

## 7. 测试策略

所有正例必须使用真实 CLI 与真实 Design 制品；mock 只能用于隔离负例，不能作为合同正例。
具体 fixture 与期望结果独立编写，不复制生产解释器。

### 7.1 设计/渲染合同测试

- 真实 CLI + Design：至少覆盖 W11–W20 中与 Preview 相关的行为：递归三层以上、视觉包含环
  由 Design 拒绝；同组件重复实例状态独立（W12）；行号/slot/宽度/预算越界由 Design 拒绝；
  场景初始/转移/可达性非法由 Design 拒绝。
- Preview 自己的正例：多组件、多场景、两主题、单组件 `--unit` 切片、宽表/长标题；断言
  页面结构语义、实例 HTML 标识与 slot 路径一致、构建摘要内容。
- Preview 自己的负例：不可用 CLI、错误协议、超时、输出冲突、失败中断（W26）；缺模型字段
  或诊断不明确时明确失败并路由 Design，不部分渲染为成功。

### 7.2 真实浏览器（`file://`）

- 用真实 Chromium（记录版本）打开生成制品的实际 `file://` URL；不需要开发服务器、网络或
  fetch 转接器（W15）。DOM snapshot 或字符串检查不能替代真实浏览器断言。
- 390px 视口无页面横向溢出（宽表组件内部滚动允许，W16）；桌面布局重排正确。
- 主题切换、Markdown 标题/列表/表/图片/代码/链接展示正确（W17）。
- 真实点击 ready→loading→failed→retry→ready，重置/刷新规则一致（W18）。
- 复用两实例时切换一实例不修改另一实例或其焦点（W19）。
- 键盘导航、可见焦点、`aria-live` 状态通知（W20）。
- 安全负例按 [SECURITY.md](SECURITY.md) 的 W21–W25 用例在真实浏览器执行；观察网络请求、
  执行错误与页面状态，不只检查 HTML 字符串。
- 三个不同领域示例共用同一 renderer JS/CSS（W31），断言资产 hash 相同且无业务专用 JS 分支。

### 7.3 冷安装与分发

- 空 HOME、无 checkout、禁网：`tool install`、`web check/preview/handoff` 真实分发、
  `tool remove web`（W27）。
- 记录 CLI 二进制 SHA-256：安装/移除前后一致，Tool 安装不改变 CLI。
- 篡改 bundle（改二进制/清单/资产）必须被拒绝或至少不产生成功分发；记录实际行为。
- 安装后不残留本仓库路径依赖；移走 build 目录后仍可运行。

### 7.4 确定性与性能

- 同输入双构建：模型、Handoff、预览制品摘要比较；固定脚本 hash；源改动后摘要与受影响
  组件变化（W28）。
- 性能目标按 Web 领域规范 §15.5/§9.3：记录环境（Linux x86_64、4 vCPU/8 GiB/SSD）、
  fixture 规模、样本数、CLI 启动占比、峰值 RSS、P50/P95；未达到阈值时分析瓶颈并请维护者
  批准修订，不靠删除真实 CLI 检查提速。阈值与实测在真实执行前均为 `UNVERIFIED`。

## 8. `scripts/ci.sh` 与 `scripts/package-tool.sh` 激活要求

两个脚本当前不存在；激活时必须真实存在、可执行，并通过真实运行。不得用占位脚本或
“跳过”分支冒充组件入口。

### 8.1 `scripts/ci.sh`（组件验收入口）

- 入口合同（生态 §12.1）：从**明确传入**的 `MARQDO_BIN`、Design 制品位置（精确 crate
  版本或锁定 Git revision 的 Cargo 依赖）与隔离测试输出目录读取输入；不自行拉取浮动 CLI
  或其他组件 `main`；不引入新的网络协议。
- 建议环境变量（激活时固定名称并写入 evidence）：`MARQDO_BIN`、`CARGO_HOME`、
  `CARGO_TARGET_DIR`、`PREVIEW_TEST_OUT`。未知/缺失输入或制品身份不匹配直接失败（E15 的
  组件级等价物），不静默跳过。
- 步骤顺序：`cargo fmt --check` → `cargo clippy --locked` → `cargo build --locked` →
  单元/合同测试 → 真实 CLI+Design 集成 → 真实 `file://` 浏览器 → 安全负例 → 冷安装/
  `tool remove` → 确定性比较 → `package-tool.sh` 产物体检。
- 任一必需步骤非零或证据缺失则整体失败；stderr/stdout 保留真实命令与退出码；不修改
  tracked 文件，不把测试输出写入仓库根。
- 只在 `check`/`preview`/`handoff` 三条命令上验收；发现新命令需求先回到 ext-web 合同评审。

### 8.2 `scripts/package-tool.sh`（Tool bundle）

- `cargo build --locked --release`（不联网、不自动 `lock`/`install`），按 `tool.json`
  的 `entrypoint` 安装二进制到 `bin/`，把 `tool.json` 与固定资产放入 bundle；不写入
  未声明的额外入口。
- 校验清单：`schema == "marqdo.cli-tool"`、无版本成员、`command == "web"`、
  `requires.protocols` 只含实际能力、无 `compatibility`；与实际二进制路径一致。
- 输出 bundle 目录（目标 `dist/marqdo-web-preview/`）并打印二进制与 `tool.json` 的
  SHA-256；产物可被离线 `tool install` 使用。构建可重复，记录 SOURCE_DATE_EPOCH/toolchain
  等影响输出的输入。
- 不从源码树外部复制未跟踪文件；不把 `target/`、测试 artifact、凭证或绝对路径写入 bundle。

## 9. 证据与发布

每份组件证据至少包含：仓库与提交 SHA；Design 依赖版本/提交与制品摘要；CLI 版本与
SHA-256、平台；工具链与浏览器版本；真实命令与退出码；fixture 与制品摘要；测试范围与
结果；未验证项。组件可独立 SemVer 发布，但独立版本不代表维护多套现行协议；预稳定期
破坏性变更必须与 Design/Ext-Web 同候选联调。领域与根发布只采用绑定候选 SHA 的真实证据，
FAIL/UNVERIFIED 阻止对应阶段验收。

## 10. 变更、工单与晋升

- 本仓库缺陷（手机溢出、实例串扰、键盘/焦点、XSS、CSP、资产、路径、制品泄漏）在本仓库
  开工单并修复；Design 缺陷在 `marqdo-web-design` 修复；CLI 公共协议缺陷在 CLI 修复；
  作者面语义冲突在 `marqdo-ext-web` 走 ADR。不在本仓库为他人合同加 workaround。
- 工单按生态 §12.2 模板记录：责任组件、类型、影响消费者、可复现候选（根/领域/组件 SHA、
  CLI/Design 制品摘要与平台）、最小 fixture/命令/实际结果、预期与合同链接、修复范围、
  验收（正例/负例/回归/安全性能）与证据。
- 晋升顺序：组件提交 C2 → 组件 CI；领域 PR 更新 `marqdo-ext-web` 子 gitlink 至 C2 并通过
  领域 CI（B2）；根 PR 更新领域 gitlink 至 B2 并通过受影响组合验收（A2）。失败停在对应层。
- 文档与实现同时更新；合同语义变更新旧作者面一次切换，不保留旧表头/旧命令兼容探测。

## 11. 未验证事项（当前 `planned` 状态）

以下均为 `UNVERIFIED`，不得在文档、工单或发布说明中写成已通过：

- 无任何实现代码、Cargo 构建、`tool.json`、CI 入口或发布制品。
- 未在真实 RC.4 CLI 上以 Design 候选 API 跑通 `load`/`handoff`；Design 公开 API 仍为
  provisional，字段可能调整。
- 未在真实 Chromium 打开实际 `file://` 制品；W15–W20、W31 未执行。
- 未执行 W21–W25 恶意 fixture；CSP 在 `file://` 下的具体指令效果（尤其 `img-src`）需真实
  浏览器确认，本文给出的策略是目标基线。
- 未执行 `tool install`/分发/`tool remove` 冷安装（W27），未核对 CLI 二进制不变。
- 未测量确定性双构建、性能/资源阈值与浏览器版本矩阵；未固定 ARM/macOS 支持。
- 远端仓库已创建并推送初始开发文档；领域 `components.toml` 已登记为 planned，开发工单已建立。gitlink、独立 CI 流水线、`scripts/` 入口与任何实现仍不存在，属于激活前置。
