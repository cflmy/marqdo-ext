---
import:
  foreign_tools: "@foreign"
---

# @exec node-call

## @knowledge Node 版本

```javascript
process.stdout.write(process.version);
```

## main

`params()`

用原始运行读取 Node 版本；普通日志不需要包装成 JSON。

**结果 = foreign_tools.运行(ref("#node-版本"), None)**

`return 结果`
