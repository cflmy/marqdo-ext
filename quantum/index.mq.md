
# @exec quantum

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 复数

`params(实, 虚 = 0.0)`

`return {re: 小数(实), im: 小数(虚)}`

## 复数加

`params(甲, 乙)`

`return {re: 甲.re + 乙.re, im: 甲.im + 乙.im}`

## 复数乘

`params(甲, 乙)`

`return {re: 甲.re * 乙.re - 甲.im * 乙.im, im: 甲.re * 乙.im + 甲.im * 乙.re}`

## 模方

`params(z)`

`return z.re * z.re + z.im * z.im`

## 二的幂

`params(指数)`

**结果 = 1**

**i = 0**

`while i < 指数`

**结果 = 结果 * 2**

**i = i + 1**

`end`
`return 结果`

## 零态

`params(比特数)`

构造 |0...0> 初始量子态（1..=10 比特），返回 {ok: true, value: {qubits, amplitudes}}。

`if 类型(比特数) != "Int" or 比特数 < 1 or 比特数 > 10`

`return 失败("quantum.invalid_qubits", "量子比特数必须是 1..=10 的整数")`

`end`
**维数 = 二的幂(比特数)**

**振幅 = [复数(1.0, 0.0)]**

**i = 1**

`while i < 维数`

**振幅 = list.append(振幅, 复数(0.0, 0.0))**

**i = i + 1**

`end`
`return 成功({qubits: 比特数, amplitudes: 振幅})`

## 校验归一化

`params(态, 容差 = 0.000000001)`

校验量子态维数为 2^qubits 且概率和与 1 的绝对差不超过容差。

`if 类型(态) != "Map" or not map.has(态, "qubits") or not map.has(态, "amplitudes")`

`return 失败("quantum.invalid_state", "量子态必须包含 qubits 与 amplitudes")`

`end`
**n = 态.qubits**

**振幅 = 态.amplitudes**

`if 类型(n) != "Int" or n < 1 or n > 10 or 类型(振幅) != "List" or 长度(振幅) != 二的幂(n)`

`return 失败("quantum.invalid_dimension", "振幅长度必须等于 2^qubits")`

`end`
**总概率 = 0.0**

**i = 0**

`while i < 长度(振幅)`

**a = 振幅[i]**

`if 类型(a) != "Map" or not map.has(a, "re") or not map.has(a, "im")`

`return 失败("quantum.invalid_state", "振幅元素必须是 {re, im} 复数")`

`end`
**总概率 = 总概率 + 模方(a)**

**i = i + 1**

`end`
**差 = 总概率 - 1.0**

`if 差 < 0`

**差 = 0.0 - 差**

`end`
`if 差 > 容差`

`return {ok: false, code: "quantum.not_normalized", norm_sq: 总概率, message: "量子态未归一化（概率和偏离 1）"}`

`end`
`return 成功({qubits: n, norm_sq: 总概率})`

## 索引转位串

`params(索引, 比特数)`

**结果 = ""**

**位 = 0**

`while 位 < 比特数`

**步 = 二的幂(比特数 - 1 - 位)**

`if (索引 // 步) % 2 == 1`

**结果 = 结果 + "1"**

`else`
`if true`

**结果 = 结果 + "0"**

`end`
`end`
**位 = 位 + 1**

`end`
`return 结果`

## 单比特门

`params(态, 目标位, 门)`

对量子态的第 目标位（0 为最高位）应用 2x2 复数幺正门矩阵 [[u00, u01], [u10, u11]]。

**校 = 校验归一化(态)**

`if not 校.ok`

`return 校`

`end`
**n = 态.qubits**

`if 类型(目标位) != "Int" or 目标位 < 0 or 目标位 >= n`

`return 失败("quantum.invalid_qubit", "目标量子比特编号越界")`

`end`
**步 = 二的幂(n - 1 - 目标位)**

**振幅 = 态.amplitudes**

**维数 = 长度(振幅)**

**u00 = 门[0][0]**

**u01 = 门[0][1]**

**u10 = 门[1][0]**

**u11 = 门[1][1]**

**新幅 = []**

**i = 0**

`while i < 维数`

`if (i // 步) % 2 == 0`

**a0 = 振幅[i]**

**a1 = 振幅[i + 步]**

**新幅 = list.append(新幅, 复数加(复数乘(u00, a0), 复数乘(u01, a1)))**

`else`
`if true`

**a0 = 振幅[i - 步]**

**a1 = 振幅[i]**

**新幅 = list.append(新幅, 复数加(复数乘(u10, a0), 复数乘(u11, a1)))**

`end`
`end`
**i = i + 1**

`end`
`return 成功({qubits: n, amplitudes: 新幅})`

## 门H

`params(态, 目标位)`

**inv = 0.7071067811865475**

**门 = [[复数(inv, 0.0), 复数(inv, 0.0)], [复数(inv, 0.0), 复数(0.0 - inv, 0.0)]]**

`return 单比特门(态, 目标位, 门)`

## 门X

`params(态, 目标位)`

**门 = [[复数(0.0, 0.0), 复数(1.0, 0.0)], [复数(1.0, 0.0), 复数(0.0, 0.0)]]**

`return 单比特门(态, 目标位, 门)`

## 门Y

`params(态, 目标位)`

**门 = [[复数(0.0, 0.0), 复数(0.0, -1.0)], [复数(0.0, 1.0), 复数(0.0, 0.0)]]**

`return 单比特门(态, 目标位, 门)`

## 门Z

`params(态, 目标位)`

**门 = [[复数(1.0, 0.0), 复数(0.0, 0.0)], [复数(0.0, 0.0), 复数(-1.0, 0.0)]]**

`return 单比特门(态, 目标位, 门)`

## 门S

`params(态, 目标位)`

**门 = [[复数(1.0, 0.0), 复数(0.0, 0.0)], [复数(0.0, 0.0), 复数(0.0, 1.0)]]**

`return 单比特门(态, 目标位, 门)`

## 受控非门

`params(态, 控制位, 目标位)`

应用双比特 CNOT（CX）门；控制位与目标位不能相同且须在 0..qubits-1 范围内。

**校 = 校验归一化(态)**

`if not 校.ok`

`return 校`

`end`
**n = 态.qubits**

`if 类型(控制位) != "Int" or 控制位 < 0 or 控制位 >= n or 类型(目标位) != "Int" or 目标位 < 0 or 目标位 >= n or 控制位 == 目标位`

`return 失败("quantum.invalid_qubit", "CNOT 控制位与目标位必须合法且不同")`

`end`
**控步 = 二的幂(n - 1 - 控制位)**

**目步 = 二的幂(n - 1 - 目标位)**

**振幅 = 态.amplitudes**

**维数 = 长度(振幅)**

**新幅 = []**

**i = 0**

`while i < 维数`

`if (i // 控步) % 2 == 1`

`if (i // 目步) % 2 == 0`

**新幅 = list.append(新幅, 振幅[i + 目步])**

`else`
`if true`

**新幅 = list.append(新幅, 振幅[i - 目步])**

`end`
`end`
`else`
`if true`

**新幅 = list.append(新幅, 振幅[i])**

`end`
`end`
**i = i + 1**

`end`
`return 成功({qubits: n, amplitudes: 新幅})`

## 测量概率

`params(态)`

返回按计算基位串（如 "00"、"01"、"10"、"11"）索引的测量概率分布 Map。

**校 = 校验归一化(态)**

`if not 校.ok`

`return 校`

`end`
**n = 态.qubits**

**振幅 = 态.amplitudes**

**结果 = {}**

**i = 0**

`while i < 长度(振幅)`

**结果 = map.set(结果, 索引转位串(i, n), 模方(振幅[i]))**

**i = i + 1**

`end`
`return 成功(结果)`
