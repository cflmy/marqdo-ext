---
import:
  foreign_tools: "@foreign"
---

# @exec bash-run

## @knowledge bash 输出

```bash
printf 'bash-ok\n'
```

## main

`params()`

在已授权的 Bash Provider 中读取标准输出；该操作不下载软件，也不修改文件。

**结果 = foreign_tools.运行(ref("#bash-输出"), None)**

`return 结果`
