# marqdo-ext-http

本仓负责HTTP 报文编解码（显式 Package）。当前处于**标准库源码归位迁移**阶段：领域模块已迁入本仓作为显式 Package，等待父仓候选组合验收（父仓工单 [marqdo#9](https://github.com/cflmy/marqdo/issues)，本仓工单 [#1](https://github.com/cflmy/marqdo-ext/issues)）。

## 现行形态：显式 Package，不进入默认 Bundle

- 入口：`index.mq.md`（`marqdo.yaml` 声明 package）。
- 消费者声明依赖并用公开 `@alias` 导入：

```yaml
# consumer/marqdo.yaml
dependencies:
  http:
    git: https://github.com/cflmy/marqdo-ext/tree/main/http
    rev: <精确提交>
```

```markdown
---
import:
  http: "@http"
---

## @exec main

`return http.<函数>(...)`
```

- 不再以 `std:http` 提供，不保留隐藏 fallback；默认标准库 Bundle 不包含本模块。
- 测试：`scripts/test.sh` 只接受 `MARQDO_BIN` + `MARQDO_STDLIB_DIR`，用临时消费者工程经 `marqdo lock` 与 `@alias` 公开导入执行。

`index.mq.md`：原 `net/http.mq.md` 的报文/响应解析与请求构建函数，公开为 Package 入口（消费者通过 `@http` 导入）

## 边界

不进入默认 Bundle，不提供 `std:net/http`；不实现完整 HTTP Client/Server、SSE、HTTP/2（另行开发）；不新增 Host 请求，底层仍使用现行通用资源/字流能力。

## 目录

- `index.mq.md`：Package 入口与唯一公开入口。
- `tests/`：迁入的领域测试源与期望。
- `scripts/`：独立验收入口。

[生态迁移台账](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md) · [开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md)
