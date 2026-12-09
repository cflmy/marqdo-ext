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
- 结果整理（`整理结果`），只读取真实 `status`，不把失败改写成成功。
- 稳定错误码的可操作说明（`错误指引`）。
- Provider 指引、Bash/PowerShell 示例、安全边界与故障排查文档。

不拥有：进程生命周期、权限、超时、输出预算、Provider 探测与摘要校验、Wire 协议。
这些属于 `marqdo-cli` 的 Foreign F-A 能力（ADR-0044/ADR-0078）。

## 安装

当前包管理器不支持 Git 子目录依赖。把本仓库解压或克隆到项目内，然后声明 Path 依赖：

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
| `foreign_tools.整理结果(结果)` | 汇总 `count/succeeded/failed/timed_out` |
| `foreign_tools.错误指引(代码)` | 稳定错误码的原因与下一步 |

`代码` 必须是 `ref("#标题")` 取得的 `Code` 值；读取、检查、渲染或导入代码块都不会
启动进程。只有显式调用且宿主授予 `--allow-foreign` 时才执行。

## 最小示例

```markdown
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
```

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

`scripts/ci.sh` 只接受显式输入，把本仓复制进临时消费者工程，按真实 `marqdo lock`
锁定 Path 依赖，执行类型化调用、顺序批量（含真实失败项）、无效任务、错误指引、
未授权负例与“静态检查不启动进程”用例。真实结果以 Observation 终值为准。

当前证据平台：Linux x86_64，CLI `3.1.1-beta.2` + 同候选 Bundle。Bash 在 Linux/macOS
声明支持；Windows PowerShell 需要 Windows 原生 lane 证据，未运行即 `UNVERIFIED`。

## 安全边界

进程隔离**不是**操作系统沙箱：子进程以宿主用户权限运行，可以读写该用户可访问的
文件、打开网络、创建进程并在一次性执行后残留副作用。默认清空环境，仅保留 `PATH`
与显式授权的变量；读取、检查、导入、渲染代码块绝不启动进程；项目能力声明不是授权。
详见 [docs/SECURITY.mq.md](docs/SECURITY.mq.md)。

## 文档

- [Provider 指引](docs/PROVIDERS.mq.md)
- [安全边界](docs/SECURITY.mq.md)
- [故障排查](docs/TROUBLESHOOTING.mq.md)
- `providers/`：Python、Node、Bash、PowerShell、自定义 Provider
- `examples/`：可直接改造的真实示例

[生态迁移台账](https://github.com/cflmy/marqdo/blob/main/docs/MIGRATION.md) ·
[开发流程](https://github.com/cflmy/marqdo/blob/main/docs/DEVELOPMENT.md) ·
[根工单 marqdo#167](https://github.com/cflmy/marqdo/issues)
