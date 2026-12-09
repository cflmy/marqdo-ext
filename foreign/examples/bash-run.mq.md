---
import:
  foreign_tools: "@foreign"
---

# @exec bash-run

## @knowledge Git 版本

```bash
set -euo pipefail
git --version
```

## main

`params()`

在已授权的 Bash Provider 中读取 Git 版本；该操作不下载软件，也不修改仓库。

**结果 = foreign_tools.运行(ref("#git-版本"), None)**

`return 结果`
