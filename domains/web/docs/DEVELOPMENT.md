# Web 逻辑子域开发与治理

本文件说明 `extensions/domains/web/` 的组件关系、依赖规则、候选晋升、三层验收与
工单路由。**作者面规则不在本文件**：唯一现行作者合同是
[WEB-DESIGN.md](WEB-DESIGN.md)。两者分工固定，不得互相复制成第二份现行规范。

## 0. 当前事实

- 本目录是 `marqdo-ext` 领域内的**逻辑子域**，不是独立聚合仓库：没有自己的
  `components.toml`、`.gitmodules`、`entry` 或发布线，也不新增 gitlink。
- `web-design` 与 `web-preview` 是 `extensions/` 下的独立子模块，由
  `extensions/components.toml` 登记为 `active`，各自拥有
  `entry = scripts/ci.sh` 与独立构建/发布。
- 根 `components.toml` 只登记 `extensions` 领域；Web 不新增根级 domain 记录。
- `web-components` 子组件没有创建；在出现至少两个独立真实复用模板与稳定合同前，
  不登记计划仓库。
- 本文的“将/目标/计划”不是已实现事实；PASS 只属于绑定候选源码与制品身份的真实运行。

## 1. 组件关系

| 组件 | 位置 | 职责 | 禁止 |
| --- | --- | --- | --- |
| Web 逻辑子域（本目录） | `extensions/domains/web/` | 固定作者合同、组合示例、跨组件验收与变更协调 | 实现 renderer/parser；登记第二份 catalog；新增 gitlink |
| Design (`web-design`) | `extensions/web-design/`（子模块） | 读取/校验公共 Analysis、布局与场景模型、诊断、handoff | 启动服务、渲染 DOM、读密钥、调用 LLM、复制 CLI parser |
| Preview (`web-preview`) | `extensions/web-preview/`（子模块） | 消费 Design 公开 API，生成安全离线 HTML 预览与有限交互；提供 `web` Tool 入口 | 自己解释布局表、写任务专用 JS、启动生产服务器 |
| Components (`web-components`) | 未创建 | 未来可复用 `.mq.md` 设计模板 | 为首版提前建仓或扩 renderer 私有标签 |

Design 是唯一解释实现；Preview 不得另加一套解析规则。参考实现边界与离线要求以
[WEB-DESIGN.md](WEB-DESIGN.md) 为准。

## 2. 依赖规则

| 规则 | 内容 |
| --- | --- |
| 本子域 | 无运行入口、无 `tool.json`、无 `requires`；只消费已固定候选的证据 |
| Design | `requires = ["cli"]`；消费 CLI 公共 Analysis，不依赖 Preview |
| Preview | `requires = ["cli", "web-design"]`；依赖 Design 的精确发布 crate 或 Git revision，由 `Cargo.lock` 固定 |
| 禁止 | `requires` 指向 domain；active 依赖 planned；循环 DAG；`../design` 式永久路径依赖；直接依赖 CLI 私有 Rust crate；第二份同名权威实现 |
| 独立构建 | Design/Preview 各自 clone/build；组合候选允许 CI 用明确 dependency override 验证，但发布必须以锁文件固定真实依赖身份 |

组件身份、状态、远端与 `entry` 以
`extensions/components.toml` 与 `extensions/.gitmodules` 为准；
本目录不复制 SHA、远端或版本表。

## 3. 作者合同变更

作者面语义（标题/表格/布局/场景/命令/退出码/安全/handoff）只能通过本目录的
ADR 或 Issue 变更，随后同步：

1. `docs/WEB-DESIGN.md`（唯一现行合同）；
2. `examples/` 中受影响的组合输入；
3. Design/Preview 的配对候选（同候选验证解释、拒绝与 handoff）；
4. 根/领域相关链接与证据。

不得并列维护新旧两份现行规范，不得新增 Web 专属 CLI 语法、关键字或字段，也不得
用业务 JS 绕过确定性解释。

## 4. 候选晋升（C2 → B2 → A2）

1. **组件候选 C2**：在 `marqdo-web-design` / `marqdo-web-preview` 提交 PR，独立 CI
   通过，记录正/负例、授权边界、依赖与制品摘要；推送精确提交。
2. **领域候选 B2**：在 `marqdo-ext` 更新 `components.toml` 与
   `extensions/.gitmodules`/gitlink，锁定已推送的 Design/Preview 提交；运行领域
   组合验收（见 §5）；领域 PR 通过后得到 `EXT_SHA`。
3. **根候选 A2**：在根仓库更新 `extensions` gitlink 为 `EXT_SHA`，运行根递归校验与
   受影响组合验收。根 PR 不夹带子仓源码。

约束：先推子仓提交，再更新父层 gitlink；禁止在发布/验收中
`git submodule update --remote` 追踪浮动分支；失败时不晋升，回退用新提交恢复上一组
通过身份，不重写子仓库历史。

## 5. 验收

| 层 | 内容 | 证据 |
| --- | --- | --- |
| 组件 CI | Design：格式/静态检查、单元、真实 CLI contract、负例、诊断、handoff、打包；Preview：渲染/E2E、浏览器、XSS、冷安装、Tool 打包 | 候选 SHA、平台、CLI/Design 制品 digest、命令、日志、CI URL |
| 领域组合（B2） | 固定 Design/Preview gitlink 与 CLI/Tool 制品；运行 §8 示例、三案例、跨组件接口、handoff、独立组件预览 | 领域 SHA、子 gitlink、命令、日志、制品摘要 |
| 生态 CI（A2） | 检出固定递归树、跨领域闭包、冷安装、公共 conformance、受影响组合 | 根 SHA、领域 SHA、叶子 SHA、制品摘要、环境、完整日志 |

- 本目录入口为 `scripts/domain-acceptance.sh`，需要显式 `MARQDO_BIN`、
  `MARQDO_WEB_TOOL_JSON` 与浏览器夹具 `tests/preview-browser.mjs`。当前 checkout
  缺少该夹具，脚本未运行，状态为 **UNVERIFIED**。
- 必需 FAIL 或 `UNVERIFIED` 阻止对应阶段验收；mock、原型或模拟测试不能冒充生产验收。
- 根结构校验入口是 `python3 scripts/check-layout.py --checkouts`；Web 不维护自己的
  catalog/entry。

## 6. 工单路由

先固定根 SHA、领域 SHA、叶子 SHA、CLI/Tool 制品及最小复现，找**第一个违反公开合同
的所有者**，不按错误最终显示的目录定责。

| 症状 | 责任仓库 |
| --- | --- |
| Design 解析/模型/诊断/handoff 缺陷 | `marqdo-web-design` |
| Preview 渲染、安全、CSP、离线制品、Tool 包/安装缺陷 | `marqdo-web-preview` |
| 作者面语义歧义、示例与合同不一致、跨组件接口冲突 | `marqdo-ext`（本目录，先 ADR/Issue 明确语义） |
| CLI Analysis 公开字段/协议缺陷 | `marqdo-cli` |
| 根 gitlink、跨领域集成、发行组合、治理校验 | 根 `marqdo` |
| 生产框架实现缺陷（科研任务台等） | 相应生产应用仓库，不在 Web Tool 内 workaround |
