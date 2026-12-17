# @exec database

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## 合法标识符

`params(名称)`

`if 类型(名称) != "Text" or 名称 == ""`

`return false`

`end`
**点 = text.codepoints(名称)**

**首 = 点[0]**

**首合法 = (首 >= 65 and 首 <= 90) or (首 >= 97 and 首 <= 122) or 首 == 95**

`if not 首合法`

`return false`

`end`
**i = 1**

`while i < 长度(点)`

**c = 点[i]**

**合 = (c >= 65 and c <= 90) or (c >= 97 and c <= 122) or (c >= 48 and c <= 57) or c == 95**

`if not 合`

`return false`

`end`
**i = i + 1**

`end`
`return true`

## 列表包含

`params(列表, 目标)`

**i = 0**

`while i < 长度(列表)`

`if 列表[i] == 目标`

`return true`

`end`
**i = i + 1**

`end`
`return false`

## 转义SQL文本

`params(内容)`

**点 = text.codepoints(内容)**

**结果 = "'"**

**i = 0**

`while i < 长度(点)`

**c = 点[i]**

`if c == 39`

**结果 = 结果 + "''"**

`else`
`if true`

**结果 = 结果 + text.from_codepoint(c)**

`end`
`end`
**i = i + 1**

`end`
`return 结果 + "'"`

## 编码SQL参数

`params(值)`

**类 = 类型(值)**

`if 类 == "None"`

`return 成功("NULL")`

`end`
`if 类 == "Bool"`

`if 值`

`return 成功("1")`

`end`
`return 成功("0")`

`end`
`if 类 == "Int" or 类 == "Float"`

`return 成功(文本(值))`

`end`
`if 类 == "Text"`

`return 成功(转义SQL文本(值))`

`end`
`return 失败("db.invalid_param_type", "SQL 参数仅支持 None/Bool/Int/Float/Text，不支持: " + 类)`

## 绑定SQL

`params(模板, 参数列表)`

严格绑定位置占位符 ?：
1. 忽略单引号字符串字面量内部的 ? 与分号；
2. 拒绝单语句后的多语句拼接（db.multi_statement_rejected）；
3. 校验占位符数与参数个数严格一致（db.param_count_mismatch）；
4. 参数值按类型安全字面量编码，文本中的单引号双写转义，杜绝 SQL 注入。

`if 类型(模板) != "Text" or 模板 == ""`

`return 失败("db.invalid_sql", "SQL 模板必须是非空文本")`

`end`
`if 类型(参数列表) != "List"`

`return 失败("db.invalid_params", "SQL 参数必须是列表")`

`end`
**点 = text.codepoints(模板)**

**总长 = 长度(点)**

**在串内 = false**

**见分号 = false**

**参数序号 = 0**

**输出 = ""**

**i = 0**

`while i < 总长`

**c = 点[i]**

`if 在串内`

**输出 = 输出 + text.from_codepoint(c)**

`if c == 39`

`if i + 1 < 总长 and 点[i + 1] == 39`

**输出 = 输出 + "'"**

**i = i + 1**

`else`
`if true`

**在串内 = false**

`end`
`end`
`end`
`else`
`if 见分号`

`if c != 32 and c != 9 and c != 10 and c != 13`

`return 失败("db.multi_statement_rejected", "拒绝多语句 SQL 拼接")`

`end`
**输出 = 输出 + text.from_codepoint(c)**

`else`
`if c == 39`

**在串内 = true**

**输出 = 输出 + "'"**

`else`
`if c == 59`

**见分号 = true**

**输出 = 输出 + ";"**

`else`
`if c == 63`

`if 参数序号 >= 长度(参数列表)`

`return 失败("db.param_count_mismatch", "SQL 占位符数量多于传入参数")`

`end`
**编 = 编码SQL参数(参数列表[参数序号])**

`if not 编.ok`

`return 编`

`end`
**输出 = 输出 + 编.value**

**参数序号 = 参数序号 + 1**

`else`
`if true`

**输出 = 输出 + text.from_codepoint(c)**

`end`
`end`
`end`
`end`
`end`
`end`
**i = i + 1**

`end`
`if 在串内`

`return 失败("db.invalid_sql", "SQL 模板存在未闭合的字符串字面量")`

`end`
`if 参数序号 != 长度(参数列表)`

`return 失败("db.param_count_mismatch", "SQL 参数数量与占位符数量不一致")`

`end`
`return 成功({template: 模板, "params": 参数列表, param_count: 参数序号, rendered_sql: 输出})`

## 新建连接

`params(名称 = "memory")`

创建受控的确定性事务内存数据库连接（不触及宿主网络或未授权文件）。

`if 类型(名称) != "Text" or 名称 == ""`

`return 失败("db.invalid_name", "数据库连接名称必须是非空文本")`

`end`
`return 成功({name: 名称, tables: {}, in_tx: false, tx_snapshot: None, next_id: 1})`

## 校验连接

`params(连接)`

`if 类型(连接) != "Map" or not map.has(连接, "tables") or not map.has(连接, "in_tx")`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`return 成功(连接)`

## 建表

`params(连接, 表名, 列列表, 唯一列 = [])`

`if not 校验连接(连接).ok`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`if not 合法标识符(表名)`

`return 失败("db.invalid_identifier", "表名必须是合法 SQL 标识符")`

`end`
`if map.has(连接.tables, 表名)`

`return 失败("db.table_exists", "表已存在: " + 表名)`

`end`
`if 类型(列列表) != "List" or 长度(列列表) == 0`

`return 失败("db.invalid_schema", "列列表必须是非空标识符列表")`

`end`
`if 类型(唯一列) != "List"`

`return 失败("db.invalid_schema", "唯一列必须是列表")`

`end`
**i = 0**

`while i < 长度(列列表)`

`if not 合法标识符(列列表[i])`

`return 失败("db.invalid_identifier", "列名非法")`

`end`
**i = i + 1**

`end`
**j = 0**

`while j < 长度(唯一列)`

`if not 列表包含(列列表, 唯一列[j])`

`return 失败("db.invalid_schema", "唯一列必须属于已声明的列列表")`

`end`
**j = j + 1**

`end`
**表对象 = {columns: 列列表, unique: 唯一列, rows: []}**

**新表集 = map.set(连接.tables, 表名, 表对象)**

**新连 = map.set(连接, "tables", 新表集)**

`return 成功(新连)`

## 开始事务

`params(连接)`

`if not 校验连接(连接).ok`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`if 连接.in_tx`

`return 失败("db.tx_already_active", "当前连接已在事务中")`

`end`
**快照 = {tables: 连接.tables, next_id: 连接.next_id}**

**连1 = map.set(连接, "in_tx", true)**

**连2 = map.set(连1, "tx_snapshot", 快照)**

`return 成功(连2)`

## 提交事务

`params(连接)`

`if not 校验连接(连接).ok`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`if not 连接.in_tx`

`return 失败("db.no_active_tx", "当前没有活跃事务可提交")`

`end`
**连1 = map.set(连接, "in_tx", false)**

**连2 = map.set(连1, "tx_snapshot", None)**

`return 成功(连2)`

## 回滚事务

`params(连接)`

`if not 校验连接(连接).ok`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`if not 连接.in_tx or 连接.tx_snapshot == None`

`return 失败("db.no_active_tx", "当前没有活跃事务可回滚")`

`end`
**快照 = 连接.tx_snapshot**

**连1 = map.set(连接, "tables", 快照.tables)**

**连2 = map.set(连1, "next_id", 快照.next_id)**

**连3 = map.set(连2, "in_tx", false)**

**连4 = map.set(连3, "tx_snapshot", None)**

`return 成功(连4)`

## 插入行

`params(连接, 表名, 行映射)`

`if not 校验连接(连接).ok`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`if not map.has(连接.tables, 表名)`

`return 失败("db.table_not_found", "表不存在: " + 表名)`

`end`
`if 类型(行映射) != "Map"`

`return 失败("db.invalid_row", "插入行必须是 Map")`

`end`
**表 = map.get(连接.tables, 表名)**

**键表 = map.keys(行映射)**

**k = 0**

`while k < 长度(键表)`

`if not 列表包含(表.columns, 键表[k])`

`return 失败("db.unknown_column", "表中不存在列: " + 键表[k])`

`end`
**k = k + 1**

`end`
**u = 0**

`while u < 长度(表.unique)`

**uk = 表.unique[u]**

`if map.has(行映射, uk)`

**新值 = map.get(行映射, uk)**

**r = 0**

`while r < 长度(表.rows)`

**旧行 = 表.rows[r]**

`if map.has(旧行, uk) and map.get(旧行, uk) == 新值`

`return 失败("db.constraint_violation", "唯一约束冲突: " + uk)`

`end`
**r = r + 1**

`end`
`end`
**u = u + 1**

`end`
**新行集 = list.append(表.rows, 行映射)**

**新表 = map.set(表, "rows", 新行集)**

**新表集 = map.set(连接.tables, 表名, 新表)**

**连1 = map.set(连接, "tables", 新表集)**

**连2 = map.set(连1, "next_id", 连接.next_id + 1)**

`return 成功(连2)`

## 行匹配条件

`params(行, 过滤映射)`

**键表 = map.keys(过滤映射)**

**i = 0**

`while i < 长度(键表)`

**键 = 键表[i]**

`if not map.has(行, 键) or map.get(行, 键) != map.get(过滤映射, 键)`

`return false`

`end`
**i = i + 1**

`end`
`return true`

## 参数化查询

`params(连接, 表名, SQL模板, 参数列表, 过滤映射 = {})`

先严格绑定 SQL 模板与参数，再在受控表上按参数值精确匹配过滤行（注入文本仅作普通值比较）。

`if not 校验连接(连接).ok`

`return 失败("db.invalid_connection", "数据库连接对象无效")`

`end`
`if not map.has(连接.tables, 表名)`

`return 失败("db.table_not_found", "表不存在: " + 表名)`

`end`
`if 类型(过滤映射) != "Map"`

`return 失败("db.invalid_filter", "过滤条件必须是 Map")`

`end`
**绑 = 绑定SQL(SQL模板, 参数列表)**

`if not 绑.ok`

`return 绑`

`end`
**表 = map.get(连接.tables, 表名)**

**命中 = []**

**i = 0**

`while i < 长度(表.rows)`

**行 = 表.rows[i]**

`if 行匹配条件(行, 过滤映射)`

**命中 = list.append(命中, 行)**

`end`
**i = i + 1**

`end`
`return 成功({sql: 绑.value.rendered_sql, rows: 命中, count: 长度(命中)})`

## 原子执行事务

`params(连接, 操作列表)`

原子执行一批数据库操作（支持 op=insert）：全部成功则自动提交，任一步失败（如唯一约束冲突）立即回滚并返回回滚后的干净连接。

`if 类型(操作列表) != "List"`

`return 失败("db.invalid_ops", "事务操作列表必须是 List")`

`end`
**起 = 开始事务(连接)**

`if not 起.ok`

`return 起`

`end`
**当前 = 起.value**

**i = 0**

`while i < 长度(操作列表)`

**操作 = 操作列表[i]**

`if 类型(操作) != "Map" or not map.has(操作, "op")`

**回 = 回滚事务(当前)**

`return {ok: false, code: "db.invalid_op", message: "事务操作必须是包含 op 的 Map", rolled_back: true, db: 回.value}`

`end`
`if map.get(操作, "op") == "insert"`

**步 = 插入行(当前, map.get(操作, "table"), map.get(操作, "row"))**

`if not 步.ok`

**回 = 回滚事务(当前)**

`return {ok: false, code: 步.code, message: 步.message, rolled_back: true, db: 回.value}`

`end`
**当前 = 步.value**

`else`
`if true`

**回 = 回滚事务(当前)**

`return {ok: false, code: "db.unsupported_op", message: "不支持的事务操作: " + 文本(map.get(操作, "op")), rolled_back: true, db: 回.value}`

`end`
`end`
**i = i + 1**

`end`
**提 = 提交事务(当前)**

`if not 提.ok`

`return 提`

`end`
`return 成功({db: 提.value, applied: 长度(操作列表)})`
