---
import:
  jsonlib: "../../lib/json.mq.md"
  contractlib: "../../lib/contract.mq.md"
  contextlib: "../../lib/context.mq.md"
  inferlib: "../../lib/infer.mq.md"
  methodslib: "../../lib/methods.mq.md"
  protocollib: "../../lib/protocol.mq.md"
  byteslib: "../../lib/bytes.mq.md"
---

# @exec internal

本文件是本包内部模块的白盒回归测试（不进入公开 API）。返回失败名称列表；
空列表表示全部通过。所有用例离线、不联网、不写文件。

## 记

`params(失败, 条件, 名称)`

`if 条件`

`return 失败`

`end`
`return list.append(失败, 名称)`

## 记失败

`params(失败, 结果, 名称)`

`if 结果.ok`

`return list.append(失败, 名称 + ": 期望失败却成功")`

`end`
`return 失败`

## 记码

`params(失败, 结果, 期望码, 名称)`

`if 结果.ok`

`return list.append(失败, 名称 + ": 期望失败却成功")`

`end`
`if not map.has(结果, "code")`

`return list.append(失败, 名称 + ": 失败结果缺少 code")`

`end`
`if 结果.code == 期望码`

`return 失败`

`end`
`return list.append(失败, 名称 + ": 码为 " + 结果.code)`

## 主流程

`params()`

`失败 = []`

`失败 = 记(失败, jsonlib.结构检查("{\"a\":1,\"b\":[1,2,{\"c\":true}]}").ok, "json 合法对象")`

`失败 = 记(失败, jsonlib.结构检查("{\"a\":1,\"a\":2}").code == "json.duplicate", "json 重复键")`

`失败 = 记(失败, jsonlib.结构检查("{\"x\":{\"a\":1,\"a\":2}}").code == "json.duplicate", "json 嵌套重复键")`

`失败 = 记(失败, jsonlib.结构检查("{\"x\":{\"a\":1},\"y\":{\"a\":2}}").ok, "json 不同对象同键")`

`失败 = 记(失败, jsonlib.结构检查("[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]").code == "json.depth", "json 深度上限")`

`失败 = 记(失败, jsonlib.结构检查("{\"a\":1,}").ok, "json 尾逗号交给解析器")`

`失败 = 记(失败, jsonlib.结构检查("{}").ok and jsonlib.结构检查("[]").ok, "json 空容器")`

`合法 = jsonlib.严格解析("{\"n\":123,\"s\":\"文本\"}", 1024)`

`失败 = 记(失败, 合法.ok and 合法.value["n"] == 123, "json 严格解析合法")`

`失败 = 记码(失败, jsonlib.严格解析("{\"a\":1,\"a\":2}", 1024), "ai.output_invalid", "json 严格解析重复键")`

`失败 = 记码(失败, jsonlib.严格解析("1e400", 1024), "ai.output_invalid", "json 非有限浮点")`

`失败 = 记码(失败, jsonlib.严格解析("123456789012345678901234567890", 1024), "ai.output_invalid", "json 超安全整数")`

`失败 = 记码(失败, jsonlib.严格解析("[]", 1), "ai.budget_exceeded", "json 字节预算")`

`编码回读 = jsonlib.严格解析(jsonlib.编码({"a": 1, "b": [true, None]}), 64)`
`失败 = 记(失败, 编码回读.ok and 编码回读.value["a"] == 1 and 编码回读.value["b"][0], "json 编码回读")`

`契约 = {type: "object", properties: {label: {type: "string", enum: ["a", "b"]}, score: {type: "integer", minimum: 0, maximum: 10}}, required: ["label"], additionalProperties: false}`

`失败 = 记(失败, contractlib.检查契约(契约, 0).ok, "契约合法")`

`失败 = 记(失败, contractlib.校验值({label: "a", score: 3}, 契约).ok, "契约值合法")`

`失败 = 记码(失败, contractlib.校验值({label: "c"}, 契约), "ai.output_invalid", "契约枚举拒绝")`

`失败 = 记码(失败, contractlib.校验值({label: "a", extra: 1}, 契约), "ai.output_invalid", "契约多余字段拒绝")`

`失败 = 记码(失败, contractlib.校验值({score: 1}, 契约), "ai.output_invalid", "契约缺必填拒绝")`

`失败 = 记码(失败, contractlib.校验值({label: "a", score: 11}, 契约), "ai.output_invalid", "契约数值范围拒绝")`

`失败 = 记码(失败, contractlib.校验值({label: "a"}, {type: "object", oneOf: []}), "ai.contract_unsupported", "契约不支持关键字")`

`失败 = 记失败(失败, contractlib.检查契约({type: "object", additionalProperties: true}, 0), "契约附加属性 true")`

`失败 = 记失败(失败, contractlib.检查契约({"$ref": "#/x"}, 0), "契约引用拒绝")`

`失败 = 记(失败, contractlib.校验值("你好世界", {type: "string", maxLength: 4}).ok, "文本契约长度")`

`失败 = 记码(失败, contractlib.校验值("你好世界啊", {type: "string", maxLength: 4}), "ai.output_invalid", "文本契约超长")`

`失败 = 记(失败, contractlib.校验值([1, 2], {type: "array", items: {type: "integer"}, maxItems: 2}).ok, "数组契约")`

`失败 = 记码(失败, contractlib.校验值([1, 2, 3], {type: "array", items: {type: "integer"}, maxItems: 2}), "ai.output_invalid", "数组契约超长")`

`上下文 = [{kind: "rule", text: "预算不得被模型调整"}, {kind: "knowledge", text: "知识正文", source: {label: "章节", module_id: "m", unit_id: "u", source_digest: "d", span: {start: 0, "end": 4}}}]`

`失败 = 记(失败, contextlib.校验上下文(上下文).ok, "上下文合法")`

`失败 = 记码(失败, contextlib.校验上下文("x"), "ai.input_invalid", "上下文非列表拒绝")`

`失败 = 记码(失败, contextlib.校验上下文([{kind: "unknown", text: "x"}]), "ai.input_invalid", "上下文未知用途")`

`失败 = 记码(失败, contextlib.校验上下文([{kind: "rule", text: ""}]), "ai.input_invalid", "上下文空文本")`

`失败 = 记码(失败, contextlib.校验上下文([{kind: "rule", text: "x", extra: 1}]), "ai.input_invalid", "上下文未知字段")`

`失败 = 记码(失败, contextlib.校验上下文([{kind: "rule", text: "x", source: {span: {start: 3, "end": 1}}}]), "ai.input_invalid", "上下文非法范围")`

`选项 = {config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: "m", credential_env: "MARQDO_AI_TOKEN"}}`

`失败 = 记(失败, inferlib.校验选项(选项).ok, "选项合法")`

`失败 = 记(失败, not inferlib.校验选项({}).ok, "选项缺 config")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: "m", extra: 1}}).ok, "选项未知配置字段")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "https://x.test/v1", transport: "tls", model: "m"}}).ok, "端点拒绝 scheme")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1", transport: "tcp", model: "m"}}).ok, "端点必须有端口")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:0", transport: "tcp", model: "m"}}).ok, "端点端口范围")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "quic", model: "m"}}).ok, "传输类型拒绝")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: ""}}).ok, "模型名非空")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: "m", path: "v1/x"}}).ok, "路径必须以斜杠开头")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: "m", credential_env: "1BAD"}}).ok, "凭证变量名")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: "m"}, limits: {max_tokens: 0}}).ok, "限制范围")`

`失败 = 记(失败, not inferlib.校验选项({config: {endpoint: "127.0.0.1:8080", transport: "tcp", model: "m"}, limits: {unknown: 1}}).ok, "限制未知字段")`

`失败 = 记(失败, methodslib.校验标签(["a", "b"], "labels", 64).ok, "标签合法")`

`失败 = 记(失败, not methodslib.校验标签(["a", "a"], "labels", 64).ok, "标签去重")`

`失败 = 记(失败, not methodslib.校验标签([""], "labels", 64).ok, "标签非空")`

`失败 = 记(失败, protocollib.端点合法("127.0.0.1:8080"), "端点合法")`

`失败 = 记(失败, not protocollib.端点合法("127.0.0.1:70000"), "端点端口越界")`

`失败 = 记(失败, not protocollib.端点合法("127.0.0.1:8080/path"), "端点拒绝路径")`

`失败 = 记(失败, protocollib.主机头("llm.example.test:443", "tls") == "llm.example.test", "主机头省略默认 TLS 端口")`

`失败 = 记(失败, protocollib.主机头("127.0.0.1:8080", "tcp") == "127.0.0.1:8080", "主机头保留 TCP 端口")`

`失败 = 记(失败, byteslib.ascii小写("AbC-州") == "abc-州", "ASCII 小写")`

`失败 = 记(失败, byteslib.头查找({"Content-Type": "text/plain"}, "content-type").value == "text/plain", "头大小写无关")`

`失败 = 记(失败, not byteslib.解码([255, 254]).ok, "非法 UTF-8 解码拒绝")`

`失败 = 记(失败, byteslib.解码([228, 189, 160]).value == "你", "UTF-8 解码")`

`失败 = 记(失败, byteslib.编码("你好") == [228, 189, 160, 229, 165, 189], "UTF-8 编码")`

`缺凭证 = inferlib.读取凭证({endpoint: "127.0.0.1:8080", transport: "tcp", model: "m", credential_env: "MARQDO_AI_ABSENT_TOKEN"})`

`失败 = 记码(失败, 缺凭证, "ai.model_unconfigured", "凭证缺失映射")`

`无凭证 = inferlib.读取凭证({endpoint: "127.0.0.1:8080", transport: "tcp", model: "m"})`

`失败 = 记(失败, 无凭证.ok and 无凭证.value == "", "未配置凭证返回空串")`

`return 失败`
