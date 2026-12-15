# 故障排查

## @knowledge 稳定错误码

| 错误码 | 含义 | 下一步 |
|---|---|---|
| `permission.denied` | 当前操作未授权 | 先确认失败操作。Foreign 由维护者审查后显式授予 `--allow-foreign`。进程资源另查 `--allow-process PROGRAM` 与环境授权，见[安全边界](SECURITY.mq.md)。 |
| `kernel.unavailable` | 缺少解释器或 Provider 完整性验证失败 | 按原始诊断核对标签、PATH 或固定摘要。自定义解释器用 `--kernel` 指向描述文件，入口须为绝对路径。摘要不符时先停止并核对可信来源。 |
| `ext.kernel_load_failed` | `--kernel` 描述文件加载或注册失败 | 读原始原因：语言标签重复时改用唯一标签；摘要/环境不一致时核对固定文件；描述文件无效时按实际字段修复。不要删除摘要或隐式回退到其他 Provider。 |
| `foreign.failure` | 非零退出或 stdout 不是唯一 wire 值 | 检查 stderr、退出码与 stdout 污染；日志写入 stderr，`call` 只输出一个 wire 值 |
| `resource.exhausted` | 超出时间或输出预算 | 缩小输出、拆分任务；预算由宿主检查 |
| `foreign.invalid_task` | 任务结构无效 | 按返回的 `index` 修正为 `{code: ref("#代码块"), input: 值}` |
| `foreign.invalid_comparison` | 比较记录的两侧不都是 List | 把两侧都构造为调用方已脱敏的 List；正常内容不同会返回 `ok:false` 且 `index>=0`，不是输入类型错误。本函数不验证旧 oracle journal 的完整结构。 |
| `host.error` | 宿主无法启动进程或读写管道 | 核对解释器可执行文件、权限、临时目录与系统资源；保留原始 message，修复后按任务重新核对副作用。 |
| `runtime.unknown_field` | 读取不存在的 Map 字段 | 当前校验器已把缺省 `input` 统一为 `None`，本包批量不再读取缺失字段；若仍出现，核对是否绕过校验器或使用旧自定义封装，保留字段名与调用点。 |
| `foreign.unknown_error` | 未收录的错误码 | 保留原始错误码与 stderr，不要猜测修复 |

## @knowledge 类型化调用失败

`foreign.call` 要求 stdout 恰好一个合法 wire 值。常见原因：

1. 脚本把日志写到了 stdout；改写到 stderr。
2. 输出了普通 JSON 而不是 type-tagged wire 值；使用 `{"type":"int","decimal":"7"}`
   一类格式。
3. 脚本非零退出；先修脚本，再用 `运行` 查看真实 stderr 与退出码。

空 stdout 不是 None：要在脚本中显式输出 `{"type":"none"}`。原始运行允许空输出且
返回 `status="success"`；类型化调用遇到空 stdout 报 `foreign.failure`。

## @knowledge 批量与超时

- `批量运行` 的顺序不等于并发，非零退出和超时会保留为结果列表中的真实状态；
  解释器缺失等基础设施错误会中止整批。
- `逐项调用` 只返回全部成功的有序结果，首错立即中止且不回滚前序副作用；它不是
  全部结束再报错的旧 `call_many`。需要全收集时先核对[迁移指南](MIGRATION.md)。
- 原始运行超时得到 `status="timed_out"`，退出码可能为 None；类型化调用超时报
  `resource.exhausted`。不要用进程退出码替代子进程状态。

## @knowledge 比较记录

`比较记录` 只做调用方传入的脱敏 List 比较，不读取当前 Observation，不重放外部
操作，也不验证旧 oracle journal 的 channel、index、value 结构。两侧必须都是 List；
否则在任何长度、索引或相等性比较之前返回 `foreign.invalid_comparison`、`index=-1`
和 `details` 类型事实。正常内容不同返回 `ok=false` 与有效 `index`，两者必须区分。
该函数是纯数据操作，不需要 `--allow-foreign`。

## @knowledge 找不到程序

`process.not_found` 表示授予的程序文本没有解析到可执行文件。确认安装位置、文件模式
与 `PATH`，并用精确的 `--allow-process` 文本重新调用；不要用 shell 字符串拼接。

## @knowledge 任务一直运行

`process.wait_timeout` 只表示等待预算到期，任务仍在运行。读取 `process.status` /
`process.output`，必要时再次等待或用 `process.cancel` 终止进程组，最后
`process.close` 释放句柄。

## @knowledge 独立程序任务

`process.spawn` 和 `process.*` 任务操作只用于显式授权的独立程序，不需要
`--allow-foreign`，也不经过 Foreign Wire。等待超时后先读 status/output，再决定继续
等待、cancel 或 close；重复 close 会报 `resource.closed`。它们不能替代 Foreign
内核的并发 `run_many`/`call_many`，后者仍受 CLI 提案约束。

## @knowledge 自定义 Provider 不可用或拒绝加载

不传 `--kernel` 时自定义标签不会从项目配置或环境变量隐式注册。摘要篡改、固定环境
失配或语言标签与内置 Provider 重复会在注册/执行前失败，不启动 Provider。没有
`--allow-foreign` 时即使描述文件合法也会在权限检查处拒绝，不能依赖 Provider 自身
做授权。
