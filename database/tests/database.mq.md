---
import:
  db: "@database"
---

# @exec database_test

## main

**绑 = db.绑定SQL("SELECT id, name FROM users WHERE name = ? AND active = ?", ["alice' OR '1'='1", true])**

**参数错 = db.绑定SQL("SELECT * FROM users WHERE id = ?", [1, 2])**

**多语句 = db.绑定SQL("SELECT * FROM users WHERE id = ?; DROP TABLE users", [1])**

**连0 = db.新建连接("web-db").value**

**连1 = db.建表(连0, "users", ["id", "email", "name"], ["email"]).value**

**提交结果 = db.原子执行事务(连1, [{op: "insert", table: "users", row: {id: 1, email: "a@example.com", name: "Alice"}}])**

**连2 = 提交结果.value.db**

**回滚结果 = db.原子执行事务(连2, [{op: "insert", table: "users", row: {id: 2, email: "b@example.com", name: "Bob"}}, {op: "insert", table: "users", row: {id: 3, email: "a@example.com", name: "Dup"}}])**

**连3 = 回滚结果.db**

**全查 = db.参数化查询(连3, "users", "SELECT * FROM users", [], {})**

**注入查 = db.参数化查询(连3, "users", "SELECT * FROM users WHERE email = ?", ["a@example.com' OR '1'='1"], {email: "a@example.com' OR '1'='1"})**

**空回滚 = db.回滚事务(连3)**

`return {绑定SQL: 绑.value.rendered_sql, 参数错码: 参数错.code, 多语句码: 多语句.code, 回滚标志: 回滚结果.rolled_back, 回滚码: 回滚结果.code, 事务后行数: 全查.value.count, 注入命中数: 注入查.value.count, 空回滚码: 空回滚.code}`
