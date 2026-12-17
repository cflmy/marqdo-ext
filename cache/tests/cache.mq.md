---
import:
  cache: "@cache"
---

# @exec cache_test

## main

**c0 = cache.新建(2).value**

**c1 = cache.写入(c0, "k", "v", 60000, 1000).value**

**命中 = cache.读取(c1, "k", 50000)**

**到期 = cache.读取(c1, "k", 61000)**

**c2 = cache.写入(c1, "k2", 42, None, 2000).value**

**超容 = cache.写入(c2, "k3", "overflow", None, 2000)**

**到期后可写 = cache.写入(c2, "k3", "reclaimed", None, 62000)**

**有效数 = cache.数量(到期后可写.value, 62000)**

**坏TTL = cache.写入(c0, "x", 1, 0, 0)**

`return {命中: [命中.hit, 命中.value], 到期: [到期.hit, 到期.value], 超容码: 超容.code, 回收可写: 到期后可写.ok, 有效数: 有效数.value, 坏TTL码: 坏TTL.code}`
