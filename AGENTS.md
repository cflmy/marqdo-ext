# AGENTS.md - marqdo-ext

<!-- marqdo:repo-conventions v1 -->

生态级仓库开发规范：https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md

## 本仓定位

Marqdo 扩展领域聚合：治理、catalog、Web 逻辑子域（domains/web）、组合验收与发行协调。

- 组件 catalog：`components.toml`；子仓远端：`.gitmodules`；提交身份：Git tree gitlink。
- 公共源码投影仓：`marqdo-ext`（由根 `scripts/project-source.py` 唯一生成）。
- 根治理树：`cli/` 直属 + `stdlib/ stdlib` 领域 + `extensions/` 领域 + `tools/` 领域 + `apps/` 领域。

## 边界（违反即返工）

- 禁止在本仓实现子组件业务、复制子仓源码、创建第二套 catalog/parser/manifest/发布流程。
- 禁止在根 catalog 之外维护"最新版本表"；组件版本在责任子仓与发行 Tag 中表达。
- 禁止手工编辑公共投影仓；修改只能落在内部责任仓，经投影器重新生成。
- 禁止伪造 `entry`、CI PASS、tag、Release 或制品摘要；未运行写 `UNVERIFIED`。
- 子仓提交先于本仓 gitlink 更新；本仓 PR 不夹带子仓源码。

## 子组件

- `math/` - math（planned）
- `linalg/` - linalg（planned）
- `quantum/` - quantum（planned）
- `http/` - http（planned）
- `websocket/` - websocket（planned）
- `ai/` - ai（planned）
- `mcp/` - mcp（planned）
- `crypto/` - crypto（planned）
- `database/` - database（planned）
- `storage/` - storage（planned）
- `cache/` - cache（planned）
- `security/` - security（planned）
- `browser/` - browser（planned）
- `document/` - document（planned）
- `archive/` - archive（planned）
- `engineering/` - engineering（planned）
- `regex/` - regex（planned）
- `datetime/` - datetime（planned）
- `foreign/` - foreign（active，外联高级封装；入口 `scripts/ci.sh`）
- `web-design/` - web-design（active）
- `web-preview/` - web-preview（active）

## 验收入口

- 结构：`bash scripts/domain-acceptance.sh`（catalog/gitlink/remote/固定提交）。
- 组合：根 `scripts/integration.sh`（显式 CLI + Bundle + 受影响消费者）。
- 公共 CI：GitHub Actions 公共仓工作流；Woodpecker 不是现行权威。
