---
import:
  eng: "@engineering"
---

# @exec engineering_test

## main

**建 = eng.应用补丁计划("ws", [{op: "create", path: "src/app.txt", content: "header\nversion = 1\nfooter\n"}, {op: "create", path: "src/dup.txt", content: "x\nx\n"}])**

**原指 = 建.value.files[0].digest**

**越界 = eng.应用补丁计划("ws", [{op: "create", path: "../escape.txt", content: "bad"}])**

**护git = eng.应用补丁计划("ws", [{op: "create", path: ".git/config", content: "bad"}])**

**歧义批 = eng.应用补丁计划("ws", [{op: "replace", path: "src/app.txt", expected_digest: 原指, find: "version = 1", replace: "version = 2"}, {op: "replace", path: "src/dup.txt", find: "x", replace: "y"}])**

**过期 = eng.应用补丁计划("ws", [{op: "replace", path: "src/app.txt", expected_digest: "fp:0:00000000", find: "version = 1", replace: "version = 2"}])**

**查未改 = eng.收集产物清单("ws", ["src/app.txt"])**

**改 = eng.应用补丁计划("ws", [{op: "replace", path: "src/app.txt", expected_digest: 原指, find: "version = 1", replace: "version = 2"}])**

**清单 = eng.收集产物清单("ws", ["src/app.txt", "src/dup.txt"])**

`return {初写数: 建.value.written, 越界码: 越界.code, 护git码: 护git.code, 歧义码: 歧义批.code, 歧义写数: 歧义批.written, 过期码: 过期.code, 失败后未变: 查未改.value.artifacts[0].digest == 原指, 改后摘要变: 改.value.files[0].digest != 原指, 清单数: 清单.value.count, 清单字节: 清单.value.total_bytes}`
