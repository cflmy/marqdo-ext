# marqdo-ext-engineering

本仓负责多文件零写入工程预检、唯一局部替换、过期摘要与 .git 保护路径拒绝及产物清单汇总（显式 Package，不进入默认 Stdlib Bundle）。当前状态为 `active`。

## 入口与结构

- `marqdo.yaml` / `index.mq.md`：显式 Package 清单与唯一公开模块入口（消费者经 `@engineering` 导入）。
- `tests/`：独立验收用的 `.mq.md` 消费者测试与 `tests/cases/*.json` 断言。
- `scripts/test.sh`：独立 CI/验收入口，显式接收 `MARQDO_BIN` 与 `MARQDO_STDLIB_DIR`，在临时消费者项目中执行 `marqdo lock` 与真实运行断言（含不兼容版本范围拒绝负例）。

## 依赖与平台

- 运行时要求：`marqdo >=3.1.1-beta.2,<4.0.0`；直接标准库导入：std:fs/file、std:text/utf8；无私网依赖，跨平台可复现。

[仓库规范](https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md) · [开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md#智能体领取与交付工单)
