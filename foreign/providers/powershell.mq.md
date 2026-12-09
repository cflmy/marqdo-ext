# Provider：PowerShell

## @knowledge 两个不同 Provider

CLI 把 PowerShell 7 与 Windows PowerShell 5.1 视为不同 Provider：

- 代码围栏 `pwsh` 选择 PowerShell 7，查找 `pwsh`；
- 代码围栏 `powershell` 只在 Windows 注册，选择 Windows PowerShell 5.1，查找
  `powershell` / `powershell.exe`。

标签不会静默回退到另一个主版本。Linux/macOS 只有在安装 PowerShell 7 后才可使用
`pwsh`；Windows PowerShell 5.1 是 Windows 原生目标。

## @knowledge 执行参数

适配器以固定参数 `-NoLogo -NoProfile -NonInteractive -File <私有脚本>` 启动，不拼接
用户数据为 `-Command` 字符串，也不放宽系统脚本执行策略。脚本作者负责
`$ErrorActionPreference` 与退出码。

## @knowledge 示例

```powershell
$ErrorActionPreference = 'Stop'
git --version
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
```

```markdown
**结果 = foreign_tools.运行(ref("#powershell-脚本"), None)**
```

## @knowledge 常见失败

- `kernel.unavailable`：对应主版本未安装或不在 PATH。
- `foreign.failure`：脚本抛出未处理错误或以非零码退出。
- 非 ASCII 源码在 Windows PowerShell 5.1 下可能需要 BOM；当前适配器写入无 BOM
  UTF-8，Windows 原生 lane 证据未运行即 `UNVERIFIED`。
