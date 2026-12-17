---
import:
  sec: "@security"
---

# @exec security_test

## main

**直接允许 = sec.权限包含("desk:access,posts:read", "desk:access")**

**直接拒绝 = sec.权限包含("desk:access,posts:read", "admin:delete")**

**策略 = {viewer: ["posts:read"], editor: ["posts:read", "posts:write"]}**

**同租允许 = sec.评估RBAC(策略, {tenant: "t1", roles: ["editor"]}, "posts:write", {tenant: "t1"})**

**缺权拒绝 = sec.评估RBAC(策略, {tenant: "t1", roles: ["viewer"]}, "posts:write", {tenant: "t1"})**

**跨租拒绝 = sec.评估RBAC(策略, {tenant: "t1", roles: ["editor"]}, "posts:read", {tenant: "t2"})**

**空租拒绝 = sec.评估RBAC(策略, {tenant: "", roles: ["editor"]}, "posts:read", {tenant: "t1"})**

**坏策略 = sec.校验角色策略({editor: "not-a-list"})**

`return {直接允许: 直接允许.value.allowed, 直接拒绝: 直接拒绝.value.allowed, 同租允许: 同租允许.value.allowed, 匹配角色: 同租允许.value.matched_role, 缺权允许: 缺权拒绝.value.allowed, 缺权原因: 缺权拒绝.value.reason, 跨租码: 跨租拒绝.code, 空租码: 空租拒绝.code, 坏策略码: 坏策略.code}`
