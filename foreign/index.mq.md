---
import:
  validate: "./lib/validate.mq.md"
  batch: "./lib/batch.mq.md"
  guidance: "./lib/guidance.mq.md"
---

# @exec foreign

## @knowledge 入口

Foreign 外联高级封装：只组合 CLI 已有的 foreign.run / foreign.call 与任务句柄，
不实现进程监督、Provider 注册、Wire 编解码、超时或权限。读、检查、渲染代码块都不
执行；只有显式调用并取得成功授权时才启动外部进程。进程隔离不是操作系统沙箱。

## 调用

`params(代码, 输入)`

执行一次类型化 foreign.call：stdout 必须恰好是一个合法 wire 值。返回解码后的普通
Marqdo 值；非零退出、超时或 stdout 污染保留结构化 CLI 错误。

`return foreign.call(代码, 输入)`

## 运行

`params(代码, 输入)`

执行一次原始 foreign.run：返回 {status, stdout, stderr, exit_code, duration_ms,
value}。适合命令行工具；需要结构化结果时由调用者用既有 std:data/json 解析已知
机器输出，不要猜测 stdout 中哪一段是返回值。

`return foreign.run(代码, 输入)`

## 校验任务

`params(任务)`

执行前校验 {code, input} 任务列表；失败返回 {ok:false, code:"foreign.invalid_task",
index, message}，不会启动任何进程。

`return validate.校验任务(任务)`

## 批量运行

`params(任务)`

按输入顺序执行多个 foreign.run，返回与输入同序的结果列表；单项进程失败保留真实
status，不静默丢弃。结构无效时在执行前失败。

`return batch.批量运行(任务)`

## 整理结果

`params(结果)`

把 foreign.run 结果列表整理为 {count, succeeded, failed, timed_out, results}；
只读取真实 status 字段，不把失败改写成成功。

**成功 = 0**

**失败 = 0**

**超时 = 0**

**下标 = 0**

`while 下标 < 长度(结果)`

**项 = 结果[下标]**

`if 项.status == "success"`

**成功 = 成功 + 1**

`end`

`if 项.status == "failed"`

**失败 = 失败 + 1**

`end`

`if 项.status == "timed_out"`

**超时 = 超时 + 1**

`end`

**下标 = 下标 + 1**

`end`

`return {count: 长度(结果), succeeded: 成功, failed: 失败, timed_out: 超时, results: 结果}`

## 错误指引

`params(代码)`

返回已收录错误码的原因与下一步；未知码明确返回 foreign.unknown_error，不编造修复。

`return guidance.错误指引(代码)`
