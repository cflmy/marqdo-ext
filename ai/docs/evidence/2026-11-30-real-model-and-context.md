# ext-ai 真实模型 smoke 与上下文边界 — 2026-11-30

Issues: [marqdo-ext-ai#4](https://github.com/cflmy/marqdo-ext/issues)
(real-model acceptance), [#3](https://github.com/cflmy/marqdo-ext/issues)
(context boundary P1). Branch `codex/issue-3-4-context-and-real-model`.

## 1. 输入身份

- CLI：`marqdo 3.0.0-rc.6`（candidate `0f87f856…`）。
- Bundle：`marqdo-stdlib 0.2.0`（tree `sha256:db905508…`）。
- 本仓候选：见本 PR head。
- HTTP 依赖：`marqdo-ext-http` candidate `d0d654179e921b91fe2cfb9a47b0215202076a36`
  （#13 字节预算修复；PR 合并后本仓 lock 更新到合并提交并重新记录）。
- 模型端点/模型：`llm.cflmy.cn:443` / `deepseek-flash`（开发配置，非承诺）。
  凭据只通过 `CFLMY_API_KEY` 环境名传入，报告不记录凭据。

## 2. 真实验收执行

```sh
set -a; . .env.local; set +a          # 维护者本地凭据，未写入仓库
MARQDO_BIN=<rc.6> MARQDO_STDLIB_DIR=<0.2.0 Bundle> \
MARQDO_AI_CREDENTIAL_ENV=CFLMY_API_KEY \
MARQDO_AI_OUT=docs/evidence/real-model-2026-11-30 \
  sh scripts/real_model_smoke.sh
```

| 尝试 | 结果 |
|---|---|
| 1 | FAIL：`runtime error[host.error]: tls read failed: Resource temporarily unavailable (os error 11)` |
| 2 | FAIL：同一错误 |
| 3 | FAIL：同一错误 |
| 4 | **PASS** |

PASS 报告（`real-model-smoke.json`）：

```json
{"status": "PASS", "endpoint": "llm.cflmy.cn:443",
 "configured_model": "deepseek-flash", "reported_model": "deepseek-flash",
 "finish": "stop", "label_validated_local": true, "credential_recorded": false}
```

结论：真实鉴权/请求/响应解析/模型名与 finish/本地标签校验的协议路径
`real-api-verified`（PASS 尝试）；但 3/4 次出现瞬时 TLS 读错误，**不能**把该状态
当作稳定 CI 门禁。瞬时错误归为传输层不稳定，需上游复核（CLI TLS/resource 读或网关
限流）；本报告如实保留失败与通过两类证据，不重试到只留 PASS。

未验证（`not-run`）：
- 结构化输出/工具调用数据的真实请求验收（本包当前不声明支持）；
- 主仓库受保护工作流的真实 Secrets/固定 SHA 归档；
- 服务异常 401/403/超时/5xx 的**真实**证据（现有为 fixture 负例，不冒充真实）；
- Beta/Stable 门禁联动。

## 3. 上下文边界（#3 P1）

新增 `docs/CONTEXT-BOUNDARY.md`：职责表、必选/参考两类输入、与 CLI #24/Knowledge
的组合约定、预算/失败语义、安全负例清单、状态边界。要点：

- 调用方选择锚点、构造上下文、读取正文、控制流程；ext-ai 只处理显式输入；
- `context` 是数据不是系统指令；模型输出是候选，必须经过程序/本地校验；
- 一次调用至多一次模型请求，无自动重试/多轮/静默截断；网络/环境必须显式授权；
- 不新增索引/解析/文档规范；#24 就绪前 C01/C03/I08 保持 BLOCKED。

## 4. 上游闭合状态

| 上游 | 状态 |
|---|---|
| AI-U2 `marqdo-ext-http#13` | 修复候选 `d0d6541` 已在本仓 lock 中固定；真实 smoke 已用该候选通过（单请求） |
| AI-U2b `marqdo-std-data#13` | 严格入口候选已交付（`json.严格解析`）；本包词法兜底可在 Bundle 更新后移除（另行跟进） |
| AI-U1 `marqdo-cli#24` | 未实现；C01/C03/I08 仍 BLOCKED |
