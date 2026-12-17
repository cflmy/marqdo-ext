---
import:
  engine: "./lib/infer.mq.md"
  methods: "./lib/methods.mq.md"
  stream: "./lib/stream.mq.md"
---

# @exec ai

## @knowledge 入口

本入口只暴露受控推理原语：infer、infer_stream、parse_stream、classify、select。完整契约见 docs/API.md。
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

## infer_stream

`params(上下文, 输入, 契约, 选项)`

一次流式逻辑模型请求（OpenAI Chat Completions SSE）：发送 stream=true 请求，在预算内解析增量事件并按契约校验拼接结果；不重试、不降级、不执行工具调用。

`return engine.流式推理(上下文, 输入, 契约, 选项)`

## parse_stream

`params(流文本, 输出上限 = 16384)`

纯离线 OpenAI Chat Completions SSE 事件解析器：按字节上限汇总增量文本与元数据，拒绝缺失 [DONE]、工具调用增量及截断/过滤 finish_reason。

`return stream.解析流式事件(流文本, 输出上限)`
