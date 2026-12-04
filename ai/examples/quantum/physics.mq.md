# @knowledge 量子信息

本示例只处理实数振幅 a、b 的二维纯态，不实现复数态、密度矩阵、其他测量基或
纠缠分析。文稿同时承载可阅读的理论与确定性计算函数。

## 量子态基础

### 归一化条件

对于二维纯态 a 倍基 0 加 b 倍基 1，要求 a 的平方加 b 的平方等于 1。
数值测试使用绝对误差不超过 1e-9 的容差。

### 半正定性

本示例的实数振幅纯态天然满足半正定要求；不检查密度矩阵形式。

## 测量方法

### Born 规则

在计算基下测量时，概率为 P0 等于 a 的平方，P1 等于 b 的平方。
本示例不支持其他测量基，也不从不合法输入推断概率。

### 适用范围

只有提供两个有限实数振幅并明确计算基时，才可执行测量概率计算。
其他情况应当返回待澄清或不适用。

## @exec norm_squared

计算出两个实数振幅的模平方之和。

`params(a, b)`

`return a * a + b * b`

## @exec normalized

判断两个实数振幅是否在 1e-9 容差内满足归一化条件。

`params(a, b)`

**量 = norm_squared(a, b)**

`return 量 >= 1.0 - 0.000000001 and 量 <= 1.0 + 0.000000001`

## @exec probabilities

计算已经通过输入适用性检查的两个实数振幅在计算基下的概率。
本函数是低层计算，调用者负责在调用前检查归一化与输入范围。

`params(a, b)`

`return {"p0": a * a, "p1": b * b}`

## @exec analyze

高层确定性入口：检查有限性、归一化与计算基后返回真实概率。

`params(a, b, 测量基)`

**a有限 = 类型(a) == "Int" or 类型(a) == "Float"**

**b有限 = 类型(b) == "Int" or 类型(b) == "Float"**

`if not a有限 or not b有限`

`return {"ok": false, "code": "quantum.input_invalid", "message": "振幅必须是数值"}`

`end`
`if 测量基 != "计算基"`

`return {"ok": false, "code": "quantum.not_applicable", "message": "本示例只支持计算基"}`

`end`
`if not normalized(a, b)`

`return {"ok": false, "code": "quantum.not_normalized", "message": "输入不满足归一化条件"}`

`end`
**概率 = probabilities(a, b)**

`return {"ok": true, "value": {"norm": norm_squared(a, b), "p0": 概率["p0"], "p1": 概率["p1"], "basis": "计算基"}}`
