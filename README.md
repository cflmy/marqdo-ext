# marqdo-ext

Marqdo 扩展领域聚合：专业能力扩展的治理、catalog、Web 逻辑子域与组合验收。

本仓是 Marqdo 领域聚合仓库（`kind = "domain"`），只持有治理目录、领域 catalog、
`.gitmodules`、合同/示例与组合验收入口；**不承载生产实现**，也不复制子仓库源码。
唯一权威：Git tree gitlink（提交身份）+ 本仓 `.gitmodules`（子仓远端）+ 本仓
`components.toml`（职责与状态）。全局组件 ID 与父级以根仓库
[components.toml](https://github.com/cflmy/marqdo/blob/main/components.toml) 为准。

## 子组件

| 路径 | 全局 ID | kind | state | 权威仓库 |
| --- | --- | --- | --- | --- |
| `math/` | math | `extension` | planned | `marqdo-ext-math` |
| `linalg/` | linalg | `extension` | planned | `marqdo-ext-linalg` |
| `quantum/` | quantum | `extension` | planned | `marqdo-ext-quantum` |
| `http/` | http | `extension` | planned | `marqdo-ext-http` |
| `websocket/` | websocket | `extension` | planned | `marqdo-ext-websocket` |
| `ai/` | ai | `extension` | planned | `marqdo-ext-ai` |
| `mcp/` | mcp | `extension` | planned | `marqdo-ext-mcp` |
| `crypto/` | crypto | `extension` | planned | `marqdo-ext-crypto` |
| `database/` | database | `extension` | planned | `marqdo-ext-database` |
| `storage/` | storage | `extension` | planned | `marqdo-ext-storage` |
| `cache/` | cache | `extension` | planned | `marqdo-ext-cache` |
| `security/` | security | `extension` | planned | `marqdo-ext-security` |
| `browser/` | browser | `extension` | planned | `marqdo-ext-browser` |
| `document/` | document | `extension` | planned | `marqdo-ext-document` |
| `archive/` | archive | `extension` | planned | `marqdo-ext-archive` |
| `engineering/` | engineering | `extension` | planned | `marqdo-ext-engineering` |
| `regex/` | regex | `extension` | planned | `marqdo-ext-regex` |
| `datetime/` | datetime | `extension` | planned | `marqdo-ext-datetime` |
| `foreign/` | foreign | `extension` | planned | `marqdo-ext-foreign` |
| `web-design/` | web-design | `extension` | active | `marqdo-ext-web-design` |
| `web-preview/` | web-preview | `tool` | active | `marqdo-ext-web-preview` |

## 入口

```sh
bash scripts/domain-acceptance.sh
```

`scripts/check-domain.py` 校验 catalog、`.gitmodules`、gitlink 与已检出子仓的固定提交；
领域组合/消费者验收由根仓库 `scripts/integration.sh` 使用显式 CLI/Bundle 制品执行，
本仓不自行下载或编译子组件。

## 公共源码与发行

内部 Gitea 是源码与合并权威；GitHub Actions 是唯一权威构建平台；公共源码投影仓
`marqdo-ext`（GitHub 与 Gitee 同一公开提交）。公共仓由根唯一投影器生成，禁止在本仓或
公共仓手工维护第二套 catalog/版本表。发行 Tag 由组件 ID 映射为唯一前缀，制品由
GitHub Release 原始发布、Gitee 同字节镜像。

## 规范

仓库规范见 [REPOSITORY-CONVENTIONS](https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md)；本仓 `AGENTS.md` 只写本仓边界。
