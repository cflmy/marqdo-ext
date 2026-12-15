---
import:
  validate: "./lib/validate.mq.md"
  batch: "./lib/batch.mq.md"
  guidance: "./lib/guidance.mq.md"
  replay: "./lib/replay.mq.md"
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

## 逐项调用

`params(代码, 输入列表)`

用同一段代码按输入顺序逐个执行 foreign.call，全部成功返回 {ok:true,
value:结果列表}；空列表返回空结果。结构不合法时在执行前返回
{ok:false, code:"foreign.invalid_task", index, message}。任一项的原生 CLI 错误
（如 foreign.failure、resource.exhausted、kernel.unavailable）会立即中止并
保留前序副作用，不返回部分列表；本函数不并发，也不收集全部失败。

`return batch.逐项调用(代码, 输入列表)`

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

## 去尾换行

`params(文本)`

复现旧 run 的成功文本语义：仅移除末尾一个 LF，或末尾紧邻的 CRLF；不删除其他
空白，也不删除单独的 CR。只接受 Text；其他类型在原语检查处报 runtime.type，
不启动外部进程。

**点 = text.codepoints(文本)**

**总长 = 长度(点)**

`if 总长 == 0`

`return 文本`

`end`

**终点 = 总长**

`if 点[总长 - 1] == 10`

**终点 = 总长 - 1**

`if 总长 >= 2 and 点[总长 - 2] == 13`

**终点 = 总长 - 2**

`end`

`end`

**结果 = ""**

**下标 = 0**

`while 下标 < 终点`

**结果 = 结果 + text.from_codepoint(点[下标])**

**下标 = 下标 + 1**

`end`

`return 结果`

## 按行

`params(文本)`

按旧 invoke 输出 lines 的语义拆行：LF 与 CRLF 是行终止符，末尾的一个终止符不产生额外
空行，连续终止符保留空行，空文本返回空列表，单独的 CR 不是终止符。只接受 Text；
其他类型在原语检查处报 runtime.type，不启动外部进程。

**点 = text.codepoints(文本)**

**总长 = 长度(点)**

**行 = []**

**当前 = ""**

**下标 = 0**

`while 下标 < 总长`

**码点 = 点[下标]**

`if 码点 == 13 and 下标 + 1 < 总长 and 点[下标 + 1] == 10`

**行 = list.append(行, 当前)**

**当前 = ""**

**下标 = 下标 + 2**

`else`

`if 码点 == 10`

**行 = list.append(行, 当前)**

**当前 = ""**

**下标 = 下标 + 1**

`else`

**当前 = 当前 + text.from_codepoint(码点)**

**下标 = 下标 + 1**

`end`

`end`

`end`

`if 当前 != "" or (总长 > 0 and 点[总长 - 1] != 10)`

**行 = list.append(行, 当前)**

`end`

`return 行`

## 比较记录

`params(期望, 观察)`

比较两个已经脱敏的 List 记录，返回旧 replay_check 形状的 {ok, index, expected,
observed}。它不采集当前 Observation，也不重放外部操作；列表长度不同时，缺失位置
也计为差异。两侧不是 List 时不做长度、索引或相等性比较，返回可恢复失败
{ok:false, code:"foreign.invalid_comparison", index:-1, message, details}；正常内容
不同返回 ok:false 且 index 为有效位置。只验证两侧为 List，不验证旧 oracle journal
记录结构，不把纯列表比较声称为完整 journal 校验。

`return replay.比较记录(期望, 观察)`

## 错误指引

`params(代码)`

返回已收录错误码的原因与下一步；未知码明确返回 foreign.unknown_error，不编造修复。

`return guidance.错误指引(代码)`
