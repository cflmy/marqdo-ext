---
import:
  foreign_tools: "@foreign"
---

# @exec powershell-provider

## @knowledge powershell 翻倍

```powershell
$request = [Console]::In.ReadToEnd() | ConvertFrom-Json
$value = [int]$request.input.entries.n.decimal
$json = @{ type = "int"; decimal = ($value * 2).ToString() } | ConvertTo-Json -Compress
[Console]::Out.Write($json)
```

## main

`params()`

Windows PowerShell 5.1 Provider 与 PowerShell 7 是独立标签和独立验收路径。

**值 = foreign_tools.调用(ref("#powershell-翻倍"), {"n": 21})**

`return 值`
