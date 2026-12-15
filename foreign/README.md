# marqdo-ext-foreign

Marqdo Foreign 外联高级封装：让普通 `.mq.md` 文档以统一、可授权的边界复用命令行与
成熟语言生态，而不在文档里重复进程监督、Wire 编解码、超时和权限逻辑。

本包是**纯 `.mq.md` 组合层**：它只调用 CLI 已公开的 `foreign.run` / `foreign.call`
与运行期任务能力，不包含第二套执行器、Provider 注册表、IPC 或超时器。核心提供能力，
本包提供方法，工作库沉淀知识。

## 职责

- 类型化调用与原始运行的易用封装（`调用`、`运行`）。
- 执行前的任务结构校验（`校验任务`），失败时给出下标和下一步，不启动进程。
- 顺序批量编排（`批量运行`），保持输入顺序，单项失败保留真实状态。
- 同码逐项类型化调用（`逐项调用`），按输入顺序执行并在首错中止，不并发。
- 结果整理与文本处理（`整理结果`、`去尾换行`），不把失败改写成成功。
- 离线记录比较（`比较记录`），只接受调用方传入的两个脱敏 List；非法输入返回可恢复失败，不重放操作，不完整验证旧 oracle journal。
- 稳定错误码的可操作说明（`错误指引`）。
- Provider 指引、Bash/PowerShell 示例、安全边界与故障排查文档。

不拥有：进程生命周期、权限、超时、输出预算、Provider 探测与摘要校验、Wire 协议。
这些属于 `marqdo-cli` 的 Foreign F-A 能力（ADR-0044/ADR-0078）。

## 安装

当前包管理器不支持 Git 子目录依赖。把本仓库或发布归档解压到项目内，在调用项目的
`marqdo.yaml` 中声明 Path 依赖，再从项目根运行 `marqdo lock`（发布归档解压后的目录
即包根）：

```yaml
# marqdo.yaml
dependencies:
  foreign:
    path: ./packages/foreign
```

文稿中必须使用独立别名，不能与核心 `foreign.*` 命名空间冲突：

```markdown
---
import:
  foreign_tools: "@foreign"
---
```

## 公开入口

| 函数 | 作用 |
|---|---|
| `foreign_tools.调用(代码, 输入)` | 一次类型化 `foreign.call`，stdout 必须恰好一个 wire 值 |
| `foreign_tools.运行(代码, 输入)` | 一次原始 `foreign.run`，返回真实状态与原始输出 |
| `foreign_tools.校验任务(任务)` | 执行前校验 `{code, input}` 列表，失败带 `index` |
| `foreign_tools.批量运行(任务)` | 顺序执行 `foreign.run`，结果与输入同序 |
| `foreign_tools.逐项调用(代码, 输入列表)` | 顺序执行 `foreign.call`；全部成功返回值列表，任一项失败立即中止 |
| `foreign_tools.整理结果(结果)` | 汇总 `count/succeeded/failed/timed_out` |
| `foreign_tools.去尾换行(文本)` | 只移除末尾一个 LF 或 CRLF，复现旧 `run` 的成功文本语义 |
| `foreign_tools.按行(文本)` | 复现旧 `invoke` 的 lines 拆行语义，保留连续空行与单独 CR |
| `foreign_tools.比较记录(期望, 观察)` | 比较两份已脱敏 List，返回 `{ok,index,expected,observed}`；非 List 返回 `foreign.invalid_comparison` |
| `foreign_tools.错误指引(代码)` | 稳定错误码的原因与下一步 |

`代码` 必须是 `ref("#标题")` 取得的 `Code` 值；读取、检查、渲染或导入代码块都不会
启动进程。只有显式调用且宿主授予 `--allow-foreign` 时才执行。

`批量运行` 处理原始 `foreign.run` 结果：非零退出和超时变成结果列表中的真实状态，
解释器缺失等基础设施错误中止整批。`逐项调用` 处理类型化 `foreign.call`：成功时
保留有序值，任一项失败立即中止且不回滚前序副作用，不返回部分列表。两者都不并发，
也不把失败的原始 stdout 解释成类型化值。需要收集全部失败下标时，仍需要 CLI 提供
新的批处理合同，见[迁移指南](docs/MIGRATION.md)。结构校验错误给出准确 `index`；
`逐项调用` 的运行期首错保留原生 CLI 错误，不补造项下标。

`比较记录` 只验证两侧都是 List，不验证旧 oracle journal 的 channel、index、value
或完整性。非法输入返回 `{ok:false, code:"foreign.invalid_comparison", index:-1,
message, details}`，其中 `details` 含两侧实际类型；正常内容不同返回 `ok:false`
和有效 `index`。比较用例和示例都是纯数据操作，不需要 `--allow-foreign`。

## 最小示例

````markdown
---
import:
  foreign_tools: "@foreign"
---

# @exec 示例

## @knowledge Python 翻倍

```python
import json, sys
envelope = json.load(sys.stdin)
value = int(envelope["input"]["entries"]["n"]["decimal"])
print(json.dumps({"type": "int", "decimal": str(value * 2)}))
```

## main

`params()`

**结果 = foreign_tools.调用(ref("#python-翻倍"), {"n": 21})**

`return 结果`
````

```sh
marqdo call 示例.mq.md main --mode project --allow-foreign --output json
```

真实执行还需要已安装的 Python 3 Provider；缺失时保留 `kernel.unavailable` 诊断，
不会自动下载运行时。

## 独立验收

```sh
MARQDO_BIN=/path/to/verified/marqdo \
MARQDO_STDLIB_DIR=/path/to/installed/bundle \
sh scripts/ci.sh
```

包运行时只需要 CLI；验收工作负载使用 `std:data/json`，因此 CI 需要读取已批准 Std Bundle。
Std 在这里是测试输入，不是本包的运行时 `requires`，也不要求重新发布 Std。它通过
`checks_with = ["std-data"]` 标记为协同验证。

`scripts/ci.sh` 只接受显式输入，把本仓和示例复制进临时消费者工程，按真实
`marqdo lock` 锁定 Path 依赖，静态检查工作负载、示例、Provider 文档与 Provider 用例，并真实执行
类型化调用、逐项/原始批量、空与无效批次、后项无效零副作用、非零退出、顺序、下标、
错误指引、未授权、空输出、日志污染、超时、大整数、文本换行、显式自定义 Provider、
自定义 Provider 的撤销/摘要/重复标签/无授权负例、独立程序有界并行与任务生命周期、
会话数据流、离线比较及全部示例。真实结果以 Observation 终值为准。

Windows PowerShell 5.1 或 PowerShell 7 可在仓库根运行同一真实消费者入口：

```powershell
.\scripts\ci.ps1 -MarqdoBin C:\path\to\marqdo.exe `
  -StdlibDir C:\path\to\installed\bundle -Python python
```

`run_cases.py` 需要 PATH 中的 `python3` 或 `python`（内置 Python Provider 基线）；
Node、Bash、PowerShell 7 和 Windows PowerShell 5.1 按实际安装选择并真实执行对应
Provider 用例。缺少的可选 Provider 会逐项打印 `UNVERIFIED` 和所需环境，不静默跳过。
独立程序任务使用 `process.spawn`、`process.wait`、`process.status`、`process.cancel`
和 `process.close`，不需要 `--allow-foreign`；它们不是 Foreign 内核批量，不能替代
尚未落地的并发 `run_many`/`call_many`。

平台证据：Linux x86_64 已使用公开 CLI `3.1.1-beta.3` 与 Std Bundle `3.1.1-beta.1`
完成独立验收；macOS、Windows、PowerShell 7 与 Windows PowerShell 5.1 未在本题环境
运行，保持 `UNVERIFIED`。Python、Node、Bash 和显式自定义 Provider 已实测，后者覆盖
描述文件、摘要、重复标签、撤销 `--kernel` 和无授权零执行。`scripts/ci.ps1` 只编排
同一个跨平台 Python 验收脚本，不另实现测试。正式 CI 运行以对应 GitHub Actions
和 Release 证据为准。

验收脚本显式按 UTF-8 读取 CLI 子进程输出，不依赖区域默认编码；已在 ASCII/C
locale 以及含空格和中文的临时根路径下复测通过。仓库不再跟踪生成的
`scripts/__pycache__/*.pyc`，`.gitignore` 忽略缓存，冷装配只从源码编译验收脚本。

## 安全边界

进程隔离**不是**操作系统沙箱：子进程以宿主用户权限运行，可以读写该用户可访问的
文件、打开网络、创建进程并在一次性执行后残留副作用。Foreign 清空环境后按 Provider
设置搜索路径，不透传业务环境变量。读取、检查、导入、渲染代码块不会启动进程。项目能力声明不能授权。
详见 [docs/SECURITY.mq.md](docs/SECURITY.mq.md)。

## 文档

- [外联库迁移开发指南](docs/MIGRATION.md)（2.9.x → 3.x 接口对照、可运行示例、开发顺序和验收清单）
- [Provider 指引](docs/PROVIDERS.mq.md)
- [安全边界](docs/SECURITY.mq.md)
- [故障排查](docs/TROUBLESHOOTING.mq.md)
- `providers/`：Python、Node、Bash、PowerShell、自定义 Provider
- `examples/`：可直接改造的真实示例

[生态迁移台账](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md) ·
[开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md) ·
[根工单 marqdo#167](https://github.com/cflmy/marqdo/issues)
