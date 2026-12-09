# Provider：Bash

## @knowledge 适用范围

CLI 内置 `bash` Provider，代码围栏标签为 `bash`。Linux/macOS 使用系统或在 PATH
中显式安装的 Bash；Windows 仅在已安装 Git Bash/WSL 时可选，当前不作为已验证目标。
Bash 是完成工程自动化最直接的方式；本包不追加隐藏命令，也不改写脚本源码。

## @knowledge 检查解释器

```sh
bash --version
```

## @knowledge 原始运行

`foreign.run` 保持原始输出与真实退出码；普通日志不需要包装成 JSON。失败传播由脚本
作者显式声明：

```bash
set -euo pipefail
git --version
```

```markdown
**结果 = foreign_tools.运行(ref("#git-版本"), None)**
```

## @knowledge 类型化调用

若需要 `foreign.call`，脚本必须在 stdout 恰好输出一个 wire 值，日志写入 stderr：

```bash
cat >/dev/null
printf 'log\n' >&2
printf '%s' '{"type":"int","decimal":"7"}'
```

## @knowledge 环境与授权

子进程环境默认清空，仅保留 `PATH` 与显式授权变量；需要 `HOME`、`GH_CONFIG_DIR`
等变量时由维护者按名称授权并确认不会泄漏秘密。程序必须由
`--allow-process bash` 一类精确授权放行。

## @knowledge 常见失败

- `kernel.unavailable`：未找到 `bash`；安装 Bash 并确认 PATH。
- `foreign.failure`：脚本非零退出、stdout 污染或退出码非零。
- `resource.exhausted`：超出时间或输出预算；这是宿主预算，不是脚本可控的放宽项。
