# Web 语义可恢复性工程规范

> 状态：**现行工程规范（配对候选）**。决策依据见 [ADR-0001-semantic-recoverability.md](ADR-0001-semantic-recoverability.md)，唯一作者合同见 [WEB-DESIGN.md](WEB-DESIGN.md)，诊断原则见 [可操作诊断第一原则](../../../../docs/DIAGNOSTICS-PRINCIPLE.md)。
>
> 责任划分：`marqdo-web-design` 是语义提取、反事实检测、成本约束投影与序列化（Markdown/JSON）的唯一实现；`marqdo-web-preview` 只负责宿主 CLI 接线、离线安全 HTML 语义化渲染与制品导出，不得复制解释逻辑。外部真实网页 E0–E4 基准尚未执行，状态为 `UNVERIFIED`。

## 1. 数据模型

所有结构均由 `marqdo-web-design` 仅依赖 CLI 公开无版本 `marqdo.analysis`（AST 节点与 UTF-8 byte span）确定性构造，不引入新的 Markdown 解析器，不新增外部 crate 依赖。

### 1.1 结构化表格投影（`document` 模块）

| 类型 | 字段 | 说明 |
| --- | --- | --- |
| `ContentCell` | `text: String`, `span: (usize, usize)` | 表格单元格原始文本（按 AST `span` 读取）与字节范围 |
| `ContentTable` | `headers: Vec<String>`, `rows: Vec<Vec<ContentCell>>`, `span: (usize, usize)` | 仅当表头非空、至少 1 行数据、每行列数与表头一致时构造 |
| `ContentBlock.table` | `Option<ContentTable>` | 当 `kind == "table"` 且结构规整时为 `Some`，否则为 `None`；原 `text` 字段保留不变 |

### 1.2 语义图与来源追踪（`semantic` 模块）

| 类型 | 核心字段 | 说明 |
| --- | --- | --- |
| `ProvenanceRef` | `path`, `module_id`, `unit_id`, `anchor`, `source_digest`, `span` | 精确绑定源文稿相对路径、单元身份、摘要与 UTF-8 字节范围 |
| `SemanticField` | `name`, `value`, `span` | 单条记录内的列名-值绑定 |
| `SemanticRecord` | `record_key`, `row_index`, `fields` | 表格单行记录，默认以第 0 列取值作为 `record_key` |
| `SemanticEntity` | `id`, `name`, `component_key`, `instance_ids`, `scenario_state`, `key_column`, `columns`, `records`, `provenance` | 来自组件 `内容` 或场景内容单元中的规整 GFM 表 |
| `SemanticScenarioState` | `state`, `initial`, `content_anchor`, `entity_ids` | 叶子组件的有限状态场景及关联实体 |
| `SemanticComponent` | `key`, `instances`, `provenance`, `slots`, `inputs`, `events`, `dependencies`, `scenarios`, `transitions`, `entity_ids` | 组件定义及实例映射、布局与交互关系 |
| `UnverifiableRegion` | `component_key`, `scenario_state`, `kind`, `reason`, `preview_excerpt`, `provenance` | `RawHtml`、`CodeFence`、`UnstructuredProse` 诚实标记区域（摘要按 Unicode 字符截断，最多 80 字符） |
| `SemanticGraph` | `schema`, `design_id`, `root`, `components`, `entities`, `unverifiable_regions` | 完整结构化语义图（`schema = "marqdo.web.semantic-graph"`，无协议版本号） |

实体命名规则：在 `内容` 或场景内容块序列中，跟踪最近出现的 `heading` 块作为实体名称依据（去除前导 `#` 与空白）；若此前无标题，则回退为 `<anchor>.table_<n>`（从 1 计数）。

## 2. 确定性查询规范（`--query`）

### 2.1 查询语法

每条 `--query SPEC` 必须严格匹配以下五种语法之一：

| 语法 | 语义 | 示例 |
| --- | --- | --- |
| `lookup:<entity>:<key_col>=<key_val>:<target_col>` | 查指定实体中键列匹配记录的目标列值 | `lookup:规格价格卡:规格=256GB:价格` |
| `min:<entity>:<target_col>:where:<filter_col>=<filter_val>` | 在满足过滤条件的记录中取目标数值列最小值 | `min:规格价格卡:价格:where:库存=有货` |
| `max:<entity>:<target_col>:where:<filter_col>=<filter_val>` | 在满足过滤条件的记录中取目标数值列最大值 | `max:规格价格卡:价格:where:库存=有货` |
| `count:<entity>:where:<filter_col>=<filter_val>` | 统计满足过滤条件的记录数量 | `count:规格价格卡:where:库存=有货` |
| `scenario:<component_or_anchor>` | 查询组件当前激活的场景状态 | `scenario:购买状态栏` |

`<entity>` 与 `<component_or_anchor>` 支持精确 ID、展示名称或 `#anchor` 后缀唯一匹配；若不存在或歧义，返回稳定错误码 `web.semantic.query_invalid` 并列出可用候选。

### 2.2 自动派生默认查询

未提供 `--query` 时，由 `derive_default_queries(&SemanticGraph)` 确定性派生：

- 对每个记录数 ≥ 2 且列数 ≥ 2 的 `SemanticEntity`：
  1. 派生 1 条 `EntityFieldLookup`（首条记录的键列与最后一列）；
  2. 自动识别数值列（所有行可按 `¥`/`$`/千分位逗号/整数/小数解析，且至少 2 个不同取值）与状态/类别列（非键列、非数值列，或常见状态/布尔取值，且至少 2 个不同取值）。二者同时存在时，优先选择使过滤后最小值与全局最小值不同的类别值，派生 `FilteredMin` 与 `FilteredCount`。
- 对每个场景数 ≥ 2 的 `SemanticComponent`：派生 1 条 `ActiveScenarioState`。

## 3. 五类对照提取器与反事实状态对

### 3.1 反事实状态对 $(s_1, s_2)$ 构造

对每条待审查询 $Q$，构造最小反事实状态对使 $Q(s_1) \neq Q(s_2)$：

- `FilteredMin` / `FilteredMax` / `FilteredCount`：优先交换两行不同 `filter_col` 的取值（保持整表文本 token 多重集完全不变，仅改变字段归属），否则翻转其中一行过滤值。
- `EntityFieldLookup`：交换目标行与另一行具有不同 `target_col` 值的取值（保持文本 token 多重集不变，精确检测行-列绑定）。
- `ActiveScenarioState`：将组件当前激活场景从初始状态切换到另一可达状态。

### 3.2 五类对照提取器

| 提取器 ID | 模拟的消费/转换行为 | 典型语义损失 |
| --- | --- | --- |
| `column_flattened` | 按列分组并排序输出扁平文本，丢弃行绑定 | 交换行字段值后 $E(R(s_1)) = E(R(s_2))$ |
| `css_stripped` | 剥离以视觉/图标/CSS 类编码的状态列（如库存/可用性/done/status）与场景 `.hidden` 差异 | 状态或库存变化在提取结果中消失 |
| `naive_html_strip` | 在渲染后的非表格卡片/多面板 HTML 上执行确定性去标签与空白合并 | 字段归属丢失；多状态场景同时存在于 DOM 中导致不可区分 |
| `html_to_markdown` | 在渲染后的 HTML 上执行确定性表格转 Markdown 与去标签提取（忽略 `.hidden`） | 保留规整 `<table>` 关联，但多状态场景切换仍可能不可区分 |
| `semantic_dom` | 解析带有 `data-entity`/`data-record-key`/`data-field` 与 Microdata 的 HTML 及唯一激活场景面板 | 保留结构化归属与当前状态，对受支持查询实现可恢复 |
| `preserved_projection` | 直接消费解释器输出的 `SemanticGraph` / `SemanticProjection` | 0 不可恢复碰撞（显式 `unverifiable` 区域除外） |

## 4. 可操作诊断契约

遵守 [可操作诊断第一原则](../../../../docs/DIAGNOSTICS-PRINCIPLE.md)：每条诊断回答五个问题（发生了什么、为什么、在哪里、现在怎么办、能否重试），不隐藏失败，建议不构成自动授权。

| 错误码 | 触发条件 | 适用性分级 | 下一步指引 |
| --- | --- | --- | --- |
| `web.semantic.unrecoverable_state` | $E(R(s_1)) = E(R(s_2)) \land Q(s_1) \neq Q(s_2)$ | `exact` | 改用 `semantic_dom`（离线 `marqdo web preview`）或 `preserved_projection`（`--emit-semantic` / `--semantic-format`） |
| `web.semantic.association_lost` | 关键文本仍存在但行-列/记录-字段关联被扁平化破坏 | `exact` | 保留表格结构与 `data-record-key` / `data-field` 绑定 |
| `web.semantic.fact_missing` | 关键状态/属性列在视觉或提取阶段被剥离 | `likely` | 将视觉状态显式表达为文本字段而非仅依赖图标/CSS 类 |
| `web.semantic.unverifiable_region` | 发现 raw HTML、代码围栏或自由散文区域 | `unknown` | 将需可验证的业务事实迁入规整 GFM 表或显式 `场景` 表 |
| `web.semantic.budget_exceeded` | 保留声明查询必需事实后的最小投影字节数超过 `--max-bytes` | `exact` | 增大 `--max-bytes` 至建议最小值，或缩小 `--query` 集合；禁止静默截断 |
| `web.semantic.query_invalid` | 查询语法非法、实体/列/组件不存在或存在歧义 | `ambiguous` / `exact` | 按诊断列出的可用实体/列/组件候选修正 `--query` |

`RecoverabilityReport` 中的每条 `SemanticLossFinding` 均携带 `code`、`kind`、`extractor`、`query`、`resource`、`changed_fact`、`answer_before`、`answer_after`、`html_rendering_changed`、`extracted_changed`、`lost_information`、`provenance`、`applicability` 与 `guidance`。

## 5. 任务范围投影与成本约束

`project_semantics(design, scope)` 支持两种模式：

- `full`（未指定 `--query`）：保留全部组件与实体；`scope_completeness = "full_structured_model_excluding_unverifiable"`。
- `task_scoped`（显式指定 `--query`）：仅保留被查询引用的实体及其必需列（`key_column` + 查询涉及的 `target_column`/`filter_column`）与关联组件；`scope_completeness = "bounded_to_declared_queries"`。

成本度量 `CostMetrics` 包含：`source_bytes`、`source_lines`、`extra_semantic_declarations`（恒为 `0`）、`full_bytes`、`projected_bytes`、`byte_reduction_percent`、`estimated_full_tokens`、`estimated_projected_tokens`（确定性估算：`ceil(chars / 4)`）、`semantic_json_bytes`、`json_ld_bytes`、`flat_json_bytes`、`html_bytes`、`retained_facts`、`pruned_facts`、`budget_bytes`、`budget_satisfied`。裁剪完成后必须在投影结果上复验每条 $Q \in \mathcal{Q}$ 的区分性并写入 `recoverability_verified`。

### 5.1 论文实验支持（E1 / E2 / E3 / E4）

- **E1 因果控制变量实验包（`benchmark-json`）**：`export_experiment_bundle` 与 `--semantic-format benchmark-json [--noise-level 0|1|2]` 从同一源文稿确定性生成 ground truth（$Q(s_1)$、$Q(s_2)$ 及 `changed_fact`）与配对变体：`A`（完整事实+关联）、`B`（保持 token 多重集、剥离行-列关联）、`C`（完整事实+关联+受控冗余噪声）、`D_json`/`D_flat_json`/`D_json_ld`/`D_semantic_html`（不同格式完整语义）。
- **E2 强基线对照**：同源确定性导出 Schema.org 风格 `json-ld`（`semantic_json_ld`）、扁平记录数组 `flat-json`（`semantic_flat_json`）以及含 Microdata（`itemscope`/`itemtype`/`itemprop`）与 `data-*` 的离线语义化 HTML。
- **E3 评测指标、消融与制品漂移检测**：`RecoverabilityReport` 携带 `metrics: AuditMetrics` 与 `counterfactual_pairs`（每对 $(s_1, s_2)$ 在 6 类提取器上的布尔可恢复矩阵）。`--ablate provenance|entity_binding|scoping|unverifiable_markers` 支持独立消融；`--verify-artifact FILE` 检验既有 `semantic.json` 或 `index.html` 是否过期（`web.semantic.artifact_stale`）或缺失实体/记录/字段（`web.semantic.fact_missing`）。
- **E4 工程与时间代价**：`marqdo web check --timing` 将 `load`/`audit`/`verify` 微秒耗时仅写入 stderr，**不污染**确定性输出文件；`marqdo web --version` 输出锁定版本（`marqdo-web-preview <semver>`）。

## 6. 三条既有命令的可选参数与退出码

保留 `marqdo web check|preview|handoff` 三条唯一作者入口，不新增子命令：

| 命令 | 新增可选参数 | 行为与退出码 |
| --- | --- | --- |
| `marqdo web check` | `--semantic-audit`、`--query SPEC`（可重复）、`--extractor <all\|column_flattened\|css_stripped\|naive_html_strip\|html_to_markdown\|semantic_dom\|preserved_projection>`、`--fail-on-loss`、`--format <text\|json>`、`--verify-artifact FILE`、`--timing` | 若 `preserved_projection` 或 `semantic_dom` 出现不可恢复损失，或指定 `--fail-on-loss` 且所选提取器存在不可恢复损失，或 `--verify-artifact` 检出过期/缺失事实，返回退出码 `1`；否则输出报告并返回 `0`。非法参数返回 `2`；非法查询返回 `1`。 |
| `marqdo web preview` | `--emit-semantic`、`--query SPEC`（可重复）、`--max-bytes <N>`、`--ablate <flag>`（可重复） | 渲染语义化 HTML `<table>`（含 `data-entity`/`data-record-key`/`data-field` 与 Microdata）；启用 `--emit-semantic` 时在同一 staging 目录写出 `semantic.md` 与 `semantic.json` 后原子 `rename` 发布。超预算或非法查询返回 `1`。 |
| `marqdo web handoff` | `--semantic-format <handoff\|markdown\|json\|json-ld\|flat-json\|benchmark-json>`、`--query SPEC`（可重复）、`--max-bytes <N>`、`--ablate <flag>`（可重复）、`--noise-level <0\|1\|2>` | 默认 `handoff` 完全保持既有行为；其余格式输出语义保留投影、强基线或 E1 配对实验包。超预算或非法查询返回 `1`。 |
| `marqdo web --version` / `-V` | 无 | 输出 `marqdo-web-preview <semver>` 并退出 `0`，用于实验环境版本锁定。 |

## 7. 离线安全与隐私不变量

严格继承 `extensions/web-preview/docs/SECURITY.md`：

- 语义化表格 HTML 渲染与所有 `data-*` 属性均经 `hex_escape` 上下文转义，raw HTML 仍只作 inert 占位。
- 仅在固定 `CSS` 中增加响应式表格样式，继续精确计算 CSP `style-src 'sha256-...'` 与 `script-src 'sha256-...'`，维持 `default-src 'none'` 与 `connect-src 'none'`。
- 不执行文档 `@exec`、不联网、不泄漏本地绝对路径或完整 Analysis；输出文件/目录默认不覆盖，经 staging→rename 原子发布。
