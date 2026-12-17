---
import:
  br: "@browser"
---

# @exec browser_test

## main

**文0 = br.新建文档("Demo", 16).value**

**`文1 = br.挂载节点(文0, "root", "btn-1", "button", "<b>Save</b>", {role: "button"}).value`**

**坏标签 = br.挂载节点(文1, "root", "bad-1", "script", "alert(1)", {})**

**坏属性 = br.挂载节点(文1, "root", "bad-2", "button", "x", {onclick: "alert(1)"})**

**坏HTML = br.挂载节点(文1, "root", "bad-3", "div", "", {innerHTML: "x"})**

**坏URL = br.挂载节点(文1, "root", "bad-4", "a", "link", {href: "javascript:alert(1)"})**

**文2 = br.派发事件(文1, "btn-1", "click", {x: 10}).value**

**坏事件 = br.派发事件(文2, "btn-1", "eval", {})**

**文3 = br.写入存储(文2, "local", "theme", "dark").value**

**文4 = br.写入存储(文3, "session", "step", "2").value**

**超额 = br.写入存储(文4, "local", "big", "0123456789abcdef")**

**跨区空 = br.读取存储(文4, "session", "theme").value == None**

**本区值 = br.读取存储(文4, "local", "theme").value**

**文5 = br.清空存储(文4, "session").value**

**清后留 = br.读取存储(文5, "local", "theme").value**

**清后空 = br.读取存储(文5, "session", "step").value == None**

**按钮 = map.get(文5.nodes, "btn-1")**

`return {节点文本惰性: not 按钮.raw_html, 坏标签码: 坏标签.code, 坏属性码: 坏属性.code, 坏HTML码: 坏HTML.code, 坏URL码: 坏URL.code, 事件数: 长度(文5.event_log), 坏事件码: 坏事件.code, 超额码: 超额.code, 跨区空: 跨区空, 本区值: 本区值, 清后留: 清后留, 清后空: 清后空}`
