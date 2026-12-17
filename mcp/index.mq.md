---
import:
  json: "std:data/json"
---

# @exec mcp

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

## UTF8字节长度

`params(内容)`

**点 = text.codepoints(内容)**

**总 = 0**

**i = 0**

`while i < 长度(点)`

**c = 点[i]**

`if c < 128`

**总 = 总 + 1**

`else`
`if c < 2048`

**总 = 总 + 2**

`else`
`if c < 65536`

**总 = 总 + 3**

`else`
`if true`

**总 = 总 + 4**

`end`
`end`
`end`
`end`
**i = i + 1**

`end`
`return 总`

## 校验请求编号

`params(编号)`

`if 类型(编号) != "Int" and 类型(编号) != "Text"`

`return 失败("mcp.invalid_id", "JSON-RPC 请求编号必须是整数或文本")`

`end`
`if 类型(编号) == "Text" and 编号 == ""`

`return 失败("mcp.invalid_id", "JSON-RPC 请求编号文本不能为空")`

`end`
`return 成功(编号)`

## 列表包含

`params(列表, 目标)`

**i = 0**

`while i < 长度(列表)`

`if 列表[i] == 目标`

`return true`

`end`
**i = i + 1**

`end`
`return false`

## 构建初始化请求

`params(编号, 客户端名, 客户端版本)`

构建 MCP JSON-RPC 2.0 initialize 请求（纯数据，不触发任何网络或子进程副作用）。

**号校 = 校验请求编号(编号)**

`if not 号校.ok`

`return 号校`

`end`
`if 类型(客户端名) != "Text" or 客户端名 == "" or 类型(客户端版本) != "Text" or 客户端版本 == ""`

`return 失败("mcp.invalid_client", "客户端名与客户端版本必须是非空文本")`

`end`
**消息 = {jsonrpc: "2.0", id: 编号, method: "initialize", "params": {protocolVersion: "2024-11-05", capabilities: {}, clientInfo: {name: 客户端名, version: 客户端版本}}}**

`return 成功({request: 消息, json: json.格式化(消息)})`

## 构建工具列表请求

`params(编号)`

构建 MCP JSON-RPC 2.0 tools/list 请求。

**号校 = 校验请求编号(编号)**

`if not 号校.ok`

`return 号校`

`end`
**消息 = {jsonrpc: "2.0", id: 编号, method: "tools/list", "params": {}}**

`return 成功({request: 消息, json: json.格式化(消息)})`

## 构建工具调用请求

`params(编号, 工具名, 参数映射)`

构建 MCP JSON-RPC 2.0 tools/call 请求（基础构造器，不校验工具目录与授权；受控调用请使用 校验并构建已登记调用）。

**号校 = 校验请求编号(编号)**

`if not 号校.ok`

`return 号校`

`end`
`if 类型(工具名) != "Text" or 工具名 == ""`

`return 失败("mcp.invalid_tool_name", "工具名必须是非空文本")`

`end`
`if 类型(参数映射) != "Map"`

`return 失败("mcp.invalid_arguments", "工具参数必须是 Map")`

`end`
**消息 = {jsonrpc: "2.0", id: 编号, method: "tools/call", "params": {name: 工具名, arguments: 参数映射}}**

`return 成功({request: 消息, json: json.格式化(消息)})`

## 解析信封

`params(响应文本, 最大字节)`

`if 类型(响应文本) != "Text"`

`return 失败("mcp.invalid_response", "响应内容必须是文本")`

`end`
`if 类型(最大字节) != "Int" or 最大字节 < 1`

`return 失败("mcp.invalid_limit", "最大响应字节数必须是正整数")`

`end`
**字节数 = UTF8字节长度(响应文本)**

`if 字节数 > 最大字节`

`return 失败("mcp.response_too_large", "MCP 响应超过最大字节限制")`

`end`
**解 = json.严格解析(响应文本)**

`if not 解.ok`

`return 失败("mcp.invalid_json", "MCP 响应不是合法严格 JSON: " + 解.message)`

`end`
**体 = 解.value**

`if 类型(体) != "Map"`

`return 失败("mcp.invalid_response", "MCP JSON-RPC 响应顶层必须是对象")`

`end`
`if not map.has(体, "jsonrpc") or map.get(体, "jsonrpc") != "2.0"`

`return 失败("mcp.invalid_response", "MCP 响应缺少 jsonrpc=2.0 版本声明")`

`end`
`if map.has(体, "error")`

**错 = map.get(体, "error")**

**错码 = -32603**

**错讯 = "MCP RPC 错误"**

`if 类型(错) == "Map"`

`if map.has(错, "code") and 类型(map.get(错, "code")) == "Int"`

**错码 = map.get(错, "code")**

`end`
`if map.has(错, "message") and 类型(map.get(错, "message")) == "Text"`

**错讯 = map.get(错, "message")**

`end`
`end`
`return {ok: false, code: "mcp.rpc_error", message: 错讯, rpc_code: 错码}`

`end`
`if not map.has(体, "result") or 类型(map.get(体, "result")) != "Map"`

`return 失败("mcp.invalid_response", "MCP 响应缺少对象型 result")`

`end`
**号 = None**

`if map.has(体, "id")`

**号 = map.get(体, "id")**

`end`
`return 成功({id: 号, result: map.get(体, "result"), bytes: 字节数})`

## 解析工具列表响应

`params(响应文本, 最大字节 = 1048576)`

解析 MCP tools/list 响应并返回惰性工具目录。工具 description 仅作为不可执行数据保存，绝不解析或执行其中的提示文本。

**封 = 解析信封(响应文本, 最大字节)**

`if not 封.ok`

`return 封`

`end`
**结果 = 封.value.result**

`if not map.has(结果, "tools") or 类型(map.get(结果, "tools")) != "List"`

`return 失败("mcp.invalid_tools", "tools/list 响应缺少 tools 列表")`

`end`
**原表 = map.get(结果, "tools")**

**工具表 = []**

**索引 = {}**

**i = 0**

`while i < 长度(原表)`

**项 = 原表[i]**

`if 类型(项) != "Map" or not map.has(项, "name") or 类型(map.get(项, "name")) != "Text" or map.get(项, "name") == ""`

`return 失败("mcp.invalid_tools", "工具描述符缺少非空文本 name")`

`end`
**名 = map.get(项, "name")**

`if map.has(索引, 名)`

`return 失败("mcp.duplicate_tool", "工具目录中存在重复工具名: " + 名)`

`end`
**描述 = ""**

`if map.has(项, "description")`

`if 类型(map.get(项, "description")) != "Text"`

`return 失败("mcp.invalid_tools", "工具 description 必须是文本")`

`end`
**描述 = map.get(项, "description")**

`end`
**模式 = {}**

`if map.has(项, "inputSchema")`

`if 类型(map.get(项, "inputSchema")) != "Map"`

`return 失败("mcp.invalid_tools", "工具 inputSchema 必须是对象")`

`end`
**模式 = map.get(项, "inputSchema")**

`end`
**规范项 = {name: 名, description: 描述, inputSchema: 模式, executable: false}**

**工具表 = list.append(工具表, 规范项)**

**索引 = map.set(索引, 名, 规范项)**

**i = i + 1**

`end`
`return 成功({id: 封.value.id, tools: 工具表, by_name: 索引, bytes: 封.value.bytes})`

## 校验并构建已登记调用

`params(工具目录, 允许工具, 编号, 工具名, 参数映射)`

受控 MCP 工具调用入口：拒绝未知工具、未在显式 允许工具 白名单中的工具，以及缺失 inputSchema.required 必填参数的调用。

`if 类型(工具目录) != "Map" or not map.has(工具目录, "by_name") or 类型(map.get(工具目录, "by_name")) != "Map"`

`return 失败("mcp.invalid_catalog", "工具目录必须来自 解析工具列表响应")`

`end`
`if 类型(工具名) != "Text" or 工具名 == ""`

`return 失败("mcp.invalid_tool_name", "工具名必须是非空文本")`

`end`
**索引 = map.get(工具目录, "by_name")**

`if not map.has(索引, 工具名)`

`return 失败("mcp.unknown_tool", "未知 MCP 工具: " + 工具名)`

`end`
`if 类型(允许工具) != "List" or not 列表包含(允许工具, 工具名)`

`return 失败("mcp.unauthorized_tool", "工具未获显式授权: " + 工具名)`

`end`
`if 类型(参数映射) != "Map"`

`return 失败("mcp.invalid_arguments", "工具参数必须是 Map")`

`end`
**定义 = map.get(索引, 工具名)**

**模式 = map.get(定义, "inputSchema")**

`if 类型(模式) == "Map" and map.has(模式, "required")`

**必填 = map.get(模式, "required")**

`if 类型(必填) != "List"`

`return 失败("mcp.invalid_tools", "工具 inputSchema.required 必须是列表")`

`end`
**i = 0**

`while i < 长度(必填)`

**键 = 必填[i]**

`if 类型(键) == "Text" and not map.has(参数映射, 键)`

`return 失败("mcp.invalid_arguments", "工具调用缺少必填参数: " + 键)`

`end`
**i = i + 1**

`end`
`end`
`return 构建工具调用请求(编号, 工具名, 参数映射)`

## 解析调用响应

`params(响应文本, 最大字节 = 1048576)`

解析 MCP tools/call 响应，严格校验大小上限、JSON-RPC 错误、content 列表与 isError 标志。

**封 = 解析信封(响应文本, 最大字节)**

`if not 封.ok`

`return 封`

`end`
**结果 = 封.value.result**

`if not map.has(结果, "content") or 类型(map.get(结果, "content")) != "List"`

`return 失败("mcp.invalid_result", "tools/call 响应缺少 content 列表")`

`end`
**是错 = false**

`if map.has(结果, "isError")`

`if 类型(map.get(结果, "isError")) != "Bool"`

`return 失败("mcp.invalid_result", "tools/call 响应 isError 必须是 Bool")`

`end`
**是错 = map.get(结果, "isError")**

`end`
`return 成功({id: 封.value.id, content: map.get(结果, "content"), is_error: 是错, bytes: 封.value.bytes})`
