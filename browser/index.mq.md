# @exec browser

## 成功

`params(值)`

`return {ok: true, value: 值}`

## 失败

`params(代码, 消息)`

`return {ok: false, code: 代码, message: 消息}`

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

## 转小写ASCII

`params(内容)`

**点 = text.codepoints(内容)**

**结果 = ""**

**i = 0**

`while i < 长度(点)`

**c = 点[i]**

`if c >= 65 and c <= 90`

**结果 = 结果 + text.from_codepoint(c + 32)**

`else`
`if true`

**结果 = 结果 + text.from_codepoint(c)**

`end`
`end`
**i = i + 1**

`end`
`return 结果`

## 前缀匹配

`params(内容, 前缀)`

**源 = text.codepoints(内容)**

**标 = text.codepoints(前缀)**

`if 长度(源) < 长度(标)`

`return false`

`end`
**i = 0**

`while i < 长度(标)`

`if 源[i] != 标[i]`

`return false`

`end`
**i = i + 1**

`end`
`return true`

## 去前导空白

`params(内容)`

**点 = text.codepoints(内容)**

**i = 0**

`while i < 长度(点) and (点[i] == 32 or 点[i] == 9 or 点[i] == 10 or 点[i] == 13)`

**i = i + 1**

`end`
**结果 = ""**

`while i < 长度(点)`

**结果 = 结果 + text.from_codepoint(点[i])**

**i = i + 1**

`end`
`return 结果`

## 校验安全标签

`params(标签)`

仅允许受控语义与结构标签；显式拒绝 script/iframe/style/svg 等危险或可注入标签。

`if 类型(标签) != "Text" or 标签 == ""`

`return 失败("browser.unsafe_tag", "DOM 标签必须是非空文本")`

`end`
**小 = 转小写ASCII(标签)**

**白名单 = ["div", "section", "main", "header", "footer", "nav", "article", "h1", "h2", "h3", "p", "span", "ul", "ol", "li", "button", "input", "label", "form", "a", "img", "table", "tr", "td", "th"]**

`if not 列表包含(白名单, 小)`

`return 失败("browser.unsafe_tag", "禁止使用未列入白名单或可注入的标签: " + 标签)`

`end`
`return 成功(小)`

## 校验安全URL

`params(地址)`

`if 类型(地址) != "Text"`

`return 失败("browser.unsafe_url", "URL 属性值必须是文本")`

`end`
**规 = 转小写ASCII(去前导空白(地址))**

`if 前缀匹配(规, "javascript:") or 前缀匹配(规, "vbscript:") or 前缀匹配(规, "data:text/html")`

`return 失败("browser.unsafe_url", "禁止可执行协议 URL")`

`end`
`return 成功(地址)`

## 校验安全属性

`params(属性映射)`

禁止 on* 内联事件脚本属性、innerHTML/outerHTML/srcdoc 原始 HTML 注入属性以及可执行 URL。

`if 类型(属性映射) != "Map"`

`return 失败("browser.invalid_attrs", "节点属性必须是 Map")`

`end`
**键表 = map.keys(属性映射)**

**清洁 = {}**

**i = 0**

`while i < 长度(键表)`

**键 = 键表[i]**

**值 = map.get(属性映射, 键)**

`if 类型(值) != "Text"`

`return 失败("browser.invalid_attrs", "节点属性值必须是文本: " + 键)`

`end`
**小键 = 转小写ASCII(键)**

`if 前缀匹配(小键, "on") or 小键 == "innerhtml" or 小键 == "outerhtml" or 小键 == "srcdoc"`

`return 失败("browser.unsafe_attribute", "禁止 HTML 或内联脚本注入属性: " + 键)`

`end`
`if 小键 == "href" or 小键 == "src" or 小键 == "action"`

**校 = 校验安全URL(值)**

`if not 校.ok`

`return 校`

`end`
`end`
**清洁 = map.set(清洁, 小键, 值)**

**i = i + 1**

`end`
`return 成功(清洁)`

## 新建文档

`params(标题 = "", 存储上限 = 65536)`

创建有限、确定、离线的浏览器宿主文档状态模型（含根节点、隔离的 local/session 存储与事件日志）。

`if 类型(标题) != "Text"`

`return 失败("browser.invalid_title", "文档标题必须是文本")`

`end`
`if 类型(存储上限) != "Int" or 存储上限 < 1`

`return 失败("browser.invalid_quota", "存储上限必须是正整数")`

`end`
**根 = {id: "root", tag: "main", text: "", attrs: {}, children: []}**

`return 成功({title: 标题, root_id: "root", nodes: {root: 根}, storage: {local: {}, session: {}}, storage_quota: 存储上限, event_log: []})`

## 挂载节点

`params(文档, 父编号, 节点编号, 标签, 文本内容 = "", 属性映射 = {})`

在受控 DOM 树下挂载纯数据节点；文本按惰性纯文本保存，绝不按 HTML 解析。

`if 类型(文档) != "Map" or not map.has(文档, "nodes")`

`return 失败("browser.invalid_document", "文档状态无效")`

`end`
`if 类型(父编号) != "Text" or not map.has(文档.nodes, 父编号)`

`return 失败("browser.node_not_found", "父节点不存在: " + 文本(父编号))`

`end`
`if 类型(节点编号) != "Text" or 节点编号 == ""`

`return 失败("browser.invalid_node_id", "节点编号必须是非空文本")`

`end`
`if map.has(文档.nodes, 节点编号)`

`return 失败("browser.duplicate_node", "节点编号已存在: " + 节点编号)`

`end`
`if 类型(文本内容) != "Text"`

`return 失败("browser.invalid_text", "节点文本必须是纯文本")`

`end`
**标校 = 校验安全标签(标签)**

`if not 标校.ok`

`return 标校`

`end`
**属校 = 校验安全属性(属性映射)**

`if not 属校.ok`

`return 属校`

`end`
**新节点 = {id: 节点编号, tag: 标校.value, text: 文本内容, attrs: 属校.value, children: [], raw_html: false}**

**父节点 = map.get(文档.nodes, 父编号)**

**新子表 = list.append(父节点.children, 节点编号)**

**新父 = map.set(父节点, "children", 新子表)**

**点集1 = map.set(文档.nodes, 父编号, 新父)**

**点集2 = map.set(点集1, 节点编号, 新节点)**

`return 成功(map.set(文档, "nodes", 点集2))`

## 派发事件

`params(文档, 目标编号, 事件名, 载荷 = {})`

在有限事件预算内记录标准 UI 事件，不触发任意业务脚本执行。

`if 类型(文档) != "Map" or not map.has(文档, "nodes")`

`return 失败("browser.invalid_document", "文档状态无效")`

`end`
`if 类型(目标编号) != "Text" or not map.has(文档.nodes, 目标编号)`

`return 失败("browser.node_not_found", "事件目标节点不存在: " + 文本(目标编号))`

`end`
**白事件 = ["click", "input", "change", "submit", "focus", "blur", "keydown"]**

`if 类型(事件名) != "Text" or not 列表包含(白事件, 事件名)`

`return 失败("browser.unsupported_event", "不支持或非白名单事件: " + 文本(事件名))`

`end`
`if 类型(载荷) != "Map"`

`return 失败("browser.invalid_payload", "事件载荷必须是 Map")`

`end`
`if 长度(文档.event_log) >= 256`

`return 失败("browser.event_limit_exceeded", "浏览器事件队列达到 256 条上限")`

`end`
**记录 = {seq: 长度(文档.event_log) + 1, target: 目标编号, event: 事件名, payload: 载荷}**

**新日志 = list.append(文档.event_log, 记录)**

`return 成功(map.set(文档, "event_log", 新日志))`

## 计算存储占用

`params(分区映射)`

**键表 = map.keys(分区映射)**

**总 = 0**

**i = 0**

`while i < 长度(键表)`

**k = 键表[i]**

**v = map.get(分区映射, k)**

**总 = 总 + 长度(text.codepoints(k)) + 长度(text.codepoints(v))**

**i = i + 1**

`end`
`return 总`

## 写入存储

`params(文档, 分区, 键, 值)`

按 local / session 分区隔离写入浏览器键值存储，严格执行存储配额限制。

`if 类型(文档) != "Map" or not map.has(文档, "storage")`

`return 失败("browser.invalid_document", "文档状态无效")`

`end`
`if 分区 != "local" and 分区 != "session"`

`return 失败("browser.invalid_storage_scope", "存储分区仅支持 local 或 session")`

`end`
`if 类型(键) != "Text" or 键 == "" or 类型(值) != "Text"`

`return 失败("browser.invalid_storage_entry", "存储键必须是非空文本，值必须是文本")`

`end`
**旧区 = map.get(文档.storage, 分区)**

**新区 = map.set(旧区, 键, 值)**

`if 计算存储占用(新区) > 文档.storage_quota`

`return 失败("browser.quota_exceeded", "浏览器存储超过配额上限")`

`end`
**新存 = map.set(文档.storage, 分区, 新区)**

`return 成功(map.set(文档, "storage", 新存))`

## 读取存储

`params(文档, 分区, 键)`

`if 类型(文档) != "Map" or not map.has(文档, "storage")`

`return 失败("browser.invalid_document", "文档状态无效")`

`end`
`if 分区 != "local" and 分区 != "session"`

`return 失败("browser.invalid_storage_scope", "存储分区仅支持 local 或 session")`

`end`
`if 类型(键) != "Text" or 键 == ""`

`return 失败("browser.invalid_storage_entry", "存储键必须是非空文本")`

`end`
**区 = map.get(文档.storage, 分区)**

`if not map.has(区, 键)`

`return 成功(None)`

`end`
`return 成功(map.get(区, 键))`

## 清空存储

`params(文档, 分区)`

`if 类型(文档) != "Map" or not map.has(文档, "storage")`

`return 失败("browser.invalid_document", "文档状态无效")`

`end`
`if 分区 != "local" and 分区 != "session"`

`return 失败("browser.invalid_storage_scope", "存储分区仅支持 local 或 session")`

`end`
**新存 = map.set(文档.storage, 分区, {})**

`return 成功(map.set(文档, "storage", 新存))`
