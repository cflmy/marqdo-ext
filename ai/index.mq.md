---
import:
  engine: "./lib/infer.mq.md"
  methods: "./lib/methods.mq.md"
---

# @exec ai

## @knowledge 入口

本入口只暴露受控推理原语：infer、classify、select。完整契约见 docs/API.md。
不提供 Agent、Workflow、Graph 等第二套执行模型。

## infer

`params(上下文, 输入, 契约, 选项)`

一次逻辑模型请求：校验输入与输出契约，经受控 HTTP/TLS 路径发送，严格解析
并校验模型输出后返回普通 Map。不重试、不降级、不执行模型返回的工具调用。

`return engine.推理(上下文, 输入, 契约, 选项)`

## classify

`params(上下文, 输入, 标签, 选项)`

在给定标签集合中做一次有限分类；成功值为只含 label 字段的 Map。

`return methods.分类(上下文, 输入, 标签, 选项)`

## select

`params(上下文, 输入, 候选, 选项)`

从调用者提供的有限临时编号候选中做一次选择；成功值为含 status、keys、
reason 字段的 Map。程序必须自行校验编号归属与后续读取权限；本包不读取文档、
不执行被选中内容。

`return methods.选择(上下文, 输入, 候选, 选项)`
