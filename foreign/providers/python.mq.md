# Provider：Python

## @knowledge 适用范围

CLI 内置 `python` Provider，接受代码围栏标签 `python`、`python3`、`py`。默认按
`python3`、`python` 的顺序在 `PATH` 中查找解释器。它适合数据处理、科学计算和
命令行工具胶水；本包只负责把 Code 资源、输入和结果组织好。

## @knowledge 检查解释器

在授权终端中确认解释器与版本：

```sh
python3 --version
```

需要固定解释器或虚拟环境时，不要依赖浮动 `PATH`。按
`providers/custom.mq.md` 的 Descriptor 方式显式注册绝对路径、digest 与环境摘要。

## @knowledge 类型化调用

脚本从 stdin 读取唯一请求信封，stdout 只能输出一个 wire 值，日志写入 stderr：

```python
import json, sys

envelope = json.load(sys.stdin)
n = int(envelope["input"]["entries"]["n"]["decimal"])
print(json.dumps({"type": "int", "decimal": str(n * 2)}))
```

调用方：

```markdown
**结果 = foreign_tools.调用(ref("#代码块"), {"n": 21})**
```

## @knowledge 原始运行

普通命令行工具不需要伪装成 JSON。用 `运行` 取得真实 status、stdout、stderr 和
退出码；需要机器数据时，用既有 `std:data/json` 解析已知输出：

```markdown
**版本 = foreign_tools.运行(ref("#版本脚本"), None)**
```

## @knowledge 常见失败

- `kernel.unavailable`：未找到解释器；安装 Python 3 并确认 `python3` 在 PATH。
- `foreign.failure`：非零退出或 stdout 不是唯一 wire 值；检查 stderr 与退出码。
- `resource.exhausted`：超出时间或输出预算；缩小输出或拆分任务。
