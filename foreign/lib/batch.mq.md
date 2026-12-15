---
import:
  validate: "./validate.mq.md"
---

# @exec batch

本模块在同一 Marqdo 函数内顺序编排既有 foreign.run 调用。它不建立线程池、任务
调度器或第二套执行器；并发仍由 CLI 的显式 process.* 任务能力负责。

## 批量运行

`params(任务)`

先整体校验任务列表，再按输入顺序逐项执行 foreign.run。结果列表与输入一一对应；
进程非零退出或超时保留其真实 status，不静默丢弃。基础设施错误（例如解释器缺失）
仍由 foreign.run 抛出结构化运行时错误，并中止本次批量，避免把“未执行”伪装成结果。

**校验 = validate.校验任务(任务)**

`if 校验.ok == false`

`return 校验`

`end`

只执行校验返回的规范任务；缺省 input 已统一为 None，后续不会读取缺失字段。

**规范任务 = 校验.value**

**结果 = []**

**下标 = 0**

`while 下标 < 长度(规范任务)`

**项 = 规范任务[下标]**

**运行结果 = foreign.run(项.code, 项.input)**

**结果 = list.append(结果, 运行结果)**

**下标 = 下标 + 1**

`end`

`return {ok: true, value: 结果}`

## 逐项调用

`params(代码, 输入列表)`

先核对代码值与输入列表，再按输入顺序逐个调用 foreign.call。全部成功时返回
{ok:true, value: 结果列表}；空列表返回空结果。任一项失败会保留原生 CLI 错误并
立即中止，已经执行的项不会回滚，也不会返回部分结果列表。本函数不并发、不收集
全部失败；需要收集每个原始运行状态时使用 批量运行。

`if 类型(代码) != "Code"`

`return validate.无效(-1, "逐项调用的代码必须是 Code 值；用 ref(\"#代码块\") 引用一个代码围栏")`

`end`

`if 类型(输入列表) != "List"`

`return validate.无效(-1, "逐项调用的输入列表必须是 List；每个元素对应一次带类型的调用")`

`end`

**任务列表 = []**

**下标 = 0**

`while 下标 < 长度(输入列表)`

**任务列表 = list.append(任务列表, {code: 代码, input: 输入列表[下标]})**

**下标 = 下标 + 1**

`end`

**校验 = validate.校验任务(任务列表)**

`if 校验.ok == false`

`return 校验`

`end`

**结果 = []**

**下标 = 0**

`while 下标 < 长度(校验.value)`

**项 = 校验.value[下标]**

**值 = foreign.call(项.code, 项.input)**

**结果 = list.append(结果, 值)**

**下标 = 下标 + 1**

`end`

`return {ok: true, value: 结果}`
