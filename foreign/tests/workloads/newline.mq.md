---
import:
  foreign_tools: "@foreign"
---

# @exec newline

## main

`params()`

去尾换行只移除一个 LF 或 CRLF，按行保留连续空行与单独 CR。

**原始 = "a\nb\r\n"**

**单个 = foreign_tools.去尾换行("a\n")**

**双个 = foreign_tools.去尾换行("a\n\n")**

**回车 = foreign_tools.去尾换行("a\r\n")**

**单独 = foreign_tools.去尾换行("a\r")**

**拆行 = foreign_tools.按行(原始)**

**空行 = foreign_tools.按行("a\n\n")**

**无尾 = foreign_tools.按行("a\nb")**

**空串 = foreign_tools.按行("")**

**回行 = foreign_tools.按行("a\r")**

`return {raw: 原始, stripped: foreign_tools.去尾换行(原始), lf: 单个, twice: 双个, crlf: 回车, lone_cr: 单独, lines: 拆行, blanks: 空行, no_final: 无尾, empty: 空串, lone: 回行}`
