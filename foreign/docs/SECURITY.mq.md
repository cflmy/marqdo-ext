# 安全边界

## @knowledge 不是沙箱

Foreign 子进程以宿主用户权限运行。它可以读写该用户可访问的文件、打开网络连接、
创建更多进程，并可能在一次执行结束后留下副作用。全新临时工作目录、清空的环境和
被杀死的直接子进程只是有限卫生措施，**不构成操作系统级隔离**。不要把它描述为沙箱。

## @knowledge 执行必须是显式动作

- 读取、检查、lint、渲染、导入或索引代码块都不会启动进程。
- 只有显式执行 `foreign.run` / `foreign.call`，且宿主已授予 `--allow-foreign` 时，
  才会创建子进程。
- 未授权返回 `permission.denied`；项目的 `capabilities` 或 `extensions` 声明不是授权。
- 扩展包不能自动授予 `--allow-foreign`，也不能把声明当成授权。

## @knowledge 环境与秘密

Foreign 清空子进程环境。普通 Provider 恢复宿主 `PATH`，固定环境使用受验证的程序目录
并设置 `MARQDO_FOREIGN_ENV`。Windows 还可保留系统启动所需的变量。
`--allow-env NAME` 不会把该变量注入 Foreign。独立程序通过进程资源的 `env_names`
逐项申请并核对授权，见[迁移指南](MIGRATION.md)。不要把 token、密码或私钥写入
文稿、命令行、结果字段、日志或 Observation。

## @knowledge 可信输入

公网下载的 `.mq.md` 与代码围栏必须审查并固定摘要，智能体或维护者授权后才执行。
文档的可读性不是信任证明。路径与参数按真实 argv 传递，不经过 shell；但被授权解释器
仍可执行任意允许环境中的代码。

## @knowledge 预算

文档不能自行放宽宿主预算。Foreign 执行超时时，`run` 保留 `status="timed_out"`，
`call` 报 `resource.exhausted`。输出超限两者都报 `resource.exhausted`。
进程任务的等待超时只结束等待，任务仍可运行。
