# 故障排查

## @knowledge 稳定错误码

| 错误码 | 含义 | 下一步 |
|---|---|---|
| `permission.denied` | 未获得外联或程序/环境授权 | 由维护者审查后追加 `--allow-foreign`、`--allow-process PROGRAM` 或 `--allow-env NAME` |
| `kernel.unavailable` | 找不到 Provider 解释器 | 安装解释器并确认 PATH；自定义解释器用 `--kernel` 注册绝对路径 Descriptor |
| `foreign.failure` | 非零退出或 stdout 不是唯一 wire 值 | 检查 stderr、退出码与 stdout 污染；日志写入 stderr，`call` 只输出一个 wire 值 |
| `resource.exhausted` | 超出时间或输出预算 | 缩小输出、拆分任务；预算由宿主检查 |
| `foreign.invalid_task` | 任务结构无效 | 按返回的 `index` 修正为 `{code: ref("#代码块"), input: 值}` |
| `foreign.unknown_error` | 未收录的错误码 | 保留原始错误码与 stderr，不要猜测修复 |

## @knowledge 类型化调用失败

`foreign.call` 要求 stdout 恰好一个合法 wire 值。常见原因：

1. 脚本把日志写到了 stdout；改写到 stderr。
2. 输出了普通 JSON 而不是 type-tagged wire 值；使用 `{"type":"int","decimal":"7"}`
   一类格式。
3. 脚本非零退出；先修脚本，再用 `运行` 查看真实 stderr 与退出码。

## @knowledge 找不到程序

`process.not_found` 表示授予的程序文本没有解析到可执行文件。确认安装位置、文件模式
与 `PATH`，并用精确的 `--allow-process` 文本重新调用；不要用 shell 字符串拼接。

## @knowledge 任务一直运行

`process.wait_timeout` 只表示等待预算到期，任务仍在运行。读取 `process.status` /
`process.output`，必要时再次等待或用 `process.cancel` 终止进程组，最后
`process.close` 释放句柄。
