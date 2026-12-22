# marqdo-web-preview

`marqdo-web-preview` 是 Marqdo Web 原型设计领域中的**预览组件**：它消费
`marqdo-web-design` 已经解释好的设计模型，生成不依赖服务器、可用本地浏览器直接打开的
离线 HTML 原型，并以 `web` 命令注册为生态中唯一的 Web Tool 入口。

- **状态：`active`**。已实现独立 executable、`tool.json`、离线预览与 `scripts/ci.sh`；
  `tool.json` 实体、`scripts/ci.sh`、CI 流水线或发布制品，也没有接入领域仓库
  `marqdo-ext-web` 的子 gitlink。本文中“将/目标”描述的是接入后必须满足的合同，不是
  已实现能力，也不是已验收结果。
- **唯一 Web 作者合同**：[`marqdo-ext-web` / docs/WEB-DESIGN.md](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/WEB-DESIGN.md)
  定义 `.mq.md` 设计文档如何表达内容、递归组件、输入/事件、场景、依赖与验收。本仓库
  不维护第二份作者面规范，也不复制其正文。
- **领域治理与组合**：[marqdo-ext-web](https://github.com/cflmy/marqdo-ext/tree/main/domains/web)
  （领域聚合仓库，只做治理、合同、示例和组合验收，不含生产实现）。
- **上游实现**：[marqdo-web-design](https://github.com/cflmy/marqdo-ext/tree/main/web-design)
  （唯一设计解释实现，Rust library；本仓库通过其公开 API 消费设计模型）。
- **仓库远端**：`https://github.com/cflmy/marqdo-ext/tree/main/web-preview`。远端已创建并推送
  实现/证据；领域 `components.toml` 已登记为 active 并固定 gitlink；真实浏览器/资产等
  剩余验收项在组件工单跟踪，不得把未验证项写成 PASS。

## 职责与禁止

下图是接入后的稳定边界，来自 Web 领域规范 §6.2、§10、§11；未列出的事项默认不属于
本仓库。

| 本仓库负责（接入后） | 本仓库禁止 |
| --- | --- |
| `web` 命令的三条子命令 `check` / `preview` / `handoff` 的参数校验、宿主交互、退出码与摘要输出 | 自行解析或解释 `组件`/`场景`/`交互` 等设计表格；另造一套设计解释规则 |
| 把 Design 返回的递归模型安全投影为静态 HTML，使用固定 HTML shell 与固定 CSS/JS | 执行源文档、`@exec`、任意脚本或把原型当通用程序运行 |
| 通用 Grid 的递归布局、固定 light/dark 主题、有限场景切换、实例重置 | 新增任务/页面/业务专用 renderer 分支，或把业务逻辑写入 host.js |
| 离线制品导出：本地 raster 资产校验、CSP、staging 原子发布 | 启动本地服务、部署、生成生产项目源码或要求开发服务器 |
| `web` Tool bundle：`tool.json` + 二进制入口 + 固定资产，按现行 `marqdo tool` 协议分发 | 复制 Markdown/语言解析器、复制 CLI 私有 crate、依赖 `../design` 永久路径 |
| 真实 `file://` 浏览器验收：响应式、键盘/焦点、实例隔离、XSS 与离线安全 | 真实登录、支付、数据库写入、网络业务、真实表单提交 |
| 生成可复现的构建摘要与证据数据（版本、来源、制品摘要、未验证项） | 伪造 PASS、CI 徽章、版本号、`entry`、`tool.json` 实体或 gitlink |

## 唯一入口与三条子命令

`web` 是 Web 领域唯一的 Tool 命令；三条子命令是唯一作者入口，不新增
`web serve`、`web deploy`、`web agent`、`web generate-react` 等命令。下表的语义与退出码
是接入后的合同（Web 领域规范 §10.1），当前均未实现。

| 命令 | 语义 | 退出码 |
| --- | --- | --- |
| `marqdo web --version` / `-V` | 输出当前锁定版本（`marqdo-web-preview <semver>`） | 0 |
| `marqdo web check ENTRY --unit ANCHOR [--root DIR] [--semantic-audit] [--query SPEC]... [--extractor ID] [--fail-on-loss] [--format text\|json] [--verify-artifact FILE] [--timing]` | 静态检查并输出摘要与诊断；可选执行 6 类提取器语义可恢复性审计或制品漂移校验；不执行文档 | 0 成功；1 设计/校验/语义损失/漂移失败；2 参数/环境/工具协议/IO 失败 |
| `marqdo web preview ENTRY --unit ANCHOR [--root DIR] --out DIR [--theme light\|dark] [--emit-semantic] [--query SPEC]... [--max-bytes N] [--ablate FLAG]...` | 生成离线 `index.html`（语义化 `<table>`/`data-*`/Microdata）；可选同批产出 `semantic.md` 与 `semantic.json`；不启动服务 | 同上 |
| `marqdo web handoff ENTRY --unit ANCHOR [--root DIR] --out FILE [--semantic-format handoff\|markdown\|json\|json-ld\|flat-json\|benchmark-json] [--query SPEC]... [--max-bytes N] [--ablate FLAG]... [--noise-level 0\|1\|2]` | 生成 Markdown 设计交付（默认）、强基线投影、语义保留投影或 E1 配对实验包；不生成生产代码 | 同上 |

约定：

- stderr 输出诊断，stdout 输出摘要；首版不新增公共 JSON 命令结果协议。
- `ENTRY`、`--unit`、`--root` 原样交给 Design 的加载配置；Preview 不扫描项目寻找页面、
  不用文件名猜测设计目标、不解释 `ENTRY` 之外的文档。
- 预览输出目录默认必须不存在；交付输出文件默认不得覆盖。失败不产生新的“成功制品”，
  也不删除用户既有目录。

## 消费边界：只消费 Design API

Preview 与 Design 的依赖是**真实发布依赖**，不是父目录约定：

- `marqdo-web-design` 使用精确发布 crate 版本或明确 Git revision，由 `Cargo.lock`
  固定真实依赖身份；最终发布组合不得把 CI 测试 override 伪装成发布依赖。
- 独立 clone/build；不通过 `../design` 路径依赖，不直接依赖 CLI 的私有 Rust crate
  （parser、AST、loader），不重新实现 anchor、`UnitId.path`、`source_digest` 的算法。
- 设计解释、链接遍历、`not_loaded` 处理、诊断代码、Handoff Markdown 内容全部属于
  Design；Preview 只做渲染、导出与宿主接线。若模型缺字段，先向 Design 开工单或在
  `marqdo-ext-web` 走合同 ADR，不在本仓库复制解释器兜底。

## 安全不变量（摘要）

详细执行合同见 [docs/SECURITY.md](docs/SECURITY.md)，对应验收 W21–W25：

- 原文 HTML 只以文本/占位显示；无 `eval`/`Function`/`innerHTML`/`srcdoc`/`on*` 属性、
  无任意脚本资源；内容与脚本数据按上下文转义，恶意 fixture 必须真实不执行。
- 链接 allowlist：只允许制品内锚点或用户显式触发的 `http`/`https`；拒绝
  `javascript:`/`data:`/`file:` 等协议，绝不自动发起网络请求。
- 图片只允许明确展示的项目内普通 raster（PNG/JPEG/WebP/GIF），经路径、大小、魔数
  校验后复制；远端图片只显示文本占位；SVG/HTML 作为代码或参考，不内联执行。
- 离线制品默认 CSP `default-src 'none'`、`connect-src 'none'`，必要固定脚本/样式使用
  hash，禁止表单提交与嵌入；以真实浏览器行为验收，不只检查字符串。
- 固定 `--root`、一次解码、canonical 检查，拒绝路径逃逸、符号链接和特殊文件；资产、
  输出与静态调用均受大小/时限约束，超限确定失败。
- 制品不包含未选择的私密模块、完整 Analysis、本地绝对路径、凭证或环境值；Tool 以
  当前 OS 用户权限运行，不是 CLI sandbox，不调用文档、插件、进程业务。

## 目标构建与安装（未实现）

下列命令是激活后的目标形态，当前不可执行，也不得在文档或 CI 中被当作已通过：

```sh
# 目标：独立构建
cargo build --locked --release
./scripts/package-tool.sh        # 目标入口：产出 dist/marqdo-web-preview/{tool.json,bin/...}

# 目标：冷安装为 marqdo web（不改变 CLI 二进制）
MARQDO_BIN=/absolute/path/to/frozen/marqdo
"$MARQDO_BIN" tool install "$(pwd)/dist/marqdo-web-preview/tool.json"
"$MARQDO_BIN" web check ENTRY --unit ANCHOR --root DIR
"$MARQDO_BIN" web preview ENTRY --unit ANCHOR --out out/
"$MARQDO_BIN" tool remove web
```

`tool.json` 的合同示例只写在 [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) 中，作为目标清单
（`requires.protocols`：`marqdo.analysis` 的 `document_ast`/`function_signature`；不声明 Observation 或版本成员）。本仓库
当前不提交 `tool.json`，版本号 `0.1.0` 是规范建议值，不代表已发布。

## 文档

- [开发指南](docs/DEVELOPMENT.md)：计划目录与 crate 结构、`tool.json` 示例、三条子命令的
  宿主职责、Design API 消费、真实浏览器与冷安装测试、制品确定性与 evidence、
  `scripts/ci.sh` 与 `scripts/package-tool.sh` 的激活要求。
- [安全边界执行合同](docs/SECURITY.md)：转义与注入负例、link allowlist、raster 资产、
  CSP、路径/大小限制、原子 staging、隐私与 W21–W25 验收映射。
- [维护指引](AGENTS.md)：在本仓库工作的维护者与 AI Coding Agent 的责任、禁止事项、
  变更与工单流程。
- 作者面与领域组合：[`WEB-DESIGN.md`](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/WEB-DESIGN.md) ·
  [领域开发指南](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/DEVELOPMENT.md)
- 生态台账：[docs/MIGRATION.md](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md) ·
  架构：[docs/ARCHITECTURE.md](https://github.com/cflmy/marqdo/blob/main/docs/ARCHITECTURE.md)

## 验收与证据状态

本仓库没有任何 `PASS`。接入后需在真实 CLI 制品、真实 Design 制品和真实 Chromium 上
执行 Web 领域验收矩阵（规范 §15.3）中与 Preview 相关的项目，至少覆盖：W12（重复实例状态
隔离）、W15–W20（真实 `file://`、390px、主题、场景切换、键盘/焦点）、W21–W25（XSS、
无网络、raster 资产、隐私、零执行 sentinel）、W26–W28（失败无伪制品、Tool 冷安装、
确定性）、W29–W31（单组件切片、依赖报告、三个示例共用同一 renderer）、W34–W36
（原型诚实性、独立构建、三条命令与文档一致）。在给出绑定候选 SHA 与制品摘要的真实证据
前，这些项目一律记为 `UNVERIFIED`，不得以测试不存在掩盖缺失。

## 责任与工单路由

发现缺陷先固定根/领域/组件 SHA、CLI 与 Design 制品摘要及最小复现，找第一个违反公开合同的
所有者，不在本仓库为他人合同写 workaround。典型路由：手机布局溢出、场景实例串扰、XSS、
CSP、资产校验归本仓库；表头未识别、Link 精确绑定、`not_loaded` 处理归 `marqdo-web-design`；
Analysis 字段或 resolver 公共合同缺陷归 CLI；作者面语义冲突或新增通用能力由
`marqdo-ext-web` 走 ADR 并配对 Design/Preview 候选。工单模板与状态流以 Web 领域规范
§12.2 与领域开发指南为准。

## 实现进展（WEB-02 首个候选）

- 独立 executable + `tool.json`，注册唯一 `marqdo web` 命令；消费固定 git revision 的 `marqdo-web-design` 公开 API（`Cargo.lock` 锁定），不复制 Markdown/设计解析。
- `web check|preview|handoff`：check 输出模型摘要；preview 生成离线单文件 HTML（CSP、原型标识、场景面板、模拟按钮、重置、构建摘要）；handoff 原子写 Markdown 交付。
- 输出目录/文件默认不覆盖；staging→rename 原子发布；拒绝符号链接目标；退出码 0/1/2 与 stderr 诊断。
- `scripts/ci.sh` 用真实 CLI 安装/运行/卸载 `web` Tool 并验证 CLI 二进制不变。
- 未完成：真实浏览器行为与 responsive 验收、图片/本地 raster 资产、完整安全负例矩阵、超时/预算边界、WEB-05 冷安装。证据见 docs/evidence/WEB-02-preview-candidate.md。
