# 外联库迁移开发指南

从 Marqdo 2.9.x 的 `lib/foreign.mq.md`、`lib/外联.mq.md` 迁移到 3.x 时，先确认调用方依赖的是**进程结果、一个类型化值，还是跨调用状态**。前两种可分别用 `foreign.run` 与 `foreign.call`。跨调用状态需要重新设计。单次调用可直接用 CLI，只有需要校验、批量、整理或错误指引时才引入[本包](../README.md#安装)。

历史依据是旧根仓 `v2.9.1` 的两个库、`src/host/foreign.rs` 和 `tests/lib/foreign-*.mq.md`。文中的旧名称只用于定位调用点。3.x 的执行、值和进程合同分别以 `marqdo-cli` 的 `spec/foreign.md`、`spec/value-wire.md`、`spec/evaluation.md` 为准。扩展包公开入口见 [index.mq.md](../index.mq.md)。不要把旧库复制到 Std 或让旧文稿自动执行。

## 先复现一次 foreign.call

旧用例 `tests/lib/foreign-call.mq.md` 把整数直接写到 Node 的 stdin，用 `JSON.parse(s) * 2` 计算，再输出普通 JSON 数字。保留翻倍行为，把旧的绑定围栏、`> foreign.call code=… input=…` 和脚本两端的值编码一起改掉。以下例子只依赖 3.x CLI 和支持 BigInt 的 Node，在空目录保存为 `double.mq.md`。

````markdown
# @exec demo

## @knowledge Node 翻倍

```javascript
const request = JSON.parse(require("node:fs").readFileSync(0, "utf8"));
const n = request.input;
if (n?.type !== "int") {
  console.error("expected Int");
  process.exit(3);
}
process.stdout.write(JSON.stringify({type: "int", decimal: String(BigInt(n.decimal) * 2n)}));
```

## main

`params()`

`return foreign.call(ref("#node-翻倍"), 21)`
````

依次单独执行。第二条应因缺少授权失败。审查脚本后再执行第三条。

```sh
marqdo check double.mq.md
marqdo call double.mq.md main --mode project --output json
marqdo call double.mq.md main --mode project --allow-foreign --output json
```

- 检查只解析文稿。标题范围内保留唯一代码资源，使用标题锚点获取 `Code`。多个候选先拆标题，不能把源码文本传给 `foreign.call`。
- 无授权应见 `permission.denied` 和非零退出。有授权时读取 Observation 的 `run.completed.payload.value`，应为 `{"type":"int","decimal":"42"}`。把输入改成 `1` 可复验旧例的 `2`。
- 把输入改为文本 `"21"`，`call` 应报 `foreign.failure`，保留退出码 3 与 `expected Int`。再只把 `foreign.call` 换为 `foreign.run`，外层可以成功完成，内层必须为 `status="failed"`、`exit_code=3`，stderr 保留换行。不要用 CLI 退出码代替子进程状态。
- 恢复整数输入，把最后一行 JS 改成 `console.log(42);`，`call` 仍应失败。普通 JSON 数字、空 stdout、前后夹日志都不满足类型化返回要求。调试日志写 stderr。

## Foreign 外联库迁移对照表

| 旧入口（中 / 英） | 3.x 结论 | 迁移方式与实测 |
|---|---|---|
| 运行 / `run` | 可实现 | 用 `foreign_tools.运行` 取真实 status、stdout、stderr 与退出码；成功文本可按需用 `去尾换行` 只去一个 LF/CRLF，不能对全文 `trim`。`tests/workloads/newline.mq.md`、`examples/run-text.mq.md`。 |
| 按语言运行 / `run_lang` | 需改写；动态源码受阻 | 把受审源码放进固定带语言标签围栏，用 `ref` 取 Code，动态数据从输入传入。不能运行时拼源码；动态执行责任在 CLI，恢复须另立 ADR。 |
| 执行 / `invoke` | 需改写 | 原记录迁到 `run` 结果 Map；`text` 取成功 stdout，`json` 用 `std:data/json` 显式解析，`lines` 用 `按行`，失败以真实状态分支。`tests/workloads/{json-stats,logs,empty-output}.mq.md`。 |
| 调用 / `call` | 可实现（脚本协议需改） | 用 `foreign.call` 或 `foreign_tools.调用`，脚本读写类型信封；空 stdout 不再等价 None，要显式输出 `{"type":"none"}`。`typed-call.mq.md`、`empty-call.mq.md`。 |
| 批量运行 / `run_many` | 部分可实现 | 可串行、保留顺序并全收集原始状态时用 `批量运行`；非零退出和超时保留状态，基础设施错误中止整批。没有并发参数，不能用独立程序的 `process.*` 任务冒充 Foreign 批量。`raw-and-batch`、`invalid-later`、`infrastructure-failure`；`many-limitation` 用标记协调证明当前是串行，不是并发。 |
| 批量调用 / `call_many` | 部分可实现；全收集受阻 | 接受首错中止时用 `逐项调用`，全部成功返回有序值；失败即中止且不返回部分列表。并发与全部结束再汇总失败下标仍无现行公开能力，CLI 已有 Proposed ADR-0080，未接受前不实现。`typed-batch`、`typed-batch-failure`。 |
| 语言表 / `langs` | 需改写 | 以现行内置 Provider 表和调用方显式 `--kernel` 清单为准；当前没有运行时枚举接口。环境报告不逐项列出内核，必须用实际最小调用核验。 |
| 探测 / `probe` | 需改写 | 不恢复内建 probe；在目标平台运行无副作用最小代码，缺失时保留 `kernel.unavailable`，自定义程序用显式描述文件。`custom-provider.mq.md` 覆盖真实描述文件与摘要。 |
| 设置命令 / `set_cmd` | 需改写；动态注册受阻 | 不恢复文稿内改写注册表；需要固定程序时改为调用方传入 `--kernel` 描述文件。 |
| 注册 / `register` | 需改写；动态注册受阻 | 同上；程序、语言和摘要写入显式描述文件，由宿主注册并验证，拒绝重复标签与篡改。`custom-provider-marker` 用例验证撤销 `--kernel` 后不可用、摘要篡改、重复标签拒绝和无授权零执行。 |
| 注销 / `unset` | 可实现（调用方不再传） | 每次调用是独立进程；不传上次的 `--kernel` 描述文件即可。没有进程内注册状态可撤。 |
| 加载配置 / `load_config` | 需改写；隐式配置受阻 | 不自动读取 `.marqdo/foreign.toml` 或环境变量：把需要的解释器迁为显式描述文件，并核对 argv、摘要与固定环境。 |
| 会话 / `session` | 需改写 | 把旧 `foreign-session` 计划当作数据或说明，调用点改为显式函数；标题、计划和数据表都不是执行触发器。 |
| 会话开启 / `session_open` | 受阻 | 现行 CLI 只有一次性 kernel，无常驻内核句柄。独立程序的启动/等待/取消归 `process.*`，不能恢复解释器会话；恢复需 CLI ADR。 |
| 会话求值 / `session_eval` | 需改写；活对象受阻 | 可序列化状态改为显式输入/返回；`session-dataflow.mq.md` 用 41、5 两组输入证明调用间不共享绑定。活对象或交互式求值无法等价。 |
| 会话设值 / `session_set` | 需改写 | 把变量并入输入 Map；每次调用只接收自己的一份状态。 |
| 会话取值 / `session_get` | 需改写 | 把取值改为函数返回字段；不能读取宿主的持久绑定。 |
| 会话变量 / `session_names` | 需改写 | 调用方显式维护输入 Map 或其键列表；不能从语言运行时枚举变量。 |
| 会话关闭 / `session_close` | 受阻 | 一次性进程运行结束即回收，无会话句柄可关；`process.close` 只管理进程任务，不是内核会话。 |
| 会话中断 / `session_interrupt` | 受阻 | 无解释器会话中断；`process.cancel` 只能取消独立程序任务，不提供会话等价语义。 |
| 会话表 / `session_list` | 受阻 | 无持久会话句柄表；调用方只能维护自己的显式任务或输入列表。 |
| 观测日志 / `oracle_journal` | 需改写；自动采集受阻 | 现行 Observation 记录真实执行；文稿内不再暴露旧 eval/get/decode 日志收集函数。回归时可离线比较脱敏记录。 |
| 重放检查 / `replay_check` | 可实现（比较部分） | `foreign_tools.比较记录` 比较调用方传入的两份脱敏 List，报告首个差异及两侧项，不重新执行外部操作。非 List 返回 `foreign.invalid_comparison`，与正常内容差异 `ok:false, index>=0` 区分；只验证 List，不验证旧 oracle journal 的记录结构。`replay-compare.mq.md`、`replay-invalid.mq.md` 覆盖相同、首项/后项差异、长度差异、左右非法类型和两个空 List，均不授予外联权限。 |

## foreign.invoke 的输入、返回值和预算

两种 Foreign 调用都会在 stdin 写入一次请求信封然后关闭输入。脚本读取 `request.input`。无输入或传入 `None` 时该字段为 JSON `null`。传入 `{"n":21}` 时字段内容是 `{"type":"map","entries":{"n":{"type":"int","decimal":"21"}}}`，见 [Python 示例](../providers/python.mq.md)。保留整数的十进制字符串，避免在 JS 中经 `Number` 损失精度。直接沿用旧 `stdin` 裸文本或旧 `input` 的 JSON 解码都会读错。

| 旧字段或选项 | 改写与断言 |
|---|---|
| `ok`、`code`、`ms`、`timed_out` | 按 `status` 的 `success / failed / timed_out` 分支。读 `exit_code`、`duration_ms`。信号或超时可能没有退出码，不能补 0。 |
| `stdout`、`stderr`、`result`、`result_error`、`output` | `run` 保留两个文本流，`value` 为 None。旧 `text` 直接取成功输出，`lines` 用 `foreign_tools.按行`（LF/CRLF、末尾终止符不留额外空行），`json` 用 `std:data/json` 的 `解析` 并检查其结果。旧 `auto` 要改成确定的格式。可控制脚本时优先用 `call`。 |
| `error`、`truncated`、`timeout`、`max_output` | CLI 的 StdHost 默认每次 10 秒、stdout 与 stderr 合计 1 MiB。运行超时 `run` 返回 `timed_out`，`call` 报 `resource.exhausted`。输出超限两者都报 `resource.exhausted`，不消费部分结果。旧秒数和上限没有同名逐次参数。 |
| `cmd`、`lang`、`script`、`diagnostic_source`、`keep`、`cached` | 围栏标签与显式 Provider 决定程序。记录源码位置和候选摘要，不依赖临时脚本路径，不编造缓存命中。 |
| `args`、`stdin`、`env`、`cwd` | 固定围栏只传数据。独立程序确需这些参数时，用 `resource.request("process.run", [程序, 参数列表, 选项])`，单独核对授权和结果模型。 |

进程资源要求 `--allow-process PROGRAM` 精确授权，参数为文本列表。选项中 `stdin` 是文本，`cwd` 是项目内已存在的相对目录，`env_names` 逐名要求 `--allow-env NAME`。旧 `timeout=0.5` 在这个接口对应 `timeout_ms=500`，合计输出预算用 `output_limit`。先判定外层 `ok`，再读终态的 `termination`、`exit_code`、`timed_out` 和各流截断标记。不要用进程授权绕过 Foreign 拒绝，也不要把数据拼成 Shell 命令。

## Provider 迁移与权限

旧 `src/foreign/registry.rs` 有 15 个预设。旧 `resolve_spec` 依次考虑进程内注册、`MARQDO_FOREIGN_*`、配置和预设。迁移前查明旧项目实际选中的程序，包含 `.marqdo/foreign.toml`、调用级 `cmd` 和模板参数。不要自动加载这些配置。

1. Python、Node 和 Bash 先按[当前标签表](PROVIDERS.mq.md)改围栏。旧 `sh`、`shell` 应先核实 Bash 语义。旧 `pwsh` 曾映射到 `powershell`，现在 `pwsh` 是 PowerShell 7，`powershell` 仅指 Windows PowerShell 5.1。
2. Deno、Bun、Ruby、Perl、PHP、Lua、R、Julia、Go、SQLite 和 tsx 没有对应的内置预设。能接受脚本文件的解释器可按[自定义 Provider](../providers/custom.mq.md)选用独立标签。旧 `{inline}`、`go run`、SQLite 从 stdin 读 SQL 等调用约定不能直接替换为解释器路径。需要适配器时审查其 argv、输入输出、依赖和副作用。
3. 描述文件用绝对可执行入口及其 SHA-256。固定环境时核对目录摘要、真实入口归属与解释器版本。注册和执行前都要验证。拒绝重复标签、相对入口、被替换的程序或环境，不能为跑通测试而移除摘要。缺少解释器或完整性失败均可能出现 `kernel.unavailable`，先读具体原因。
4. 在 project 模式审查后显式传 `--allow-foreign`。旧 `process.exec`、项目声明和安装描述文件均不能授权。未绑定的 Foreign 默认从清空的环境恢复 PATH，不会通过 `--allow-env` 透传业务变量。临时目录不能限制网络和用户文件访问，见[安全边界](SECURITY.mq.md)。

## 批量执行与失败恢复

在调用项目中按 [Path 依赖安装步骤](../README.md#安装)声明 `foreign`，运行 `marqdo lock`，以 `foreign_tools: "@foreign"` 导入。只在已核对输入和副作用的情况下执行。下列片段在前述示例的 `main` 中替换返回语句，演示成功与失败混合的批次。

```markdown
**任务 = [{code: ref("#node-翻倍"), input: 21}, {code: ref("#node-翻倍"), input: "21"}]**

**批量 = foreign_tools.批量运行(任务)**

`if 批量.ok == false`

`return 批量`

`end`

`return foreign_tools.整理结果(批量.value)`
```

- [校验器](../lib/validate.mq.md)先检查整个 List、各项 Map 和 `code` 类型，并把缺省 `input` 统一补为 `None`。结构失败返回 `foreign.invalid_task`，列表本身无效时 `index=-1`，单项从 0 开始；返回值是应执行的规范任务。此路径不得启动进程，后项无效也不能让前项先运行。`default-input`、`invalid-later`、`empty-batch` 覆盖缺省、显式 None、空列表、后项无效零副作用与准确下标。
- 正常返回 `{ok:true, value:结果列表}`。上例应得 `count=2`、`succeeded=1`、`failed=1`、`timed_out=0`。首项 stdout 是文本，第二项退出码为 3。外层 `ok` 只说明批量流程完成。解释器不可用等运行时错误会中止批次，不能伪造后续结果或自动重跑已执行项。
- `逐项调用(代码, 输入列表)` 是类型化路径：先核对 Code 与 List，再按顺序逐项 `foreign.call`。空列表成功返回空列表；任一项的原生错误立即中止，已执行项不回滚，不暴露部分值。结构错误带准确下标；运行期首错保留原生 CLI 错误，不补造失败项下标。它不是旧 `call_many` 的并发或全收集实现。
- 旧并发默认 4，显式 0 取任务数与 8 的较小值，正数上限 32。这些值不能移作新默认值。先确定是否真的依赖并发、全部结束再报错和输入顺序。对于独立程序，可用 `process.spawn`、`process.wait`、`process.cancel`、`process.close` 对应的资源请求，保留任务与输入下标的关系。等待超时任务仍在运行，每次运行最多 8 个打开的任务句柄。扩展包不建线程池，也不把进程任务冒充类型化批量调用。
- 真实验收还覆盖类型化 `[1,2,3,4] -> [2,4,6,8]`、大整数 `9007199254740993 -> 18014398509481986`、JSON 统计、空 stdout、stderr 日志、stdout 污染失败、非零退出、原始失败项保序、两个超时投影和比较记录非法输入边界。可复跑用例在 `tests/workloads/`，断言入口为 `scripts/run_cases.py`。

## 独立程序任务与自定义 Provider 正反例

`process.spawn`、`process.wait`、`process.status`、`process.cancel`、`process.close`
只服务显式授权的独立程序，不经过 KernelRegistry、Foreign Wire 或类型化解码，不能
替代 Foreign 内核批量。现行每 run 最多 8 个打开进程任务句柄，等待超时后任务仍在
运行，取消终止进程组，close 释放句柄。`tests/workloads/process-parallel.mq.md` 用
两个通过标记文件互相确认的 Python 子进程证明真实重叠和按输入顺序等待；
`process-wait-cancel.mq.md` 验证 `process.wait_timeout` 后仍 running、取消后
canceled、close 成功；`process-close-closed.mq.md` 验证重复 close 的诊断。它们只
获得 `--allow-process` 精确程序授权，没有 `--allow-foreign`，也不创建 Foreign 内核。

自定义 Provider 的正例和负例都真实启动 CLI：

- 正例使用显式 `--kernel` 描述文件和 Python 可执行文件自身作为 Provider 程序，
  不依赖 Unix shell 包装器或 chmod；描述文件声明绝对入口与 SHA-256。
- 不传 `--kernel` 时自定义标签报 `kernel.unavailable`；有描述文件但无
  `--allow-foreign` 时报 `permission.denied`，标记文件不存在，证明零执行。
- 摘要被篡改时在注册/执行前失败并保留完整性诊断；语言标签与内置 `python` 重复时
  报 `ext.kernel_load_failed` 和已注册原因，均不启动 Provider。

## 跨平台验收路径

Python Provider 是默认验收的基线，要求 PATH 中有 `python3` 或 `python`。Node、Bash、
PowerShell 7（`pwsh`）与 Windows PowerShell 5.1（仅 Windows，`powershell.exe`）按
平台和实际安装选择；对应 Provider 用例在 `tests/providers/`，不可用时验收输出逐项
`UNVERIFIED` 与所需环境，不静默跳过。POSIX 入口是 `sh scripts/ci.sh`；Windows
PowerShell 入口是 `scripts/ci.ps1 -MarqdoBin ... -StdlibDir ... -Python python`。
Windows 入口本身未在 Linux 运行，需在 Windows 上执行后才有本地证据。

验收脚本显式按 UTF-8 读取 CLI 输出，不依赖区域默认编码；已在 ASCII/C locale 和含
空格、中文的临时根路径下运行通过。Windows 路径/编码与 PowerShell 运行仍为
`UNVERIFIED`。脚本从源码编译，不依赖生成的 `__pycache__`，仓库忽略 `*.pyc`。

## 会话与重放的改写界限

旧 `foreign-session-python.mq.md` 先执行 `x = 41` 再求值 `x + 1`。若只需要 42，把 41 作为输入，在一次调用内算完并返回。若下一步需要变量，就返回显式字段并由调用方传给下一步。用两组不同初值交错测试，证明没有共享绑定。对于依赖常驻对象、交互中断或内核存活判断的业务，这种拆分不能保持原语义，应记录无法迁移的具体步骤。

旧 `oracle_journal` 区分 eval、get、decode 等观测，打开、设值和关闭不记入。旧 `replay_check` 比较两份记录并报告首个差异。回归测试可固定输入、期望值、真实错误及顺序，分别验证相同、改一项和缺一项。`比较记录` 只验证两侧是脱敏 List，不验证旧 journal 的 channel/index/value 结构，也不声称完整等价旧 oracle 校验；非法输入返回 `foreign.invalid_comparison`，正常内容差异仍返回有效 `index`。不要比较易变的运行 ID 或耗时来判定业务等价。不得用历史文本 ID 恢复资源，不自动重放有副作用的操作。CLI ADR-0063 禁止常驻 Python/Node 内核、Notebook 单元格执行、标题自动执行和 View 内的第二运行时。

## 仍受阻的最小边界与所需决策

| 受阻事项 | 最小复现 | 责任与受限原因 | 所需 ADR 与验收条件 |
|---|---|---|---|
| 类型化全部结束再报错 | 旧 `call_many code=双倍 inputs=[1,2,3,4]` 在第二项失败，仍等其余项结束并报告失败下标 | `marqdo-cli`。现行 `foreign.call` 失败即抛错，文稿不能捕获后继续，`逐项调用` 只能首错中止且不能补造运行期项下标；文档 API 也拿不到部分结果。`typed-batch-failure.mq.md` 是当前负例；`many-limitation.mq.md` 证明当前原始批量串行 | CLI ADR-0080 仍为 Proposed。它记录了一个实有包消费者和三个可复现的拟议场景（订单分区、文档指标、复利参数），没有声称已被这些领域采用。根架构与 ADR-0064 要求同一受限原语的三个不相关用例及现有接口不足说明，并不要求三个已采用/承诺采用的领域；Stdlib 的“三个领域真实复用”是另一条规则。是否满足由架构评审判断；提案补清了错误映射、权限、句柄、取消竞态、部分启动回收和共用预算规则。接受前不实现 |
| 并发 `run_many` / `call_many` | 旧并发默认 4，`0` 取任务数与 8 的较小值，正数上限 32；调用方依赖重叠执行 | `marqdo-cli`。ADR-0078 只给独立程序的进程任务，AGENTS 禁止扩展包线程池；并发 typed kernel 仍无现行合同。独立程序任务测试不能替代 Foreign 内核并发 | 同一 ADR-0080 提案用 run-scoped Foreign 任务句柄复用现有监督器、Wire 与句柄表，不建第二调度器。CLI 测试级探针证实真实重叠、逆序完成按输入序收集和失败字段/缺口；监督器对未 poll 的 deadline/overflow、Fail-overflow 后 `is_running`、汇总期间发现超限的缓存问题已按现行合同最小修复。公共接口仍未接受 |
| 持久内核会话与生命周期 | 旧 `session_open` 后多次 `session_eval` 共享绑定，`session_interrupt` 只中断在跑求值，关闭后句柄失效 | `marqdo-cli`。ADR-0063 禁止常驻 Python/Node 内核与 View 第二运行时；一次性执行没有可选的生命周期句柄 | 若要恢复，须先提交替代 ADR，证明现有能力不足，并给出句柄不可伪造/跨运行、隔离、取消、回收、交互和失败诊断验收。仅值状态可继续用显式数据流迁移 |
| 动态源码与进程内注册 | 旧 `run_lang source=...`、`register lang=tiny template=...`、`load_config` 自动选程序 | `marqdo-cli`。现行合同只接受固定 Code 资源和调用方显式 `--kernel` 描述文件；恢复隐式配置会削弱授权与摘要边界 | 如确有不可静态化场景，需 CLI 安全 ADR，覆盖显式授权、来源摘要、拒绝隐式加载与篡改、审计和跨平台；本包不提供旁路 |
| 自动采集文档 oracle journal | 旧 `foreign.oracle_journal` 返回本次 eval/get/decode 观测 | `marqdo-cli`。当前 Observation 属于 CLI 运行报告，文稿内没有旧日志收集函数 | 若只需回归比较，使用只做脱敏 List 比较的 `比较记录`（不校验完整 journal 结构）；若需要文档级自动日志，要求 CLI 另行设计并走 ADR，验收须明确脱敏、选择范围与不重放副作用 |

ADR-0080 的缺失能力实测：在 CLI `3.1.1-beta.3` 与 `3.1.1-beta.4` 的临时 Path
消费者中，`tests/blocked/proposed-foreign-spawn.mq.md` 的 `check` 与 `call` 均因
`foreign.spawn` 不存在而失败（`symbol.unknown`），标记文件未创建。该反例不纳入
通过套件；提案补充了实有消费者/拟议领域用例的审计、错误字段、权限、句柄、取消
竞态、部分启动回收、共用预算和 ADR-0077 能力声明规则，但仍为 Proposed。

## 从 2.9 的测试断言提取迁移用例

旧根仓 `tests/lib/` 下有 27 个 `foreign-*.mq.md` 文件。用 `git show v2.9.1:tests/gold.rs` 查旧断言，确认用例是否会因缺少解释器跳过。以下是开发时可复用的输入与期望，未在 3.x 保留的行为须在消费者评审时单独确认。

| 旧用例 | 旧断言 | 3.x 回归重点 |
|---|---|---|
| `foreign-call.mq.md` | 单个结果为 2，批量为 `[2, 4, 6, 8]` | 逐项类型化调用验证值与顺序，单独测中途错误。顺序通过不能证明并发等价。 |
| `foreign-json.mq.md` | `[1, 2, 3, 4]` 共 4 项、和为 10 | 修改脚本以读取带类型的列表元素，输出类型化 Map，或明确解析成功的原始 JSON。 |
| `foreign-invoke.mq.md` | 失败、退出码 3、stderr 含 `boom`、未截断 | `run` 检查失败和原始 stderr，`call` 检查错误码。不要给 `run` 补造截断标记。 |
| `foreign-session-python.mq.md`、`foreign-session-isolation.mq.md` | 前者得到 42 与 5，后者仅在原会话读到 41 | 对照显式状态改写。另一个调用不传值时，不能读到上次的绑定。 |
| `foreign-vsafe-refuse.mq.md`、`foreign-vsafe-string-ok.mq.md` | 旧 `src/host/json.rs` 拒绝绝对值超过 2⁵³−1 的 JSON 整数，允许精确的十进制文本 | 用上例翻倍 `9007199254740993`，应精确得到 `18014398509481986`。业务仍需旧上限时，在业务入口显式检查。 |

## 开发顺序与验收清单

1. **冻结旧行为。** 每个调用点记下旧入口、语言、输入形状、换行、失败处理、状态依赖和授权。先用无副作用的最小样例确定业务断言，再修改脚本和文稿。旧例在旧根仓 `tests/lib/`，只作对照，不直接交给新解析器。
2. **验证单次边界。** 对照 `foreign-{python,run-lang,call,json,invoke}.mq.md`，检查 1 → 2、大整数精度、空输出、日志污染、真实非零退出和 stderr。对照 `foreign-{config,probe-register,env-timeout}.mq.md`，检查缺 Provider、摘要失配、无授权、超时和输出超限。内核与注册缺口归 CLI。
3. **核对真实消费者。** 用[独立验收](../README.md#独立验收)运行 `scripts/ci.sh`，Windows 用 `scripts/ci.ps1`。它在临时项目中锁定依赖，静态检查工作负载、示例、Provider 文档与 `tests/providers/`，由 `scripts/run_cases.py` 断言类型值、顺序、退出码、错误指引、拒绝授权和未启动进程的标记。当前已覆盖空列表、末项无效、缺省输入、类型化批量、日志与空输出、大整数、换行、真实失败、超时、自定义 Provider 正反例、独立程序任务生命周期、会话数据流、离线比较及左右非法类型边界；缺少的可选 Provider 显式列 `UNVERIFIED`。新增能力时沿用同一真实消费者入口。
4. **识别不可等价项。** 对照 `foreign-session-*.mq.md`、`foreign-oracle-*.mq.md` 和 `foreign-vsafe-*.mq.md`，检查跨调用状态、伪造或复用已关闭句柄、不可序列化值和超范围数字。旧的 JSON 安全域与现行类型值取值范围分别验证，不把旧拒绝一概改成成功。
5. **记录证据。** 写明包与 CLI 提交、Bundle 摘要、平台和解释器、命令、退出码、终态及脱敏日志位置。用 `错误指引` 辅助定位，未知码保留原始诊断并查[故障排查](TROUBLESHOOTING.mq.md)。未跑的平台和待开发用例标为 `UNVERIFIED`。本地通过不能替代组件 CI、发布或上层接受。
