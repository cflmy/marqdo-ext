# 任务设计

## @knowledge 实验任务

职责：展示实验任务与状态，支持后续真实搜索、新建及更新。
原型使用三个明确情景，不执行实际写入。

### 输入

| 名称 | 类型 | 说明 |
| --- | --- | --- |
| tasks | Table | id、title、done |
| filter | Text | all、pending、done |

### 事件

| 名称 | 数据 | 说明 |
| --- | --- | --- |
| create | title: Text | 请求创建任务 |
| toggle | id: Int | 请求更新状态 |
| search | query: Text | 更新筛选条件 |

### 场景

| 状态 | 内容 | 初始 |
| --- | --- | --- |
| ready | [任务列表](#任务列表样例) | true |
| loading | [正在提交](#提交样例) | false |
| failed | [失败反馈](#失败样例) | false |

### 交互

| 当前 | 事件 | 下一状态 |
| --- | --- | --- |
| ready | 模拟提交 | loading |
| loading | 模拟成功 | ready |
| loading | 模拟失败 | failed |
| failed | 重试 | loading |
| failed | 返回列表 | ready |

### 验收

- 生产实现必须保留失败反馈并防止重复提交。
- 实际列表更新后，统计应随同一业务状态更新。
- 搜索、异步取消、真实持久化均由生产实现另行测试。

## @knowledge 任务列表样例

| id | title | done |
| --- | --- | --- |
| 1 | Bell 态制备 | true |
| 2 | VQE 参数优化 | false |
| 3 | 密度矩阵重建 | false |

## @knowledge 提交样例

正在提交任务……（模拟，不连接服务器）

## @knowledge 失败样例

提交失败，请重试。原型状态没有写入任何真实数据。
