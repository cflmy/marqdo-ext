---
import:
  http: "@http"
---

# @exec http_protocols

## main

**url1 = http.解析URL("https://example.com:8443/a/b?x=1&y=2#frag")**

**url_ipv6 = http.解析URL("http://[::1]:8080/ping")**

**url_bad_port = http.解析URL("https://example.com:70000/a")**

**url_bad_space = http.解析URL("https://example.com/a b")**

**q1 = http.解析查询("a=1&b=hi%20x&a=2")**

**q1_str = http.格式化查询(q1.value)**

**q_bad = http.解析查询("a=%ZZ")**

**c_req = http.解析Cookie("session=abc123; theme=dark")**

**c_resp = http.解析Cookie("id=42; Path=/; HttpOnly; Secure; SameSite=Lax, theme=light; Max-Age=3600", true)**

**c_bad = http.解析Cookie("badcookie")**

**边界 = "----WebKitFormBoundary7MA4YWxkTrZu0gW"**

**`多段体 = "--" + 边界 + "\nContent-Disposition: form-data; name=\"title\"\n\nHello\n--" + 边界 + "\nContent-Disposition: form-data; name=\"file\"; filename=\"a.txt\"\nContent-Type: text/plain\n\nfile body\n--" + 边界 + "--\n"`**

**mp = http.解析多段(多段体, 边界)**

**`mp_bad = http.解析多段("--" + 边界 + "\nContent-Disposition: form-data; name=\"x\"\n\nhi\n", 边界)`**

**sse = http.解析SSE(": keepalive\nevent: update\nid: 7\nretry: 1500\ndata: line1\ndata: line2\n\ndata: plain\n\n")**

`return {url1: url1.value, url_ipv6: url_ipv6.value, bad_port: url_bad_port.code, bad_space: url_bad_space.code, q1: q1.value, q1_str: q1_str.value, q_bad: q_bad.code, c_req: c_req.value, c_resp: c_resp.value, c_bad: c_bad.code, mp: mp.value, mp_bad: mp_bad.code, sse: sse.value}`
