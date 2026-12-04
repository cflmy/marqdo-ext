---
import:
  ai: "@ai"
---

# @exec 量子知识选择

本示例演示基于锚点的上下文工程在最小编排下的形态：调用者把当前加载快照的
有界目录投影作为普通数据传入，模型只返回本次有限候选编号，程序负责把编号映射
回真实 Unit 身份。它不是运行期文档读取 API 的替代品；自主获取目录与正文的
闭环等待 CLI 通用文档能力（见 docs/STATUS.md）。

## 候选编号

`params(目录)`

从目录投影中按顺序提取本次可选的临时编号。

**结果 = []**

**下标 = 0**

`while 下标 < 长度(目录)`

**结果 = list.append(结果, 目录[下标]["key"])**

**下标 = 下标 + 1**

`end`
`return 结果`

## 选择规则

`params()`

`return [{"kind": "rule", "text": "只能在提供的有限候选编号中选择，不得创造新编号或路径。"}, {"kind": "rule", "text": "如果候选不足，返回 insufficient；如果任务含义不清，返回 clarify。"}]`

## 主流程

`params(需求, 目录, 选项)`

**编号 = 候选编号(目录)**

**输入 = {"task": 需求, "catalog": 目录}**

**选择 = ai.select(选择规则(), 输入, 编号, 选项)**

`if not 选择.ok`

`return 选择`

`end`
**已选 = 选择.value["keys"]**

**状态 = 选择.value["status"]**

**来源 = []**

**下标 = 0**

`while 下标 < 长度(已选)`

**位置 = 0**

**命中 = false**

`while 位置 < 长度(目录)`

`if 目录[位置]["key"] == 已选[下标]`

**命中 = true**

**来源 = list.append(来源, {"key": 已选[下标], "path": 目录[位置]["path"], "unit_id": 目录[位置]["unit_id"], "source_digest": 目录[位置]["source_digest"]})**

`end`
**位置 = 位置 + 1**

`end`
`if not 命中`

`return {"ok": false, "code": "ai.output_invalid", "message": "模型返回了未知候选编号"}`

`end`
**下标 = 下标 + 1**

`end`
`return {"ok": true, "value": {"status": 状态, "sources": 来源, "reason": 选择.value["reason"]}, "meta": 选择.meta}`

## demo

`params(选项)`

调用者显式提供的有界目录快照（不是运行期文档读取 API）。

**目录 = [{"key": "k1", "path": ["量子信息", "量子态基础", "归一化条件"], "unit_id": "unit-norm", "source_digest": "sha256:norm", "level": 3, "mode": "knowledge"}, {"key": "k2", "path": ["量子信息", "测量方法", "Born 规则"], "unit_id": "unit-born", "source_digest": "sha256:born", "level": 3, "mode": "knowledge"}, {"key": "k3", "path": ["量子信息", "测量方法", "适用范围"], "unit_id": "unit-scope", "source_digest": "sha256:scope", "level": 3, "mode": "knowledge"}]**

`return 主流程("计算测量概率需要哪些知识？", 目录, 选项)`
