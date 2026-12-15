# Provider：自定义解释器

## @knowledge 何时需要

需要的语言或固定环境不在内置 Provider 中时，使用外部 `KernelDescriptor`。它不是
第二套注册表：仍由同一个 `KernelRegistry` 校验、摘要核对并在每次执行前复验。外部
Provider 的入口必须是绝对路径的可执行文件，并声明程序 SHA-256。

## @knowledge Descriptor 示例

```json
{
  "provider_id": "julia",
  "languages": ["julia"],
  "wire_version": 1,
  "entrypoint": "/opt/julia/bin/julia",
  "digest": "<64 lowercase hex sha256 of the entrypoint>",
  "builtin": false
}
```

计算摘要：

```sh
sha256sum /opt/julia/bin/julia
```

注册并运行：

```sh
marqdo call 文档.mq.md main --kernel ./julia.kernel.json --allow-foreign
```

外部 Provider 收到私有脚本路径作为 argv[1]；`foreign.call` 要求它把唯一 wire 值写到
stdout。需要包装器时，包装器本身是入口并纳入 digest。

正反例要求：不传 `--kernel` 时自定义标签报 `kernel.unavailable`；语言标签与内置
Provider 重复、摘要被篡改或固定环境失配时在注册/执行前拒绝；没有 `--allow-foreign`
时即使描述文件合法也不会启动 Provider。

## @knowledge 固定环境

需要固定解释器版本或虚拟环境时，在 Descriptor 中声明绝对 `environment_dir` 与
`environment_digest`；入口必须位于该目录内，执行前会复验目录摘要与声明的
`interpreter_version`。内置 Python/Node 不能绑定 `environment_dir`。

## @knowledge 禁止

- 不要为外部 Provider 新建注册中心、下载服务或第二套摘要校验。
- 不要把解释器缺失伪装成成功，或自动下载运行时。
- 不要绕过 `--allow-foreign` 与宿主权限检查。
