# HTTP 字节编码预算修正 — 2026-11-30

Issue: [marqdo-ext-http#13](https://github.com/cflmy/marqdo-ext/issues)
(consumer: `marqdo-ext-ai` AI-U2). Branch `codex/issue-13-byte-budget`.

## 根因与修复

- `http.文本字节` 每次调用固定 `memory.new(128,128)`（8 MiB），而运行时 region
  在 run 内不回收；`构建请求字节` 对请求行与每个头分别调用，6 头请求约 7 次
  8 MiB 分配，默认 64 MiB 预算下第二次请求即 `resource.exhausted`。
- 修复：
  - `文本字节` 按实际文本码点数申请最小页数（UTF-8 上界 4 字节/码点，上限
    128 页 = 8 MiB），空文本 1 页；
  - `构建请求字节` 先把请求行 + 所有头拼成一个文本，再单次编码，最后 concat
    正文，避免每头一次固定分配；
  - `字节文本` 本已按长度计算页数，无需改动；
  - 公开函数签名与请求字节逐字节结果不变（`构建请求` 文本 API 兼容）。

## 验证（真实执行）

环境：Linux x86_64 / glibc 2.43；CLI `marqdo 3.0.0-rc.6`（candidate
`0f87f856…`）；Bundle `marqdo-stdlib 0.2.0`。

```text
$ MARQDO_BIN=<rc.6> MARQDO_STDLIB_DIR=<0.2.0 Bundle> sh scripts/test.sh
PASS http
1 cases passed
```

新增回归用例（`tests/http.mq.md` + `tests/cases/http.json`）：在默认内存预算下，
用 6 个头连续构造 8 次请求，末次字节长度 169，末次请求文本逐字节符合 HTTP/1.1
（`POST /v1/chat ... Accept: application/json\r\n\r\n{}`）。修复前该循环在第二次
构造即触及 64 MiB 预算（问题单真实探针）。

## 未验证 / 边界

- 真实 127.0.0.1 loopback 多请求闭环（#3）未在本环境执行；本用例验证的是
  报文构造的预算与字节正确性，不是网络交换。
- 未改 CLI/Host/其他组件；未新增 Host 请求；未创建 release/tag。
- 响应体的分块/大响应线性处理（问题单可选第 3 项）未实现，保持 open。
