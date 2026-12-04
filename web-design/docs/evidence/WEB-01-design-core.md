# WEB-01 Design 核心候选证据（布局 / 源身份 / 诊断）

日期：2026-11-27。责任仓：`marqdo-web-design`；工单：[marqdo-web-design#1](https://github.com/cflmy/marqdo-ext/issues)（WEB-01）；父工单：根 [marqdo#6](https://github.com/cflmy/marqdo/issues)。

本文件记录 WEB-01 的**核心候选**：Analysis 3 摄入、精确组件引用、递归布局、稳定诊断与源身份。场景/输入/事件/依赖与更完整 handoff 仍属 WEB-01/WEB-03 后续，未在本证据中声明完成。

## 输入身份

| 对象 | 身份 |
| --- | --- |
| CLI | 由根固定 `cli/deadf6e` 构建的 `marqdo 3.0.0-rc.4`，SHA-256 `sha256:6ede3b9e8bcfad3942573e68b5f54b2c5bc2866b37d102f63acd49a55cb212db` |
| 根组合 | `cflmy/marqdo@d4ccb77` |
| 合同 | `marqdo-ext-web` 的 `docs/WEB-DESIGN.md`（只读引用，不复制） |
| 平台 | Linux x86_64（本机验证） |

## 执行

```sh
MARQDO_BIN=<verified marqdo> scripts/ci.sh
# = cargo fmt --check; cargo clippy --all-targets --locked -D warnings; cargo test --locked
```

测试直接启动真实 CLI `check --emit` 生成 Analysis 3（无 mock），临时工程由测试写入。

## 已验证（8 个真实 CLI 契约测试）

- 正例：递归 `组件` 布局（index → nav → leaf、workspace 内容组件）、定义复用但实例独立（`root`/`root/left`/`root/right`）、内容-only 组件、宽度 `auto`/`1fr..12fr`/`120px..1200px`。
- 源身份：每个参与模块的 root-relative path、module id、`source_digest`、Unit path/anchor/UTF-8 span；两次加载的 handoff 逐字节一致。
- 负例（稳定诊断码）：缺失/歧义 anchor、H2 非 Knowledge（Exec）、带 `#` 的 unit、表头/列数/非 Link 单元格/非法宽度/重复 slot/行号不连续、目标越界（Analysis 无可用 candidate）、目标 anchor 缺失、包含环、模块/深度/源字节上限、CLI 缺失、ENTRY 越出 root、ENTRY 不存在。
- 引擎失败与作者合同错误区分（`LoadError::Engine`/`Design`），宿主据此映射退出码 2/1；失败不产生部分模型。
- 不使用 `../design` 路径依赖，不复制 Markdown/语言解析器；只消费 Analysis 公开字段。

## 补充候选：保留合同表格（输入/事件/场景/交互/依赖/验收）

同一候选后续提交实现了 WEB-DESIGN §3.2/§5 的保留 H3 合同：

- `输入`（名称/类型/说明）、`事件`（名称/数据/说明）：纯文本单元格、名称非空且组件内唯一；链接被拒绝。
- `场景`（状态/内容/初始）：ASCII slug 状态、组件内唯一、恰好一个 initial；内容单元格必须且只能含一个 Link，指向 Knowledge 单元（拒绝 Exec/设计组件声明）；只允许叶子组件；数量上限 32。
- `交互`（当前/事件/下一状态）：状态必须存在、事件标签非空且同一当前状态唯一、每个状态从初始状态可达；多状态必须有交互；无场景不得有交互；转移上限 128。
- `依赖`（组件/原因）：必须指向已加载设计组件、原因非空；跨组件设计依赖环确定性报错（报告协调需求，不宣称可并行）。
- `验收`：直接 H3 内容必须非空，作为交付文本保留，不自动解释为测试。
- 资源上限与合同建议对齐：文档 100 / 定义 200 / 实例 1000 / 深度 12 / 每行槽 12 / 场景 32 / 转移 128 / 单文件 1 MiB / 总输入 16 MiB；handoff 增加 inputs/events/scenarios/transitions/dependencies/acceptance。
- 测试增至 14 个真实 CLI 契约用例，覆盖上述正例与主要负例（重复 input/event、非法状态、非叶子场景、场景内容指向组件、不可达状态、缺交互、依赖未知/环、空验收、每行槽上限、单文件上限）。

## 补充候选 3：显式 --root 内的 outside_scope 链接

WEB-00 探测发现一个真实边界：CLI 的最近项目根由 entry 父目录决定，组件引用 `../shared/x.mq.md` 时 Analysis 会标 `outside_scope` 且不提供 `candidate_path`，即使目标在设计命令的显式 `--root` 内。Design 的处理（不调用私有 loader、不搜索文件）：

- 仅当 reference `state == outside_scope` 且 URL 是不含 scheme、不以 `/` 开头的相对路径时，用公开 URL 的路径部分相对**来源模块目录**解析；
- 解析结果必须 canonicalize 到显式 `--root` 内，否则 `web.link.outside_root`；
- 精确 anchor 仍由目标模块 Analysis 的 anchors 验证；
- 该规则支撑合同 §2 的 `--root` 设计范围；未发现 CLI 私有字段需求，记录为 Design 解释规则（后续若 CLI Analysis 提供显式 root-relative candidate 可简化）。

## 补充候选 2：内容投影、并发一致性与安全边界

- **内容投影**：`ContentBlock`/`ContentLink` 只从 Analysis AST 的结构节点与源码 byte span 投影；raw HTML 一律成为 `[raw HTML as inert text]` 占位，绝不当活动 HTML；组件 `内容` 场景内容均带 block/link span，Preview 不需要自行解析 Markdown。
- **并发/陈旧一致性**：一次 `load` 完成所有模块构建后，对参与的每个模块重新 `check --emit` 并比较 `source_digest`；中途变化返回 Engine `web.engine.stale`（退出码 2），不产生部分成功模型。
- **安全负例**：symlink 指向 root 外 → `web.link.outside_root`；绝对路径 `/tmp/...` 链接被拒（candidate/absolute）；`%2e%2e` 编码穿越不会解码为父目录，按不可解析 candidate 拒绝；raw HTML 负例以占位处理。
- 测试增至 18 个真实 CLI 契约用例（新增内容投影、raw HTML 占位、symlink/绝对/双重编码、伪造 CLI 输出导致过期检测）。

## 未实现 / 未验证（不隐藏）

- 场景内容目标的 Exec 子树负例（非组件声明）尚未单独覆盖；资源/输出/HTML 大小与完整 CSP 由 WEB-02 Preview 承担；
- handoff 当前为确定性组件树/来源摘要，WEB-03 的组件图、单组件切片与漂移标识未完成；
- 并发编辑一致性已做二次摘要复核；资源上限覆盖主要项，完整矩阵随 WEB-02 输出预算补齐；
- 未配置组件 CI 服务（`scripts/ci.sh` 为显式入口，需 CI 传入固定 CLI 制品）；领域/根接入（WEB-05）未开始。

因此 WEB-01 不关闭；后续在同一仓库按上述范围继续，不把本候选当作完整验收。
