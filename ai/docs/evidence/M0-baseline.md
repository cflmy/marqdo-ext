# M0 基线记录（AI-00）

日期：2026-11-29（Asia/Shanghai）
平台：Linux x86_64（glibc 2.39），容器运行于 Docker；网络仅可达权威内部服务（`git.cflmy.cn`、`ci.cflmy.cn`、`llm.cflmy.cn`），公共外网不可达。
判定纪律：只有实际执行并观察到结果的项写 PASS；声明或阅读源码不算探针通过。

## 1. 权威输入

| 项 | 值 | 来源 |
|---|---|---|
| CLI 产品版本 | `marqdo 3.0.0-rc.6` | `marqdo --version` |
| CLI source SHA | `63776735e924ade279cdf59d5c733dc24bfdabbb` | 发行包 `SOURCE_SHA` / `RELEASE_INFO.json` |
| CLI 二进制 SHA-256 | `4f12e6b8a2edb327c0d9ab6165f74e8e88a01b05350527e3aade6f52d4f7a06c`（size 12748136） | `RELEASE_INFO.json` |
| 默认 Bundle | `stdlib/`（18 个文件，digest 由 CLI 校验） | 发行包 |
| Analysis / Observation / lock / plugin ABI | 3 / 1 / 4 / 1.x | `RELEASE_INFO.json` |
| `marqdo-ext-http` 固定提交 | `8651d588b1b0d2af75363ac550f6fa0a141c4366`（content digest `215de331d122466707ec98fb6ef1558c104f54c100bb599fab7b0196d4e71709`） | `marqdo.yaml` + `marqdo.lock` |
| CI shell 镜像 | `git.cflmy.cn/cflmy/marqdo-ci-shell:3.0.0-rc.5@sha256:8184439a201da451271f37596f4e38afeab16e044d7591853779887ef5ec28c1`（内含 rc.5 CLI） | 生态统一镜像 |

## 2. 包/依赖机制探针

| 探针 | 命令（等效） | 结果 |
|---|---|---|
| 显式 Package path 依赖 + front matter `@alias` 导入 | 临时消费者工程 `dependencies.ai.path`，`marqdo lock` 后 `call` | PASS |
| 传递 git 依赖锁定与解析 | 本包 `dependencies.http.git + rev`；消费者 `marqdo lock` 克隆固定提交 | PASS；lock v4 记录 url/rev/content_digest |
| `std:data/json`、`std:text/utf8`、`std:format` 导入 | 单元模块 `check`/`call` | PASS |
| 真实 CLI `call` 返回 Observation 终态值 | `marqdo call ... --output json` | PASS（`run.completed` / `run.failed`） |

## 3. 传输与权限探针（CLI 通用资源能力）

| 探针 | 结果 | 证据摘要 |
|---|---|---|
| `resource.open("tcp","127.0.0.1:<port>",["read","write"])` + `resource.write/read/close` 回环 | PASS | 本地 fixture 返回 HTTP 200，正文 `{"echo":"你好",...}` 完整回读 |
| `--allow-net` 精确 host 授权；未授权时 fail-closed | PASS | 未授权调用为宿主拒绝，fixture 请求计数 0 |
| `resource.open("tls","llm.cflmy.cn:443",...)`：DNS + rustls + 平台根证书 | PASS | 返回真实 401 JSON（TencentEdgeOne），状态行/头/体解析成功 |
| `resource.read` 阻塞读的宿主超时 | PASS（语义确认） | 读取使用 5 s 宿主 socket 超时；超时为权威 `RuntimeError`，库不假装捕获 |
| `resource.request("env.get",[name])` + `--allow-env` 读取凭证 | PASS | 配置环境变量授权后可读取；缺授权为宿主拒绝 |
| 同一程序内多次模型请求（默认 64 MiB 内存预算） | **FAIL（上游缺口 AI-U2：[marqdo-ext-http#13](https://github.com/cflmy/marqdo-ext/issues)）** | 第 8 次 8 MiB 字节编码时 `resource.exhausted`：`committing 8388608 bytes would reach 67174400 of 67108864` |

## 4. 运行期文档读取探针（缺口 AI-U1：[marqdo-cli#24](https://github.com/cflmy/marqdo-cli/issues)）

| 探针 | 结果 |
|---|---|
| `document.outline()` / 已加载章节读取候选 API | **FAIL**：`symbol.unknown: unknown function or plugin export document.outline` |
| `ref("#anchor")` 能力边界 | `spec/references.md`：只返回 `Formula | Code | FunctionRef`，不返回章节正文 |
| 外部路径 `check --emit analysis.json` | PASS（外部工具可用）：Analysis revision 3 包含 modules[].source、units[].span，可支持外部切片；**不能**替代程序内自主读取 |

结论：自主锚点选择闭环（AI-03 / C01–C03 / I08）阻塞，必须由 CLI 提供通用目录/章节读取能力；本包不以预读全文或私有 Markdown 解析规避。

## 5. HTTP 组件字节编码探针（缺口 AI-U2：[marqdo-ext-http#13](https://github.com/cflmy/marqdo-ext/issues)）

`marqdo-ext-http@8651d58` 的 `文本字节` 每次调用固定 `memory.new(128, 128)`（8 MiB，run 内不回收），`构建请求字节` 每个头名/值各一次。实测一个含 Host/Authorization/Content-Type/Content-Length/Connection 的请求在默认预算下即接近 64 MiB 上限；两次请求稳定失败。影响：同一程序内多步真实推理不可行。本包规避方式：显式精确页数编码请求体、单请求路径、响应/输出上限 16 KiB。该缺陷必须有真实探针作为 AI-U2 工单证据。

## 6. 通用 JSON 数据探针（缺口 AI-U2b：[marqdo-std-data#13](https://github.com/cflmy/marqdo-std/issues)）

| 输入 | `std:data/json` 实际行为 |
|---|---|
| `{"a":1,"a":2}` | `{ok:true}`, 值 `{a:2}`——重复键静默 last-wins，无拒绝 |
| `1e400` | `{ok:true}`, Float Infinity——非有限值被接受 |
| `123456789012345678901234567890` | `{ok:true}`, 任意精度 Int（本包在模型边界按安全整数拒绝） |

本包以 `lib/json.mq.md` 的有界词法预检（重复键、深度 16）与值域检查兜底；待 `marqdo-std-data` 提供严格模式后一次性替换。

## 7. 复现命令（不含凭证）

```sh
# 静态检查与独立验收（rc.6 本地 / rc.5 CI 镜像等价）
MARQDO_BIN=/opt/marqdo/marqdo-3.0.0-rc.6-x86_64-unknown-linux-gnu/marqdo \
MARQDO_STDLIB_DIR=/opt/marqdo/marqdo-3.0.0-rc.6-x86_64-unknown-linux-gnu/stdlib \
python3 scripts/run_cases.py

# 真实模型 smoke（凭证仅经环境变量注入，不打印）
MARQDO_AI_CREDENTIAL_ENV=<name> \
MARQDO_AI_MODEL_ENDPOINT=llm.cflmy.cn:443 \
MARQDO_AI_MODEL=deepseek-flash \
sh scripts/real_model_smoke.sh
```

## 8. 结论

- 可独立构建/安装/执行的显式 Package 路径 **PASS**。
- 单次真实模型请求（TLS + 环境变量凭证）**PASS**（见 acceptance 证据）。
- 运行期自主文档读取 **FAIL**（AI-U1）；多请求真实闭环 **FAIL**（AI-U2）；严格 JSON 重复键 **FAIL**（AI-U2b）。
- 真实模型 smoke 在 CI 默认无凭证，故 CI 中为 `UNVERIFIED`；本地维护者配置下已验证，见 `2026-11-29-acceptance.md`。
