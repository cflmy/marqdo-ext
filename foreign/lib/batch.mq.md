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

**结果 = []**

**下标 = 0**

`while 下标 < 长度(任务)`

**项 = 任务[下标]**

**运行结果 = foreign.run(项.code, 项.input)**

**结果 = list.append(结果, 运行结果)**

**下标 = 下标 + 1**

`end`

`return {ok: true, value: 结果}`
