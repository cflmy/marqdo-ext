# 电路画布组件

## @knowledge 电路画布

### 场景

| 状态 | 内容 | 初始 |
| --- | --- | --- |
| empty | [空电路](../shared/states.mq.md#空电路) | true |
| selected | [已选门](../shared/states.mq.md#已选门) | false |

### 交互

| 当前 | 事件 | 下一状态 |
| --- | --- | --- |
| empty | 模拟放置 H 门 | selected |
| selected | 模拟清空 | empty |

### 验收

- 空电路提示放置第一个门；选择门时右侧检查器同步。
