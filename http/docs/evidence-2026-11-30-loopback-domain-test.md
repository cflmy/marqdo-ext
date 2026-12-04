# HTTP-over-TCP loopback 领域测试（issue #3）

Date: 2026-11-30. Branch: `codex/issue-3-loopback-domain`.
Related: `marqdo-ext-http#3`（真实 loopback 领域测试）、`#13`（字节预算）、
`marqdo-cli` 通用 TCP round-trip。

## 1. 交付

- `tests/loopback.mq.md`：真实消费者工程通过 `@http` 显式 Package 导入，使用
  CLI 通用资源能力（`resource.open("tcp","127.0.0.1:PORT",["read","write"])`、
  `resource.read/write/close`）完成**同一程序内两次真实 HTTP/1.1 交换**：
  GET `/one` 与 POST `/two`，请求由 `http.构建请求字节` 生成，响应由
  `http.解析响应字节` 解析，正文经 `http.字节文本` 解码（含非 ASCII 中文）。
  测试文档只读取端口环境变量（显式 `--allow-env HTTP_TEST_PORT`），网络仅
  `--allow-net 127.0.0.1`。
- `scripts/loopback_server.py`：确定性 loopback HTTP 服务器，逐连接读取请求
  head + Content-Length body，按路径返回固定状态/正文并记录所有请求；
  测试结束由 runner 校验请求数、方法、路径与正文。
- `scripts/run_cases.py`：新增 `kind: loopback` 支持（启动/回收服务器、
  端口注入、网络/环境 grant、请求记录断言），默认纯解析 case 行为不变。
- `tests/cases/loopback.json`：断言 `GET /one → 200 第一个`、
  `POST /two → 201 第二个` 与请求记录 `method/path/body`。

## 2. 验证（真实执行，Linux x86_64 / glibc 2.43）

输入：CLI `3.0.0-rc.6`（candidate `afea4f9`，含通用资源能力）、Bundle
`marqdo-stdlib 0.3.0`（tree `sha256:4e47b0ff…`）。

```text
$ MARQDO_BIN=<cli> MARQDO_STDLIB_DIR=<bundle> sh scripts/test.sh
PASS http
PASS loopback
2 cases passed
```

组件 CI 镜像的 CLI 已提供通用 `resource.open/read/write` 与 `env.get`
（该 loopback case 不依赖 `document.*`），因此默认 CI 可以直接运行；
平台 Woodpecker 结果以 PR 记录为准。

## 3. 边界 / 未验证

- 覆盖：真实 TCP、两次请求、非 ASCII、请求/响应字节、请求记录、EOF 读取循环。
- chunked/失败路径的纯解析负例继续由既有 `http` case 覆盖；真实 loopback 的
  超时/连接拒绝负例未加入（资源层错误不可作为 result 分支，属 Host 行为），
  保持 UNVERIFIED。
- 根组合候选固定本提交后，`scripts/acceptance-stdlib.py` 的 explicit-package
  门禁需在根 PR 复跑（本仓单不冒充根验收）。
- 未修改 CLI/Host/其他组件；未新增 Host 请求；未创建 release。
