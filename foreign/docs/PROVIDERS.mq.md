# Provider 指引

## @knowledge 内置 Provider

| 代码围栏标签 | Provider | 解释器查找 | 已验证范围 |
|---|---|---|---|
| `python` / `python3` / `py` | python | `python3`，再 `python` | Linux x86_64 实际执行 |
| `javascript` / `js` / `node` / `nodejs` | javascript | `node` | Linux x86_64 实际执行 |
| `bash` | bash | `bash` | Linux x86_64 实际执行；macOS 同语义未在本候选运行 |
| `pwsh` | pwsh（PowerShell 7） | `pwsh` | 本候选主机未安装，UNVERIFIED |
| `powershell` | powershell（Windows PowerShell 5.1） | `powershell` / `powershell.exe` | 仅 Windows 注册，未在本候选运行 |

运行 `marqdo inspect --environment --json` 或实际调用可确认当前环境能力；缺失解释器时
得到 `kernel.unavailable`，提示安装与 PATH 检查，不会自动下载。

## @knowledge 选择原则

1. 已有命令行工具优先：能用 argv 直接跑的 Git、Cargo、gh、FFmpeg，不必写语言胶水。
2. 需要复杂数据处理时使用 Python/Node 的类型化 `foreign.call`。
3. 需要管道、条件与系统工具组合时使用 Bash 原始 `foreign.run`。
4. Windows 原生工具优先用 PowerShell；不要把 5.1 与 7 混为同一验收版本。

## @knowledge 固定环境

需要可复现环境时显式固定解释器绝对路径、`digest`、`environment_dir` 与
`environment_digest`；执行前复验失败必须在启动子进程前拒绝。详见
[providers/custom.mq.md](../providers/custom.mq.md)。

## @knowledge 不可用时的恢复

- 先确认可执行文件真实存在且可执行，再确认它在 `PATH` 中。
- 自定义解释器使用 `--kernel` 显式 Descriptor；不要修改全局注册规则。
- 确实缺少运行时且无法安装时，保留准确的安装命令或 `@knowledge` 步骤，标记
  `BLOCKED/UNVERIFIED`，不要伪造执行成功。
