<!-- marqdo:repo-conventions v1 -->
# AGENTS.md — archive

全局规范唯一来源：[marqdo 仓库开发规范](https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md)。本文件只写本仓边界，不复制全局规范或合同正文。

## 1. 本仓定位与唯一权威

- catalog ID：`archive`；父级：根（catalog 当前 planned）；角色：extension（显式 Package）；状态：planned（实现已迁入，尚未激活/计完成率）。
- 职责/本仓拥有：gzip 压缩/解压（显式 Package）；领域模块、Package 源码与断言
- 本仓不拥有：HTTP/网络宿主、正则/压缩底层 Host 实现、默认 Bundle 内容
- 权威输入/合同：CLI 公开 Package/`marqdo.yaml`/lock 与宿主契约；显式安装，不进入默认 Bundle

## 2. 必做 / 禁止

| 必做 | 禁止 |
| --- | --- |
| 只在本仓职责内修改，先开本仓工单 | 实现其它仓库功能，复制 parser/实现/合同 |
| 用真实 CLI/制品与独立期望测试 | mock、字符串检查或原型冒充真实验收/PASS |
| 依赖使用固定 SHA/摘要与显式输入 | 依赖父仓 checkout、兄弟仓相对路径、浮动分支 |
| 未运行写 `UNVERIFIED` | 伪造 entry/版本/CI 徽章/gitlink/发布资产 |
| 记录 SHA、制品摘要、平台、命令、退出码 | 提交密钥、凭证、构建产物或本地绝对路径 |
| 跨仓变更走 C2 → B2 → A2 晋升 | 自动 tag/release/合并，或直接改父仓/兄弟仓 |

- 不新增第二 catalog/manifest/lock/版本表/发布流程；不为单功能拆仓或建空壳仓。
- 不在本仓登记其它仓库后代路径；治理树最多两级 gitlink。

## 3. 构建、测试与证据

- CI/验收入口：`scripts/test.sh（实现已存在；激活前根 catalog 不登记 entry）`（非交互、失败非零、不打印秘密、只写声明输出；构建与发布权限分离）。
- 输入与依赖：CLI 公开 Package/`marqdo.yaml`/lock 与宿主契约；显式安装，不进入默认 Bundle
- 交付：显式 Package 源码 + 真实安装/lock/run 正反例证据
- 证据：候选 SHA、依赖/制品 SHA-256、平台/工具链、命令与退出码、日志位置、测试范围；FAIL/UNVERIFIED 不得写成 PASS。

## 4. 工单路由

- 宿主契约/Package 协议 → `marqdo-cli`；领域语义 → 本仓；激活 → 根 catalog/父仓候选。
- 不加入默认 Bundle、不复制 Host 底层实现；未激活前不得声称 active/PASS。
