# @exec guidance

把 CLI 已经产生的稳定错误码映射为可操作说明。这里不重试、不授权、不改写原始
错误；它只帮助调用者理解当前缺少什么以及下一步检查什么。

## 已知

`params(代码)`

`if 代码 == "permission.denied"`

`return {ok: true, value: {code: 代码, reason: "本次运行没有获得外联执行授权。", next: "由维护者在明确审查后追加 --allow-foreign；文档或项目能力的声明不会自动授权。"}}`

`end`

`if 代码 == "kernel.unavailable"`

`return {ok: true, value: {code: 代码, reason: "当前环境找不到所需的 Provider 解释器。", next: "确认解释器已安装并在 PATH 中；自定义解释器使用 --kernel 显式注册绝对路径 Descriptor；不要为此自动下载运行时。"}}`

`end`

`if 代码 == "foreign.failure"`

`return {ok: true, value: {code: 代码, reason: "外部进程失败或 stdout 不是唯一的合法类型值。", next: "检查 stderr 与真实退出码；foreign.run 读取原始输出，foreign.call 要求 stdout 恰好一个 wire 值，日志必须写入 stderr。"}}`

`end`

`if 代码 == "resource.exhausted"`

`return {ok: true, value: {code: 代码, reason: "外部进程超出时间或输出预算。", next: "缩小输出、拆分任务或减少工作量；预算由宿主检查，文档不能自行放宽。"}}`

`end`

`if 代码 == "foreign.invalid_task"`

`return {ok: true, value: {code: 代码, reason: "任务列表或逐项调用的结构不合法，尚未启动外部进程。", next: "按返回的 index 修正为 {code: ref(\"#代码块\"), input: 值}；缺省 input 会在校验后统一为 None。"}}`

`end`

`if 代码 == "host.error"`

`return {ok: true, value: {code: 代码, reason: "宿主无法启动外部进程或读写其管道。", next: "核对解释器可执行文件、权限、临时目录与系统资源；保留原始 message，修复后按任务重新核对副作用再执行。"}}`

`end`

`if 代码 == "foreign.invalid_comparison"`

`return {ok: true, value: {code: 代码, reason: "比较记录的两侧不是 List，非法输入未参与比较。", next: "把两侧都构造为调用方已脱敏的 List；正常内容不同会返回 ok:false 且 index>=0，不要把它当成输入类型错误。本函数不验证旧 oracle journal 的完整结构。"}}`

`end`

`return {ok: false, code: "foreign.unknown_error", message: "未收录的错误码；保留原始错误码与 stderr，不要猜测修复方式。"}`

## 错误指引

`params(代码)`

`return 已知(代码)`
