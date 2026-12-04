# ext-ai AI-U1 候选闭环 — 运行期文稿读取

Date: 2026-11-30. Issue: `marqdo-ext-ai#2`（AI-U1 / C01–C03 / I08）；
上游 `marqdo-cli#24` 已合并为
`afea4f947473ae4cd5688e53a6545cce7f327b2f`。

## 1. 候选闭环

新增候选 lane（不进入默认 CI，因为组件默认镜像仍发布不含 `document.*` 的 CLI）：

- `tests/integration/document_cycle.mq.md`：程序先 `document.outline()` 取得
  当前模块 Unit/Anchor 目录，再 `document.read(module, "规则")` 精确读取知识
  章节，然后用读取到的原文构造 `ai.classify` 的上下文，最后返回
  module/unit、读取长度与模型判断。
- `tests/cases-candidate/document_cycle.json`：确定性 fixture 模型
  （`valid_yes` → `{"label":"是"}`），断言请求数/model/非流式、读取 unit 身份与
  返回值。
- `scripts/candidate_document_cycle.sh`：显式要求提供 CLI candidate 与 Bundle；
  通过 `MARQDO_AI_CASES_DIR` 选择候选 cases。默认 `scripts/ci.sh` 不变。
- `scripts/fixture_server.py` 增加 `valid_yes` 场景；`run_cases.py` 支持
  `MARQDO_AI_CASES_DIR`。

## 2. 验证（真实 CLI，Linux x86_64 / glibc 2.43）

输入：CLI candidate `afea4f9`（document.*）、Bundle `marqdo-stdlib 0.3.0`
（tree `sha256:4e47b0ff…`）、HTTP 依赖已 pin 合并提交 `8fe0bee`。

```text
$ MARQDO_BIN=<cli afea4f9> MARQDO_STDLIB_DIR=<0.3.0> \
  MARQDO_AI_CASES_DIR=tests/cases-candidate python3 scripts/run_cases.py
PASS document_cycle
1 cases passed (marqdo 3.0.0-rc.6)

$ MARQDO_BIN=<cli afea4f9> MARQDO_STDLIB_DIR=<0.3.0> sh scripts/ci.sh test
39 cases passed (marqdo 3.0.0-rc.6)
```

`document_cycle` 断言 unit id
`root:ai-acceptance-consumer@0.0.0::tests/integration/document_cycle.mq.md#规则库/规则`，
证明读取与 Analysis 同一 module/unit 身份；读取文本作为模型上下文，判断结果
`{"label":"是"}` 经本地契约校验。

## 3. 状态与边界

- C01/C03：候选 PASS（依赖 CLI `afea4f9`）；默认 CI 镜像仍无 `document.*`，
  因此不作为默认套件。
- I08：PARTIAL（选择→读取→判断→结构化结果已闭环；计算/解释与真实模型部分另见
  I02/AI-U3）。
- AI-U2（HTTP 字节预算）已解除；AI-U2b（严格 JSON）在 Bundle 0.3.0 已可用但
  切换待正式镜像（见 STATUS）。
- 未改 CLI/其它组件；未新增跨仓依赖；未创建 release/tag。

## 4. I08 计算/解释补充（2026-11-30，同一候选 lane）

在同一候选用例上补齐「计算 → 解释」：

- 读取的规则原文作为上下文发送给模型；请求体断言包含 `只回答`，
  证明上下文来自 `document.read` 的精确读取，而不是预写文本。
- 对读取原文做确定性计算：统计字符「是」出现次数（`text.codepoints` 循环，
  不调用新的 Host/内置）；
- 解释串由「命中次数 + fixture 模型标签」组成，返回
  `[..., 命中, 解释]`；`document_cycle` case 断言
  `命中=1`、`解释="规则节选中「是」出现1次，模型判断为是"`。

```text
$ MARQDO_AI_CASES_DIR=tests/cases-candidate python3 scripts/run_cases.py
PASS document_cycle —— 1 cases passed
$ sh scripts/ci.sh test
39 cases passed (marqdo 3.0.0-rc.6)
```

I08 候选路径现覆盖：选择锚点 → 精确读取 → 模型判断 → 确定性计算 → 解释；
真实模型（非 fixture）路径与实时稳定性仍按 AI-U3 记录，不冒充。
