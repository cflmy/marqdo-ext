
# @exec math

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

`if not 是数值(值)`

`return 失败("math.invalid_input", "绝对值参数必须是数值")`

`end`
`if 值 < 0`

`return 成功(0 - 值)`

`end`
`return 成功(值)`

## 最小值

`params(甲, 乙)`

`if not 是数值(甲) or not 是数值(乙)`

`return 失败("math.invalid_input", "比较参数必须是数值")`

`end`
`if 甲 <= 乙`

`return 成功(甲)`

`end`
`return 成功(乙)`

## 最大值

`params(甲, 乙)`

`if not 是数值(甲) or not 是数值(乙)`

`return 失败("math.invalid_input", "比较参数必须是数值")`

`end`
`if 甲 >= 乙`

`return 成功(甲)`

`end`
`return 成功(乙)`

## 夹紧

`params(值, 下界, 上界)`

把数值限制在 [下界, 上界] 区间内；下界大于上界返回 math.invalid_bounds。

`if not 是数值(值) or not 是数值(下界) or not 是数值(上界)`

`return 失败("math.invalid_input", "夹紧参数必须均为数值")`

`end`
`if 下界 > 上界`

`return 失败("math.invalid_bounds", "下界不能大于上界")`

`end`
`if 值 < 下界`

`return 成功(下界)`

`end`
`if 值 > 上界`

`return 成功(上界)`

`end`
`return 成功(值)`

## 平方根

`params(值)`

使用牛顿迭代计算非负数的 IEEE 754 平方根；负数返回 math.domain_error。

`if not 是数值(值)`

`return 失败("math.invalid_input", "平方根参数必须是数值")`

`end`
`if 值 < 0`

`return 失败("math.domain_error", "平方根定义域要求输入大于等于 0")`

`end`
`if 值 == 0`

`return 成功(0.0)`

`end`
**x = 小数(值)**

**g = x**

`if g < 1.0`

**g = 1.0**

`end`
**步 = 0**

`while 步 < 80`

**下一 = (g + x / g) / 2.0**

**差 = 下一 - g**

`if 差 < 0`

**差 = 0.0 - 差**

`end`
**g = 下一**

`if 差 <= 0.000000000000001 * g`

**步 = 80**

`else`
`if true`

**步 = 步 + 1**

`end`
`end`
`end`
`return 成功(g)`

## 校验样本

`params(列表)`

`if 类型(列表) != "List"`

`return 失败("math.invalid_sample", "样本必须是数值列表")`

`end`
`if 长度(列表) == 0`

`return 失败("math.empty_sample", "样本不能为空")`

`end`
**下标 = 0**

`while 下标 < 长度(列表)`

`if not 是数值(列表[下标])`

`return 失败("math.invalid_sample", "样本中存在非数值元素")`

`end`
**下标 = 下标 + 1**

`end`
`return 成功(列表)`

## 求和

`params(列表)`

`if 类型(列表) != "List"`

`return 失败("math.invalid_sample", "输入必须是数值列表")`

`end`
**总 = 0**

**下标 = 0**

`while 下标 < 长度(列表)`

`if not 是数值(列表[下标])`

`return 失败("math.invalid_sample", "列表中存在非数值元素")`

`end`
**总 = 总 + 列表[下标]**

**下标 = 下标 + 1**

`end`
`return 成功(总)`

## 均值

`params(列表)`

计算非空数值样本的算术平均值（Float）；空样本返回 math.empty_sample。

**校 = 校验样本(列表)**

`if not 校.ok`

`return 校`

`end`
**总 = 0.0**

**下标 = 0**

`while 下标 < 长度(列表)`

**总 = 总 + 小数(列表[下标])**

**下标 = 下标 + 1**

`end`
`return 成功(总 / 小数(长度(列表)))`

## 插入有序数

`params(已排, 值)`

**新表 = []**

**已插 = false**

**下标 = 0**

`while 下标 < 长度(已排)`

**当前 = 已排[下标]**

`if not 已插 and 当前 > 值`

**新表 = list.append(新表, 值)**

**新表 = list.append(新表, 当前)**

**已插 = true**

`else`
`if true`

**新表 = list.append(新表, 当前)**

`end`
`end`
**下标 = 下标 + 1**

`end`
`if not 已插`

**新表 = list.append(新表, 值)**

`end`
`return 新表`

## 中位数

`params(列表)`

计算非空数值样本的中位数（偶数项取中间两项均值）；空样本返回 math.empty_sample。

**校 = 校验样本(列表)**

`if not 校.ok`

`return 校`

`end`
**已排 = []**

**下标 = 0**

`while 下标 < 长度(列表)`

**已排 = 插入有序数(已排, 小数(列表[下标]))**

**下标 = 下标 + 1**

`end`
**n = 长度(已排)**

**中 = n // 2**

`if n % 2 == 1`

`return 成功(已排[中])`

`end`
`return 成功((已排[中 - 1] + 已排[中]) / 2.0)`

## 方差

`params(列表, 样本 = true)`

计算数值样本方差：样本=true 为无偏样本方差（分母 n-1，n<2 返回 math.insufficient_samples）；
样本=false 为总体方差（分母 n）。空样本返回 math.empty_sample。

`if 类型(样本) != "Bool"`

`return 失败("math.invalid_options", "参数 样本 必须是 Bool")`

`end`
**校 = 校验样本(列表)**

`if not 校.ok`

`return 校`

`end`
**n = 长度(列表)**

`if 样本 and n < 2`

`return 失败("math.insufficient_samples", "样本方差至少需要 2 个观测值；若需总体方差请传 样本=false")`

`end`
**均 = 均值(列表).value**

**平方和 = 0.0**

**下标 = 0**

`while 下标 < n`

**差 = 小数(列表[下标]) - 均**

**平方和 = 平方和 + 差 * 差**

**下标 = 下标 + 1**

`end`
**分母 = 小数(n)**

`if 样本`

**分母 = 小数(n - 1)**

`end`
`return 成功(平方和 / 分母)`

## 标准差

`params(列表, 样本 = true)`

计算标准差（样本=true 为样本标准差，样本=false 为总体标准差）。

**方 = 方差(列表, 样本)**

`if not 方.ok`

`return 方`

`end`
`return 平方根(方.value)`
