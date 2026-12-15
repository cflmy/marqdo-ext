---
import:
  foreign_tools: "@foreign"
---

# @exec node-provider

## @knowledge node 原始输出

```javascript
process.stdout.write("node-ok");
```

## @knowledge node 大整数翻倍

```javascript
const fs = require("node:fs");
const request = JSON.parse(fs.readFileSync(0, "utf8"));
const value = BigInt(request.input.decimal) * 2n;
process.stdout.write(JSON.stringify({type: "int", decimal: String(value)}));
```

## main

`params()`

Node Provider 支持原始输出和保持大整数精度的类型化调用。

**原始 = foreign_tools.运行(ref("#node-原始输出"), None)**

**大值 = foreign_tools.调用(ref("#node-大整数翻倍"), 9007199254740993)**

`return {status: 原始.status, stdout: 原始.stdout, big: 大值}`
