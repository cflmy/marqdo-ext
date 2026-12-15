---
import:
  foreign_tools: "@foreign"
---

# @exec pwsh-provider

## @knowledge pwsh 翻倍

```pwsh
$request = [Console]::In.ReadToEnd() | ConvertFrom-Json
$value = [int]$request.input.entries.n.decimal
$json = @{ type = "int"; decimal = ($value * 2).ToString() } | ConvertTo-Json -Compress
[Console]::Out.Write($json)
```

## main

`params()`

PowerShell 7 Provider 使用同一个类型化 Wire 边界。

**值 = foreign_tools.调用(ref("#pwsh-翻倍"), {"n": 21})**

`return 值`
