---
import:
  foreign_tools: "@foreign"
---

# @exec bash-provider

## @knowledge bash 换行输出

```bash
printf 'a\nb\r\n'
```

## main

`params()`

Bash Provider 的原始输出保留完整换行，文本帮助函数只处理末尾一个终止符。

**原始 = foreign_tools.运行(ref("#bash-换行输出"), None)**

`return {status: 原始.status, raw: 原始.stdout, stripped: foreign_tools.去尾换行(原始.stdout), lines: foreign_tools.按行(原始.stdout)}`
