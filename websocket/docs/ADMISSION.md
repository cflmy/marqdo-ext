# 准入评估：WebSocket 握手、帧与连接生命周期

Date: 2026-11-30. Issue: [marqdo-ext-websocket#1](https://github.com/cflmy/marqdo-ext/issues).
Catalog state: `planned`（不登记 `entry`、不进入发行组合、不计完成率）。

## 现状事实（可复现）

```text
$ git ls-files modules tests
modules/README.md
tests/README.md
```

本仓当前没有可执行模块或断言；catalog 中 `requires` 是设计输入，不是已实现依赖。
根 catalog 未登记本仓 `entry`。

## 消费者证据

```sh
grep -rn "@websocket\\|std:websocket" --include=*.mq.md --include=*.yaml extensions
```

当前生态中没有真实消费者声明导入/依赖本仓公开接口；也没有同候选用例证明默认
发行必须内置该能力。按仓库规范，`planned` 仓不批量生成模板、不伪造入口。

## 决策

**保持 planned，不激活、不实现第二套公共实现。** 不创建入口、不登记 Bundle、
不新增跨仓依赖。理由：

1. 缺少真实消费者最小复现与预期（WebSocket 握手、帧与连接生命周期 尚未出现同候选需求）；
2. 相关能力可先由显式 Package 或现有通用 Value/控制流/资源能力承担；
3. 无独立维护者、第二产品消费或稳定接口证据。

## 重新评估触发条件

- 至少一个真实领域提交同候选用例（最小复现、期望、失败语义、制品身份）；
- 公开接口所需的通用 Value/Host/协议变更先由 CLI 通过 ADR；
- 激活时补齐真实 `entry`、正反例、独立 CI 与父级组合验收；
- 不以“仓库已存在”或“规划需要”为理由伪造实现/发布/验收。
