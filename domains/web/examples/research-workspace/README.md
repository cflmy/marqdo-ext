# 科研工作台示例（§8 原样收录）

本目录是根规范 §8「完整小示例：科研工作台」的六个 `.mq.md` **原样落库**，用于验证多文件递归组件、共享接口、两份独立开发任务及模拟状态。文件内容与规范 §8 源码逐字一致；修改示例必须走 [docs/WEB-DESIGN.md](../../docs/WEB-DESIGN.md) §11 的 ADR 流程并同步规范来源，不能凭实现需要随意改写。

## 状态：`UNVERIFIED`

- 尚未在真实 RC.4 CLI、Design 或 Preview 上运行；W-M0 技术风险验证与 W02 示例正例回归都未执行。
- 本目录是**示例输入**，不是官方运行实现，不构成任何 PASS 证据。
- 预期命令是目标 API（`web` 三条命令尚未实现），当前执行只会得到“工具不存在/planned”，不得记为通过。

## 文件

```text
research-workspace/
├── index.mq.md                    # 根设计：工作台，导航 + 工作区两列
├── components/
│   ├── navigation.mq.md           # 导航（内容）
│   ├── workspace.mq.md            # 工作区（统计 + 任务两行）
│   ├── statistics.mq.md           # 项目统计（输入 + 固定样例）
│   └── tasks.mq.md                # 实验任务（输入/事件/场景/交互/验收）
└── shared/
    └── validation.mq.md           # 可选真实业务知识 @exec valid_title，不属于原型交互
```

来源：根规范 §8（六个 fenced `markdown` 块）。`shared/validation.mq.md` 是纯业务函数，可由真实 CLI 独立检查/调用；**Preview 绝不调用它**，不得声称此业务函数由浏览器 Runtime 执行。

## 预期操作（目标 API）

```bash
marqdo web check index.mq.md --unit 工作台 --root .
marqdo web preview index.mq.md --unit 工作台 --root . --out ./preview-dashboard
marqdo web preview components/tasks.mq.md --unit 实验任务 --root . --out ./preview-tasks
marqdo web handoff index.mq.md --unit 工作台 --root . --out ./handoff.md
```

## 预期行为（验证目标，不是运行结果）

- 工作台在桌面端左右两列（导航 220px + 工作区 1fr）；工作区内统计、任务上下两行。
- 390px 手机纵向阅读顺序正确，页面无横向溢出。
- 独立任务预览可完成 `ready → loading → failed → loading → ready`；两个同定义不同实例互不串扰，各自可重置。
- 交付（handoff）列出导航、工作区、统计、任务及其接口/验收和源链接。
- 统计是固定样例，不能宣称与任务列表实时联动；真实统计联动由生产框架实现并测试。

## 验证落点

真实执行时把本目录加入 `tests/integration/` 回归，并记录：

1. 命令与工作目录；
2. CLI 制品 SHA-256、平台与版本；
3. 实际退出码、诊断与完整输出日志；
4. 桌面/390px 浏览器截图或 DOM 断言、场景点击序列结果；
5. handoff 文件与源链接可达性检查。

任何一项未执行即保持 `UNVERIFIED`；发现示例本身与合同/CLI Analysis 不一致时，先按 WEB-DESIGN.md §11 判断是示例笔误还是合同/生产者缺陷，不得静默修正后宣称通过。
