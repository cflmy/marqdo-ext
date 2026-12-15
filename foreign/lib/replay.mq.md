# @exec replay

本模块只比较调用方已经脱敏并传入的两个记录列表，不读取当前运行的 Observation，
也不重新执行外部操作。它只验证两侧是 List，不验证旧 oracle journal 的 channel、
index、value 或完整性；它是旧 replay_check 的比较部分迁移，不是完整日志校验接口。

## 比较记录

`params(期望, 观察)`

按位置比较两个 List，返回
{ok, index, expected, observed}。全部相同时 ok 为 true、index/expected/observed
为 None；否则返回首个不同位置及两侧记录。长度不同时，较短列表缺失的位置也计为
不同。两侧不是 List 时不参与比较，返回可恢复失败
{ok:false, code:"foreign.invalid_comparison", index:-1, message, details:{expected_type, observed_type}}；
正常内容不同则 ok 为 false 且 index 为有效位置。该路径不启动外部进程。

`if 类型(期望) != "List" or 类型(观察) != "List"`

`return {ok: false, code: "foreign.invalid_comparison", index: -1, message: "比较记录要求两侧都是 List；非法输入不参与比较，正常内容不同返回 ok:false 且 index>=0。请传入调用方构造的脱敏记录列表；本函数不验证旧 oracle journal 的结构。", details: {expected_type: 类型(期望), observed_type: 类型(观察)}}`

`end`

`if 长度(期望) > 长度(观察)`

**最大 = 长度(期望)**

`else`

**最大 = 长度(观察)**

`end`

**下标 = 0**

`while 下标 < 最大`

**两侧都有 = 下标 < 长度(期望) and 下标 < 长度(观察)**

**相同 = false**

`if 两侧都有`

**相同 = 期望[下标] == 观察[下标]**

`end`

`if not 相同`

**期望项 = None**

**观察项 = None**

`if 下标 < 长度(期望)`

**期望项 = 期望[下标]**

`end`

`if 下标 < 长度(观察)`

**观察项 = 观察[下标]**

`end`

`return {ok: false, index: 下标, expected: 期望项, observed: 观察项}`

`end`

**下标 = 下标 + 1**

`end`

`return {ok: true, index: None, expected: None, observed: None}`
