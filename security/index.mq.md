
# @exec security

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

## 拆分逗号权限

`params(权限串)`

**点 = text.codepoints(权限串)**

**结果 = []**

**当前 = ""**

**i = 0**

`while i < 长度(点)`

**c = 点[i]**

`if c == 44`

`if 当前 != ""`

**结果 = list.append(结果, 当前)**

`end`
**当前 = ""**

`else`
`if c != 32 and c != 9`

**当前 = 当前 + text.from_codepoint(c)**

`end`
`end`
**i = i + 1**

`end`
`if 当前 != ""`

**结果 = list.append(结果, 当前)**

`end`
`return 结果`

## 权限包含

`params(权限表, 所需)`

纯业务权限检查（不等于、也不授予任何宿主能力）。支持 List<Text> 或逗号分隔权限串。

`if 类型(所需) != "Text" or 所需 == ""`

`return 失败("security.invalid_permission", "所需权限必须是非空文本")`

`end`
**表 = []**

`if 类型(权限表) == "List"`

**表 = 权限表**

`else`
`if 类型(权限表) == "Text"`

**表 = 拆分逗号权限(权限表)**

`else`
`if true`

`return 失败("security.invalid_permission", "权限集合必须是列表或逗号分隔文本")`

`end`
`end`
`end`
**允许 = 列表包含(表, 所需)**

`return 成功({allowed: 允许, needed: 所需})`

## 校验租户边界

`params(主体租户, 资源租户)`

严格隔离多租户边界：任一租户标识为空或两者不一致均拒绝，防止跨租户访问。

`if 类型(主体租户) != "Text" or 主体租户 == "" or 类型(资源租户) != "Text" or 资源租户 == ""`

`return 失败("security.invalid_tenant", "主体与资源租户标识必须均为非空文本")`

`end`
`if 主体租户 != 资源租户`

`return 失败("security.cross_tenant_denied", "拒绝跨租户访问")`

`end`
`return 成功({tenant: 主体租户, isolated: true})`

## 校验角色策略

`params(角色映射)`

`if 类型(角色映射) != "Map"`

`return 失败("security.invalid_policy", "角色权限策略必须是 Map<Role, List<Permission>>")`

`end`
**键表 = map.keys(角色映射)**

**i = 0**

`while i < 长度(键表)`

**权限 = map.get(角色映射, 键表[i])**

`if 类型(权限) != "List"`

`return 失败("security.invalid_policy", "角色权限必须为文本列表")`

`end`
**i = i + 1**

`end`
`return 成功(角色映射)`

## 评估RBAC

`params(策略, 主体, 操作, 资源)`

默认拒绝的业务 RBAC 与租户隔离判定（纯数据评估，绝不赋予宿主文件系统/网络/进程权限）：
1. 校验主体与资源的租户一致（跨租户报 security.cross_tenant_denied）；
2. 展开主体角色在策略中的显式权限并检查是否包含 操作；未命中报 allowed=false 与 reason。

**策校 = 校验角色策略(策略)**

`if not 策校.ok`

`return 策校`

`end`
`if 类型(主体) != "Map" or not map.has(主体, "tenant") or not map.has(主体, "roles")`

`return 失败("security.invalid_subject", "主体必须包含 tenant 与 roles")`

`end`
`if 类型(资源) != "Map" or not map.has(资源, "tenant")`

`return 失败("security.invalid_resource", "资源必须包含 tenant")`

`end`
`if 类型(操作) != "Text" or 操作 == ""`

`return 失败("security.invalid_permission", "操作必须是非空文本")`

`end`
**租校 = 校验租户边界(主体.tenant, 资源.tenant)**

`if not 租校.ok`

`return 租校`

`end`
**角色表 = 主体.roles**

`if 类型(角色表) != "List"`

`return 失败("security.invalid_subject", "主体 roles 必须是文本列表")`

`end`
**i = 0**

`while i < 长度(角色表)`

**角 = 角色表[i]**

`if 类型(角) == "Text" and map.has(策略, 角)`

**权表 = map.get(策略, 角)**

`if 列表包含(权表, 操作)`

`return 成功({allowed: true, tenant: 主体.tenant, matched_role: 角, action: 操作})`

`end`
`end`
**i = i + 1**

`end`
`return 成功({allowed: false, tenant: 主体.tenant, matched_role: None, action: 操作, reason: "permission_not_granted"})`
