
# @exec linalg

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 是数值

`params(值)`

**类别 = 类型(值)**

`return 类别 == "Int" or 类别 == "Float"`

## 绝对值

`params(值)`

`if 值 < 0`

`return 0.0 - 小数(值)`

`end`
`return 小数(值)`

## 平方根

`params(值)`

`if 值 <= 0`

`return 0.0`

`end`
**x = 小数(值)**

**g = x**

`if g < 1.0`

**g = 1.0**

`end`
**步 = 0**

`while 步 < 80`

**下一 = (g + x / g) / 2.0**

**差 = 绝对值(下一 - g)**

**g = 下一**

`if 差 <= 0.000000000000001 * g`

**步 = 80**

`else`
`if true`

**步 = 步 + 1**

`end`
`end`
`end`
`return g`

## 校验矩阵

`params(矩阵)`

校验二维数值矩阵非空、每行等宽且元素均为 Int/Float；返回规范化后的 Float 矩阵与形状。

`if 类型(矩阵) != "List" or 长度(矩阵) == 0`

`return 失败("linalg.invalid_matrix", "矩阵必须是非空二维数值列表")`

`end`
**行数 = 长度(矩阵)**

`if 类型(矩阵[0]) != "List" or 长度(矩阵[0]) == 0`

`return 失败("linalg.invalid_matrix", "矩阵每行必须是非空数值列表")`

`end`
**列数 = 长度(矩阵[0])**

**规范 = []**

**r = 0**

`while r < 行数`

**行 = 矩阵[r]**

`if 类型(行) != "List" or 长度(行) != 列数`

`return 失败("linalg.invalid_matrix", "矩阵各行列数必须一致")`

`end`
**新行 = []**

**c = 0**

`while c < 列数`

`if not 是数值(行[c])`

`return 失败("linalg.invalid_matrix", "矩阵元素必须均为数值")`

`end`
**新行 = list.append(新行, 小数(行[c]))**

**c = c + 1**

`end`
**规范 = list.append(规范, 新行)**

**r = r + 1**

`end`
`return 成功({rows: 行数, cols: 列数, data: 规范})`

## 形状

`params(矩阵)`

**校 = 校验矩阵(矩阵)**

`if not 校.ok`

`return 校`

`end`
`return 成功({rows: 校.value.rows, cols: 校.value.cols})`

## 零矩阵

`params(行数, 列数)`

**结果 = []**

**r = 0**

`while r < 行数`

**行 = []**

**c = 0**

`while c < 列数`

**行 = list.append(行, 0.0)**

**c = c + 1**

`end`
**结果 = list.append(结果, 行)**

**r = r + 1**

`end`
`return 结果`

## 单位矩阵

`params(阶数)`

**结果 = []**

**r = 0**

`while r < 阶数`

**行 = []**

**c = 0**

`while c < 阶数`

`if r == c`

**行 = list.append(行, 1.0)**

`else`
`if true`

**行 = list.append(行, 0.0)**

`end`
`end`
**c = c + 1**

`end`
**结果 = list.append(结果, 行)**

**r = r + 1**

`end`
`return 结果`

## 设置矩阵元

`params(矩阵, 目标行, 目标列, 值)`

**结果 = []**

**r = 0**

`while r < 长度(矩阵)`

`if r == 目标行`

**原行 = 矩阵[r]**

**新行 = []**

**c = 0**

`while c < 长度(原行)`

`if c == 目标列`

**新行 = list.append(新行, 值)**

`else`
`if true`

**新行 = list.append(新行, 原行[c])**

`end`
`end`
**c = c + 1**

`end`
**结果 = list.append(结果, 新行)**

`else`
`if true`

**结果 = list.append(结果, 矩阵[r])**

`end`
`end`
**r = r + 1**

`end`
`return 结果`

## 交换行

`params(矩阵, 行甲, 行乙)`

`if 行甲 == 行乙`

`return 矩阵`

`end`
**结果 = []**

**r = 0**

`while r < 长度(矩阵)`

`if r == 行甲`

**结果 = list.append(结果, 矩阵[行乙])**

`else`
`if r == 行乙`

**结果 = list.append(结果, 矩阵[行甲])**

`else`
`if true`

**结果 = list.append(结果, 矩阵[r])**

`end`
`end`
`end`
**r = r + 1**

`end`
`return 结果`

## 转置

`params(矩阵)`

**校 = 校验矩阵(矩阵)**

`if not 校.ok`

`return 校`

`end`
**a = 校.value.data**

**行数 = 校.value.rows**

**列数 = 校.value.cols**

**结果 = []**

**c = 0**

`while c < 列数`

**行 = []**

**r = 0**

`while r < 行数`

**行 = list.append(行, a[r][c])**

**r = r + 1**

`end`
**结果 = list.append(结果, 行)**

**c = c + 1**

`end`
`return 成功(结果)`

## 矩阵乘

`params(甲, 乙)`

**左 = 校验矩阵(甲)**

`if not 左.ok`

`return 左`

`end`
**右 = 校验矩阵(乙)**

`if not 右.ok`

`return 右`

`end`
`if 左.value.cols != 右.value.rows`

`return 失败("linalg.dimension_mismatch", "矩阵乘法维度不匹配")`

`end`
**a = 左.value.data**

**b = 右.value.data**

**m = 左.value.rows**

**k_len = 左.value.cols**

**n = 右.value.cols**

**结果 = []**

**i = 0**

`while i < m`

**行 = []**

**j = 0**

`while j < n`

**和 = 0.0**

**k = 0**

`while k < k_len`

**和 = 和 + a[i][k] * b[k][j]**

**k = k + 1**

`end`
**行 = list.append(行, 和)**

**j = j + 1**

`end`
**结果 = list.append(结果, 行)**

**i = i + 1**

`end`
`return 成功(结果)`

## 矩阵向量乘

`params(矩阵, 向量)`

**校 = 校验矩阵(矩阵)**

`if not 校.ok`

`return 校`

`end`
`if 类型(向量) != "List" or 长度(向量) != 校.value.cols`

`return 失败("linalg.dimension_mismatch", "矩阵列数与向量长度不匹配")`

`end`
**a = 校.value.data**

**结果 = []**

**r = 0**

`while r < 校.value.rows`

**和 = 0.0**

**c = 0**

`while c < 校.value.cols`

`if not 是数值(向量[c])`

`return 失败("linalg.invalid_vector", "向量元素必须均为数值")`

`end`
**和 = 和 + a[r][c] * 小数(向量[c])**

**c = c + 1**

`end`
**结果 = list.append(结果, 和)**

**r = r + 1**

`end`
`return 成功(结果)`

## 最大范数差

`params(甲, 乙)`

计算两个同形矩阵的逐元素最大绝对差，用于分解与求解残差验证。

**左 = 校验矩阵(甲)**

`if not 左.ok`

`return 左`

`end`
**右 = 校验矩阵(乙)**

`if not 右.ok`

`return 右`

`end`
`if 左.value.rows != 右.value.rows or 左.value.cols != 右.value.cols`

`return 失败("linalg.dimension_mismatch", "残差比较矩阵维度必须相同")`

`end`
**最大差 = 0.0**

**r = 0**

`while r < 左.value.rows`

**c = 0**

`while c < 左.value.cols`

**差 = 绝对值(左.value.data[r][c] - 右.value.data[r][c])**

`if 差 > 最大差`

**最大差 = 差**

`end`
**c = c + 1**

`end`
**r = r + 1**

`end`
`return 成功(最大差)`

## LU分解

`params(矩阵)`

对可逆方阵执行列主元 LU 分解（满足 P * A = L * U），返回 {P, L, U, perm, swaps, det}。
非方阵返回 linalg.not_square，奇异矩阵返回 linalg.singular_matrix。

**校 = 校验矩阵(矩阵)**

`if not 校.ok`

`return 校`

`end`
`if 校.value.rows != 校.value.cols`

`return 失败("linalg.not_square", "LU 分解要求方阵")`

`end`
**n = 校.value.rows**

**u = 校.value.data**

**l = 单位矩阵(n)**

**p = 单位矩阵(n)**

**置换 = []**

**i = 0**

`while i < n`

**置换 = list.append(置换, i)**

**i = i + 1**

`end`
**交换次数 = 0**

**k = 0**

`while k < n`

**主行 = k**

**最大元 = 绝对值(u[k][k])**

**r = k + 1**

`while r < n`

**值 = 绝对值(u[r][k])**

`if 值 > 最大元`

**最大元 = 值**

**主行 = r**

`end`
**r = r + 1**

`end`
`if 最大元 <= 0.000000000001`

`return 失败("linalg.singular_matrix", "矩阵奇异或接近奇异，无法完成 LU 分解")`

`end`
`if 主行 != k`

**u = 交换行(u, k, 主行)**

**p = 交换行(p, k, 主行)**

**新置 = []**

**idx = 0**

`while idx < n`

`if idx == k`

**新置 = list.append(新置, 置换[主行])**

`else`
`if idx == 主行`

**新置 = list.append(新置, 置换[k])**

`else`
`if true`

**新置 = list.append(新置, 置换[idx])**

`end`
`end`
`end`
**idx = idx + 1**

`end`
**置换 = 新置**

**col = 0**

`while col < k`

**暂 = l[k][col]**

**l = 设置矩阵元(l, k, col, l[主行][col])**

**l = 设置矩阵元(l, 主行, col, 暂)**

**col = col + 1**

`end`
**交换次数 = 交换次数 + 1**

`end`
**r = k + 1**

`while r < n`

**因子 = u[r][k] / u[k][k]**

**l = 设置矩阵元(l, r, k, 因子)**

**u = 设置矩阵元(u, r, k, 0.0)**

**c = k + 1**

`while c < n`

**u = 设置矩阵元(u, r, c, u[r][c] - 因子 * u[k][c])**

**c = c + 1**

`end`
**r = r + 1**

`end`
**k = k + 1**

`end`
**行列式 = 1.0**

`if 交换次数 % 2 == 1`

**行列式 = -1.0**

`end`
**i = 0**

`while i < n`

**行列式 = 行列式 * u[i][i]**

**i = i + 1**

`end`
`return 成功({P: p, L: l, U: u, perm: 置换, swaps: 交换次数, det: 行列式})`

## 用LU求解

`params(分解, 右端向量)`

复用 LU 分解结果求解 A * x = b，返回 {ok: true, value: List<Float>}。

`if 类型(分解) != "Map" or not map.has(分解, "L") or not map.has(分解, "U") or not map.has(分解, "perm")`

`return 失败("linalg.invalid_factor", "需要有效的 LU 分解结果")`

`end`
**l = 分解.L**

**u = 分解.U**

**置换 = 分解.perm**

**n = 长度(l)**

`if 类型(右端向量) != "List" or 长度(右端向量) != n`

`return 失败("linalg.dimension_mismatch", "右端向量长度与矩阵阶数不匹配")`

`end`
**pb = []**

**i = 0**

`while i < n`

**val = 右端向量[置换[i]]**

`if not 是数值(val)`

`return 失败("linalg.invalid_vector", "右端向量元素必须均为数值")`

`end`
**pb = list.append(pb, 小数(val))**

**i = i + 1**

`end`
**y = []**

**i = 0**

`while i < n`

**和 = pb[i]**

**j = 0**

`while j < i`

**和 = 和 - l[i][j] * y[j]**

**j = j + 1**

`end`
**y = list.append(y, 和)**

**i = i + 1**

`end`
**x = []**

**i = 0**

`while i < n`

**x = list.append(x, 0.0)**

**i = i + 1**

`end`
**i = n - 1**

`while i >= 0`

**和 = y[i]**

**j = i + 1**

`while j < n`

**和 = 和 - u[i][j] * x[j]**

**j = j + 1**

`end`
**xi = 和 / u[i][i]**

**新x = []**

**k = 0**

`while k < n`

`if k == i`

**新x = list.append(新x, xi)**

`else`
`if true`

**新x = list.append(新x, x[k])**

`end`
`end`
**k = k + 1**

`end`
**x = 新x**

**i = i - 1**

`end`
`return 成功(x)`

## 解线性方程

`params(矩阵, 右端向量)`

**分 = LU分解(矩阵)**

`if not 分.ok`

`return 分`

`end`
`return 用LU求解(分.value, 右端向量)`

## QR分解

`params(矩阵)`

使用改进 Gram-Schmidt 对列满秩矩阵（m >= n）执行 QR 分解，返回 {Q, R}。
行数小于列数返回 linalg.dimension_mismatch，列线性相关返回 linalg.rank_deficient。

**校 = 校验矩阵(矩阵)**

`if not 校.ok`

`return 校`

`end`
**m = 校.value.rows**

**n = 校.value.cols**

`if m < n`

`return 失败("linalg.dimension_mismatch", "QR 分解要求行数不少于列数")`

`end`
**a = 校.value.data**

**v表 = []**

**j = 0**

`while j < n`

**列 = []**

**i = 0**

`while i < m`

**列 = list.append(列, a[i][j])**

**i = i + 1**

`end`
**v表 = list.append(v表, 列)**

**j = j + 1**

`end`
**q列表 = []**

**r = 零矩阵(n, n)**

**j = 0**

`while j < n`

**v = v表[j]**

**k = 0**

`while k < j`

**qk = q列表[k]**

**点积 = 0.0**

**i = 0**

`while i < m`

**点积 = 点积 + qk[i] * v[i]**

**i = i + 1**

`end`
**r = 设置矩阵元(r, k, j, 点积)**

**新v = []**

**i = 0**

`while i < m`

**新v = list.append(新v, v[i] - 点积 * qk[i])**

**i = i + 1**

`end`
**v = 新v**

**k = k + 1**

`end`
**范数平 = 0.0**

**i = 0**

`while i < m`

**范数平 = 范数平 + v[i] * v[i]**

**i = i + 1**

`end`
**范数 = 平方根(范数平)**

`if 范数 <= 0.000000000001`

`return 失败("linalg.rank_deficient", "矩阵列线性相关，无法完成满秩 QR 分解")`

`end`
**r = 设置矩阵元(r, j, j, 范数)**

**qj = []**

**i = 0**

`while i < m`

**qj = list.append(qj, v[i] / 范数)**

**i = i + 1**

`end`
**q列表 = list.append(q列表, qj)**

**j = j + 1**

`end`
**q = 零矩阵(m, n)**

**j = 0**

`while j < n`

**i = 0**

`while i < m`

**q = 设置矩阵元(q, i, j, q列表[j][i])**

**i = i + 1**

`end`
**j = j + 1**

`end`
`return 成功({Q: q, R: r})`
