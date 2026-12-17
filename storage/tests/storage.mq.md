---
import:
  store: "@storage"
---

# @exec storage_test

## main

**写 = store.写入对象("bucket", "tenant-a/raw.bin", [0, 255, 128])**

**读 = store.读取对象("bucket", "tenant-a/raw.bin")**

**缺失 = store.读取对象("bucket", "tenant-a/missing.bin")**

**越界1 = store.写入对象("bucket", "../escape.bin", [1])**

**越界2 = store.读取对象("bucket", "/etc/passwd")**

**`越界3 = store.写入对象("bucket", "a\\b", [1])`**

**删 = store.删除对象("bucket", "tenant-a/raw.bin")**

**删后缺 = store.读取对象("bucket", "tenant-a/raw.bin")**

`return {写长: 写.value.bytes, 读回: 读.value, 缺失码: 缺失.code, 越界码: [越界1.code, 越界2.code, 越界3.code], 删ok: 删.ok, 删后码: 删后缺.code}`
