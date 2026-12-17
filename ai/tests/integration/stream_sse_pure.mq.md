---
import:
  ai: "@ai"
---

# @exec stream_sse_pure_case

## 主流程

`params()`

**`正常流 = ": ping\n\ndata: {\"id\":\"c1\",\"model\":\"m1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hel\"},\"finish_reason\":null}]}\n\ndata: {\"id\":\"c1\",\"model\":\"m1\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo\"},\"finish_reason\":\"stop\"}]}\n\ndata: [DONE]\n\n"`**

**解正常 = ai.parse_stream(正常流, 1024)**

**超限 = ai.parse_stream(正常流, 3)**

**`无结尾 = "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"a\"},\"finish_reason\":null}]}\n\n"`**

**解无结尾 = ai.parse_stream(无结尾, 1024)**

`return {ok: true, value: {content: 解正常.value.content, chunk_count: 解正常.value.chunk_count, finish: 解正常.value.finish, over_code: 超限.code, incomplete_code: 解无结尾.code}}`
