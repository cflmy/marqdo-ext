---
import:
  doc: "@document"
---

# @exec document_test

## main

**`写初 = doc.写文本有界("patch-demo.md", "header\nalpha beta gamma\n<!-- marqdo-out\nhello-writeback\n-->\nfooter\n")`**

**初读 = doc.读文本有界("patch-demo.md")**

**初摘 = doc.计算内容摘要(初读.value)**

**回写 = doc.提取回写块(初读.value)**

**过期拒 = doc.有界局部编辑("patch-demo.md", "beta", "BETA", "doc:0:0000000000000000")**

**单改 = doc.有界局部编辑("patch-demo.md", "beta", "BETA", 初摘.value)**

**单改后 = doc.读文本有界("patch-demo.md")**

**补丁 = "DECISION: CONTINUE\n<<<\nFIND\nalpha\n===\nREPLACE\nALPHA\n>>>\n<<<\nFIND\ngamma\n===\nREPLACE\nGAMMA\n>>>\n"**

**批改 = doc.应用补丁块("patch-demo.md", 补丁, 单改.value.new_digest)**

**批改后 = doc.读文本有界("patch-demo.md")**

**歧义原文 = "dup dup"**

**歧义拒 = doc.局部替换文本(歧义原文, "dup", "X")**

**半坏补丁 = "<<<\nFIND\nALPHA\n===\nREPLACE\nSHOULD_NOT_APPLY\n>>>\n<<<\nFIND\nMISSING\n===\nREPLACE\nX\n>>>\n"**

**原子拒 = doc.应用补丁块("patch-demo.md", 半坏补丁, 批改.value.new_digest)**

**原子未变 = doc.读文本有界("patch-demo.md").value == 批改后.value**

**自目录 = doc.目录()**

`return {写初: 写初.ok, 回写: 回写.value, 过期码: 过期拒.code, 单改数: 单改.value.applied, 批改数: 批改.value.applied, 最终内容: 批改后.value, 歧义码: 歧义拒.code, 原子拒码: 原子拒.code, 原子未变: 原子未变, 自目录ok: 自目录.ok}`
