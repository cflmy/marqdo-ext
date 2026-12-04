# 任务组件

## @knowledge 任务

### 场景

| 状态 | 内容 | 初始 |
| --- | --- | --- |
| empty | [空状态](../states.mq.md#空状态) | true |
| done | [完成](../states.mq.md#完成) | false |

### 交互

| 当前 | 事件 | 下一状态 |
| --- | --- | --- |
| empty | 模拟保存 | done |
