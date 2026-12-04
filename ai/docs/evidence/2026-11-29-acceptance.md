# 验收证据（2026-11-29）

本文件记录 marqdo-ext-ai 首个可安装用例的实际执行证据。只有真实运行且匹配候选的结果写 PASS；未运行写 UNVERIFIED。

## 1. 候选与输入

| 项 | 值 |
|---|---|
| 本仓提交 | 见本文件所在提交（`git rev-parse HEAD`）；tag 未创建（由父仓流程决定） |
| CLI（本地验收） | `marqdo 3.0.0-rc.6`，source SHA `63776735e924ade279cdf59d5c733dc24bfdabbb` |
| CLI（CI 等价镜像） | `git.cflmy.cn/cflmy/marqdo-ci-shell:3.0.0-rc.5@sha256:8184439a201da451271f37596f4e38afeab16e044d7591853779887ef5ec28c1`，内含 `marqdo 3.0.0-rc.5` |
| HTTP 依赖 | `marqdo-ext-http@0.1.0` rev `8651d588b1b0d2af75363ac550f6fa0a141c4366`，content digest `215de331d122466707ec98fb6ef1558c104f54c100bb599fab7b0196d4e71709`（由 `marqdo lock` 生成并校验） |
| 平台 | Linux x86_64（glibc 2.39） |
| Bundle | 发行包自带默认 Bundle（18 文件），由 CLI 校验 digest |

## 2. 独立验收结果

命令（rc.6 本地）：

```sh
MARQDO_BIN=<rc.6>/marqdo \
MARQDO_STDLIB_DIR=<rc.6>/stdlib \
MARQDO_AI_TEST_TOKEN=<synthetic-token> \
python3 scripts/run_cases.py
```

结果：`39 cases passed (marqdo 3.0.0-rc.6)`，退出码 0。

命令（CI 等价，rc.5 镜像）：

```sh
docker run --rm -v <repo>:/w -w /w \
  git.cflmy.cn/cflmy/marqdo-ci-shell:3.0.0-rc.5@sha256:8184439a... \
  sh scripts/ci.sh
```

结果：全部 39 个 case PASS，退出码 0（含 `unit_internal` 白盒 60+ 断言）。

覆盖范围：

| 组 | 内容 |
|---|---|
| 单元 | 严格 JSON（重复键/深度/非有限/安全整数/预算）、契约校验、上下文形状、选项/配置/限制、标签、端点/路径/主机头、UTF-8、头名大小写无关、凭证缺失映射 |
| 协议正例 | 文本契约、有限选择、结构化判断、usage/meta、chunked 分帧（含多字节 UTF-8 边界切分）、示例选择闭环、采购闭环 |
| 协议负例 | 不支持 schema、额外字段、未知枚举、重复 JSON 键、尾随文本、非 JSON、非有限值、超安全整数、空 content、多 choice、缺 choices、tool_calls、finish=length/content_filter、400/401/429/500、malformed HTTP、超响应/超输出上限 |
| 安全 | 缺少网络/环境授权时请求计数 0 或 CLI fail-closed；pure 模式拒绝；恶意上下文 + 模型工具调用不改变执行；凭证不进入请求体/记录/日志 |
| 预算 | 单次 infer 请求计数恰为 1（无隐式重试/循环） |
| 示例 | 量子物理确定性（0.6/0.8 → 0.36/0.64；未归一化与不支持测量基拒绝）；采购 B01 语义（A 推荐、D/E 待核验、B/C 确定性排除、人工确认状态为程序结果为 true） |

## 3. 真实模型 smoke

维护者本地配置：`llm.cflmy.cn:443`、`deepseek-flash`、凭证经环境变量授权（值不落盘、不打印）。

```sh
MARQDO_AI_CREDENTIAL_ENV=<name> MARQDO_AI_MODEL_ENDPOINT=llm.cflmy.cn:443 \
MARQDO_AI_MODEL=deepseek-flash sh scripts/real_model_smoke.sh
```

结果：

```json
{"status": "PASS", "endpoint": "llm.cflmy.cn:443", "configured_model": "deepseek-flash",
 "reported_model": "deepseek-flash", "finish": "stop",
 "label_validated_local": true, "credential_recorded": false}
```

说明：该服务为 OpenAI-compatible 推理模型；响应含 `reasoning_content` 字段，本包只消费 `message.content`，并在本地按 enum 契约校验（模型返回 `{"label":"是"}`）。CI 无模型凭证，因此 CI 中该 smoke 为 `UNVERIFIED`，脚本以退出码 2 明确跳过。

## 4. 未验证 / 阻塞项

| 项 | 状态 | 原因 |
|---|---|---|
| 运行期自主文档目录/章节读取（C01–C03、I08 闭环） | BLOCKED | CLI 无通用公开能力（AI-U1：[marqdo-cli#24](https://github.com/cflmy/marqdo-cli/issues)）；见 `M0-baseline.md` §4 |
| 同一程序内多次真实模型请求 | BLOCKED | HTTP 组件固定 8 MiB 字节编码 + 字节列表成本（AI-U2：[marqdo-ext-http#13](https://github.com/cflmy/marqdo-ext/issues)）；见 `M0-baseline.md` §5 |
| `std:data/json` 严格模式（重复键拒绝） | BLOCKED（本包临时预检兜底） | AI-U2b：[marqdo-std-data#13](https://github.com/cflmy/marqdo-std/issues)；见 `M0-baseline.md` §6 |
| TLS 私有 CA / 自定义根证书的真实 TLS fixture | UNVERIFIED | CLI 无私有 CA 开关；离线 fixture 使用 127.0.0.1 明文 TCP，TLS 由真实模型 smoke 覆盖 |
| Woodpecker 同提交 pipeline | PASS | [pipeline #1](https://ci.cflmy.cn/repos/22/pipeline/1)，commit `b7ed1f6ec52f3ed334c39e245d01ad5df8d3ca28`，workflow `ci` 成功（clone + test）；仓库 repo id 22 |

## 5. 复现性说明

- 所有 fixture 数据为合成数据；`scripts/fixture_server.py` 记录每次请求（`Authorization` 记为 `<redacted>`），测试断言请求计数与请求体内容。
- 凭证只在 CLI 进程环境中存在；证据、日志与仓库均不含凭证。
- 修改 fixture 期望值等于声明公开行为变化；必须同时更新 case 与证据。
