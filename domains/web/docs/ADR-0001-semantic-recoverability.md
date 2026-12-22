# ADR-0001：Web 页面语义可恢复性的检测与保留机制

- 状态：**已采纳（用于 `web-design` / `web-preview` 配对候选实现）**；外部真实网页 E0–E4 实证基准状态：**`UNVERIFIED`**。
- 日期：2026-12-22
- 责任子域：`extensions/domains/web/`（逻辑子域，属于 `marqdo-ext` 领域聚合，不新建仓库、不新增 gitlink）。
- 关联规范：[WEB-DESIGN.md](WEB-DESIGN.md)、[SEMANTIC-RECOVERABILITY.md](SEMANTIC-RECOVERABILITY.md)、[DEVELOPMENT.md](DEVELOPMENT.md)。
- 研究工作标题：*What Gets Lost When AI Reads the Web? Detecting and Preserving Semantic Relationships in Web Representations*（当 AI 阅读 Web 时，究竟丢失了什么？Web 表示中语义关系的检测与保留）。

---

## 1. 背景与旧假设审查

早期方案假设：HTML 为人类设计 → AI 阅读 HTML 成本高 → Markdown 结构更好 → Marqdo 原生生成 Markdown → 因此 Marqdo 适合作为下一代 AI Web 基础设施。经过审稿人视角审查，该逻辑存在四处断裂：

| 旧假设 | 审稿人可能提出的质疑 | 判断 |
| --- | --- | --- |
| HTML 不适合 AI 阅读 | HTML 本身具有丰富的结构和语义信息 | 假设过强 |
| Markdown 更适合 AI 理解 | 转换可能丢失布局及交互信息 | 尚未普遍成立 |
| 原生生成优于事后转换 | 高质量转换器能否获得相同效果？ | 缺乏证据 |
| Marqdo 能够解决上述问题 | 普通 Web 框架也可以输出 Markdown 和 JSON | 缺乏独特机制（致命） |

本 ADR 明确放弃将「Markdown 比 HTML 节省 Token」或「Marqdo 同时生成 HTML 与 Markdown」作为独立研究创新；两者仅作为工程能力处理。任何新开发必须围绕可验证的机制问题展开，而不是先预设结论再包装技术方案。

## 2. 三层问题的严格区分

### 2.1 网页信息冗余问题（已较成熟）

导航、广告、样式、脚本与推荐内容等任务无关冗余确实存在，但正文提取、DOM 剪枝、Readability、HTML→Markdown、Accessibility Tree 及基于检索的上下文筛选已有大量成熟方案（包括网络基础设施级 HTML→Markdown 转换）。仅围绕冗余削减研究创新空间有限。

### 2.2 网页语义关系丢失问题（核心关注点）

考虑多规格商品网页：

| 规格 | 价格 | 库存 |
| --- | --- | --- |
| 128GB | ¥3999 | 缺货 |
| 256GB | ¥4499 | 有货 |
| 512GB | ¥5299 | 有货 |

业务问题：「目前可以买到的最低价是多少？」正确答案为 `4499`。

若某种提取方式将表格扁平为列序列：

```text
Available variants: 128GB 256GB 512GB
Prices: 3999 4499 5299
Availability: Out of stock In stock In stock
```

所有关键文本 token 仍存在，但行与字段之间的绑定关系丢失，需要重新推断；若库存状态仅通过图标或 CSS 类表达，提取结果甚至直接缺失可用性事实。现实依据包括 Google Merchant Center 将商品规格与价格范围列为结构化价格不匹配常见原因、Diffbot 指出自动提取常需额外规则处理商品变体，以及 WCXB（2026）基准中 13 个提取系统在文章页 F1 约 0.93 而在结构化网页上分布在 0.41–0.84。**注意**：这些证据只证明结构化网页提取困难，尚不足以单独证明语义关联丢失是智能体任务失败的主因；因果关系必须由 E1 独立验证（当前 `UNVERIFIED`）。

### 2.3 应用内部语义与外部可恢复语义的落差

Web 应用内部通常已有结构化数据模型（如 `{ "variant": "256GB", "price": 4499, "available": true }`），经模板、组件与业务逻辑渲染为面向人类的页面，再由智能体尝试从外部恢复原有结构。真正值得正式研究的问题是：**应用已经掌握的语义信息，在经过渲染和内容提取之后，究竟有多少能够被可靠恢复？** 一旦出现信息不可恢复，无论下游模型推理能力多强，都无法保证同时回答正确。

## 3. 现有方案与高风险相关工作边界

| 现有方案 | 已解决的问题 | 仍可能存在的局限 |
| --- | --- | --- |
| HTML 转 Markdown | 减少页面冗余 | 转换过程中可能丢失字段关联或交互状态 |
| DOM / Accessibility Tree | 保留页面结构及交互信息 | 页面结构与业务实体关系并不总是一致 |
| Schema.org / JSON-LD | 显式发布结构化语义 | 需持续保证结构化数据与实际页面一致 |
| RDFa / Microdata | 将机器可读语义嵌入 HTML | 需建立正确的语义标注与绑定 |
| REST / GraphQL | 直接访问应用数据 | 需要可用接口与调用知识 |
| MCP / WebMCP | 暴露智能体可调用能力 | 网站需额外提供对应工具和接口 |
| RAG | 按需获取相关内容 | 检索前已发生的信息丢失难以恢复 |

以下已有工作直接限定了本设计的创新边界：

1. **RDFa**：W3C 已实现同一份网页同时供人类与机器消费。
2. **Links — Language-integrated Provenance**：编程语言级类型系统与查询变换下的来源追踪已有先例。
3. **VOIX**：已研究通过 `<tool>` 与 `<context>` 等声明向智能体暴露操作与状态。
4. **NEXT-EVAL**：已比较 HTML 精简、层次化 JSON、扁平化 JSON 等表示在记录提取中的表现。
5. **WCXB**：已建立多类型网页内容提取基准。

因此，**以下 5 项均不得单独宣称为本工作或 Marqdo Web 扩展的核心创新**：

1. 为网页提供 Markdown 表示。
2. 为智能体提供结构化数据。
3. 同时生成人类和机器使用的页面。
4. 保留数据来源（provenance）。
5. 通过语言统一表达网页语义。

## 4. 形式化定义与机制架构决策

### 4.1 语义不可恢复的形式化定义（Semantic Recoverability）

设 $s$ 为应用状态，$R(s)$ 为应用在该状态下生成的网页表示，$E$ 为网页提取方式，$Q(s)$ 为某个业务问题的正确答案。若存在两个不同状态 $s_1, s_2$，满足：

$$E(R(s_1)) = E(R(s_2)) \quad \land \quad Q(s_1) \neq Q(s_2)$$

则对于给定的提取方式 $E$ 与问题 $Q$，该网页表示存在**语义不可恢复（Semantic Unrecoverability）**。该定义本身不包装为重大理论创新，但带来关键工程转变：**可以在不调用任何大模型的情况下，确定性地判定网页表示是否具备回答目标问题所必需的信息。**

### 4.2 机制 1：自动发现语义损失（无 LLM 反事实测试）

在限定的结构化模型（设计组件、GFM 表格实体、有限状态场景）与查询集合内：

1. 从源文档唯一解析结果提取结构化事实、字段绑定与来源锚点（Provenance）。
2. 对状态执行受控反事实扰动（例如交换两行非键列取值以保持文本 token 多重集不变，或切换场景激活状态），构造满足 $Q(s_1) \neq Q(s_2)$ 的状态对 $(s_1, s_2)$。
3. 对五类提取器（`column_flattened`、`css_stripped`、`naive_html_strip`、`semantic_dom`、`preserved_projection`）分别计算 $E(R(s_1))$ 与 $E(R(s_2))$。
4. 检查 $E(R(s_1)) = E(R(s_2))$ 的碰撞并定位丢失的渲染/转换步骤，输出遵循 [可操作诊断第一原则](../../../../docs/DIAGNOSTICS-PRINCIPLE.md) 的结构化诊断。

示例诊断形态（语义等价于实际实现）：

```text
Resource: components/variants.mq.md#规格价格卡
Changed fact: 规格价格卡[128GB].库存 (缺货 <-> 有货)
Business answer changed: 4499 -> 3999
HTML rendering: changed
Extracted representation: unchanged (css_stripped)
Lost information: availability/status field stripped from visual representation
```

### 4.3 机制 2：由解释器保留必要的语义关系与诚实边界

由唯一解释器 `marqdo-web-design` 基于 CLI 公开无版本 `marqdo.analysis` 的 AST 节点与 UTF-8 byte span 构造 `SemanticGraph`，保留：

- 组件边界、实例路径与递归包含关系；
- 表格实体边界、主键列、行记录与字段绑定；
- 有限场景状态、初始标记与状态转移；
- 每个组件、实体与字段的精确 `ProvenanceRef`（`path`、`module_id`、`unit_id`、`anchor`、`source_digest`、`span`）。

消费侧 `marqdo-web-preview` 据同一模型输出带有 `data-entity`、`data-record-key`、`data-field`、`data-definition` 的离线安全语义化 HTML `<table>`，以及同源的 Markdown / JSON 投影。对于无法静态验证的内容——包括 raw HTML、代码围栏（CSS/SVG/JS）与自由散文——**必须显式标记为 `unverifiable_regions`**，不得伪造语义保证或静默忽略。

### 4.4 机制 3：有成本约束的语义保留投影

全量输出原始结构化数据会增加冗余与传输成本。对于显式声明的任务查询集合 $\mathcal{Q}$，在预算约束下寻求最小成本投影 $P$：

$$\min_{P}\ \operatorname{Cost}(P) \quad \text{s.t.} \quad P(s_1) = P(s_2) \Rightarrow Q(s_1) = Q(s_2),\ \forall Q \in \mathcal{Q}$$

工程落地规则：

- 仅针对显式声明的有限查询类别（`lookup`、`min`、`max`、`count`、`scenario`）提供可验证的保留裁剪，不声称对未知任意开放问题成立。
- 裁剪后必须在保留模型上复验每条 $Q \in \mathcal{Q}$ 的区分性，记录 `recoverability_verified`。
- 若指定 `--max-bytes` 且保留必需事实后的最小投影仍超出预算，必须返回稳定错误码 `web.semantic.budget_exceeded` 并报告实际字节数与预算，**禁止静默丢弃必需事实**。

## 5. Marqdo Web 扩展定位与传统框架边界

本机制**并不必然要求使用 Marqdo**；React、Vue、Django、FastAPI 等传统技术栈同样可以通过额外编译分析、运行时追踪或开发者标注实现类似机制。Marqdo Web 扩展的研究与工程便利在于控制从源文稿到页面表示的完整链路：结构化 GFM 表格、Markdown AST、有限可执行/场景语义、稳定锚点、知识编译、唯一解释器与离线渲染器。

生态架构约束（不违反）：

- 不新建仓库、不新增第三级 gitlink；实现仅落在既有 `extensions/web-design` 与 `extensions/web-preview`。
- 不修改 CLI 语言内核、不新增 `@web` 语法或第二套 Markdown 解析器；仅消费现有无版本 `marqdo.analysis`（`marqdo.analysis.document_ast`、`marqdo.analysis.function_signature`）。
- 保留 `marqdo web check|preview|handoff` 三条唯一作者入口，所有新能力通过可选参数启用，默认行为完全向后兼容。

## 6. 审稿质疑对策与 E0–E4 证据链规划

### 6.1 五项关键质疑

1. **是否只是已有来源追踪在 Web 上的应用？** 定位聚焦「反事实不可恢复碰撞检测 + 成本约束保留」，而非单独宣称 provenance。
2. **为什么不直接提供 JSON API？** 需通过一致性验证（与页面同源、无漂移）、零额外手工双写维护与成本对比回答（由 E2/E4 验证）。
3. **是否只是选用了过弱的提取器？** 内置五类对照（含 `semantic_dom` 强基线），后续外部实证必须纳入完整 DOM/视觉/Schema.org 强方案。
4. **如何知道未来 AI 会提出什么问题？** 本实现显式限定任务查询集合 $\mathcal{Q}$；未声明查询时使用自动派生结构化查询，并将任意开放问题明确列为局限。
5. **Marqdo 是否人为制造了容易解决的实验环境？** 内置案例仅用于机制正确性与契约验证，不能替代外部真实网页外部有效性证明。

### 6.2 E0–E4 证据链状态

| 实验 | 研究问题 | 所需证据 | 当前状态 |
| --- | --- | --- | --- |
| E0 | 真实网页是否存在语义不可恢复现象？ | 含正常抽样的真实网页样本、事实损失比例与类型 | `UNVERIFIED` |
| E1 | 语义损失是否导致智能体任务失败？ | 配对控制变量实验（语义完整 / 去关联 / 加冗余 / 改格式） | `UNVERIFIED` |
| E2 | 现有方案（语义 HTML、JSON-LD、RDFa、JSON API、高质量 MD）能解决多少？ | 强基线覆盖率与维护成本对照 | `UNVERIFIED` |
| E3 | 自动检测与保留机制是否有效？ | 检测准确率/召回率/误报率、消融与修复后任务正确率 | **工程原型就绪**（真实 CLI 契约测试覆盖；外部大规模基准 `UNVERIFIED`） |
| E4 | 引入该机制的实际工程代价是否值得？ | 声明成本、渲染开销、字节与 Token 成本对照 | **字节/Token 度量已接入**（跨框架开发维护对照 `UNVERIFIED`） |

## 7. 兼容、安全与回滚

- **兼容性**：默认不带语义参数时，`check`/`preview`/`handoff` 维持既有输出格式、退出码与行为；`web-preview` 升级为语义化 `<table>` 仍完全转义并保持严格 CSP `default-src 'none'`。
- **安全性**：零 LLM、零联网、零 `@exec` 执行、零任意 JS 注入；所有文本与 `data-*` 属性经 HTML 上下文转义；不泄漏本地绝对路径或完整 Analysis；原子 staging→rename 发布。
- **回滚**：如发现回归，按 C2→B2→A2 顺序在对应仓库用新提交回退 `web-design` / `web-preview` 配对候选，不改写 git 历史、不保留多版本作者面 fallback。
