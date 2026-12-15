# @exec validate

本模块只做执行前的结构校验，不启动任何外部进程。校验失败时返回带下标与下一步的
可恢复结果；调用方应在任何 foreign.run/foreign.call 之前使用它。

## 无效

`params(下标, 消息)`

`return {ok: false, code: "foreign.invalid_task", index: 下标, message: 消息}`

## 校验任务

`params(任务)`

校验任务列表：每一项必须是含 Code 类型 code 字段的 Map。input 可以是任意 Marqdo
值，允许缺省；缺省会在返回的规范任务中统一补为 None。整个列表无效时下标为 -1；
单项无效时下标为该任务从 0 开始的位置。调用方应只执行返回的规范任务。

`if 类型(任务) != "List"`

`return 无效(-1, "任务必须是 List；每个任务形如 {code: ref(\"#代码块\"), input: 值}")`

`end`

**下标 = 0**

**规范任务 = []**

`while 下标 < 长度(任务)`

**项 = 任务[下标]**

`if 类型(项) != "Map"`

`return 无效(下标, "任务项必须是 Map，且包含 code 与可选 input")`

`end`

`if map.has(项, "code") == false`

`return 无效(下标, "任务项缺少 code；用 ref(\"#代码块\") 传入唯一代码资源")`

`end`

**代码 = map.get(项, "code")**

`if 类型(代码) != "Code"`

`return 无效(下标, "任务的 code 必须是 Code 值；用 ref(\"#代码块\") 引用一个代码围栏，不要在文档中拼装源码")`

`end`

`if map.has(项, "input") == false`

**项 = map.set(项, "input", None)**

`end`

**规范任务 = list.append(规范任务, 项)**

**下标 = 下标 + 1**

`end`

`return {ok: true, value: 规范任务}`
