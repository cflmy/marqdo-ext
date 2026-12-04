# ext-ai：HTTP 合并提交重 pin、真实模型验收与 Bundle 0.3.0 切换评估

Date: 2026-11-30. Issues: `marqdo-ext-ai#3`/`#4`；
上游：`marqdo-std-data#13`（已关闭）、`marqdo-ext-http#13`。
Root main: `51c335e5ceeeac0f5299168551e2567785e842fc`（官方 Bundle 0.3.0）。

## 1. 本轮落地

- `marqdo.yaml`/`marqdo.lock`：HTTP 依赖从修复候选 `d0d6541` 重 pin 到
  **合并提交 `8fe0bee24c92a5a71747b67fa4f9265993c110b7`**（PR #14）。
- 真实模型 smoke 在 CLI 3.0.0-rc.6（合并提交 `8ad2f2c` 构建）+ 官方
  Bundle 0.3.0 + 合并 HTTP 上执行：**首次尝试 PASS**
  （reported_model=deepseek-flash、finish=stop、本地标签校验通过；
  报告 `docs/evidence/real-model-2026-11-30-bundle03/real-model-smoke.json`）。
- 本地 fixture 测试：使用 Bundle 0.2.0（模拟当前 CI 镜像）与 0.3.0 均
  `39 cases passed`。

## 2. Bundle 0.3.0 严格入口切换（已评估，未合并）

- 本地已实现并验证切换：删除本地词法/结构扫描（~450 行），改调用
  `json.严格解析`；39 cases + 真实 smoke 通过。
- **未合并原因**：组件独立 CI 镜像 `marqdo-ci-shell:3.0.0-rc.5` 仍携带
  Bundle 0.2.0；该镜像没有 `json.严格解析`，合并后组件 CI 会按设计
  fail-closed。按“每个 active 仓库独立 CI 必须真实通过、禁止用本地验证替代
  平台 CI”的规则，切换保留为独立后续 PR，待官方 Bundle/CI 镜像发布后提交。
- 当前树继续保留临时词法预检，只用于重复键/非有限值防护，不扩展新的文档/语法
  能力；严格 JSON 的唯一语义来源已确定为数据组件。

## 3. 边界与未验证

- AI-U1（CLI #24 运行期文稿目录/章节读取）仍未实现，C01/C03/I08 继续 BLOCKED；
  不以预写全文规避。
- 真实 loopback 多请求领域验收由 ext-http#3 跟踪；结构化输出/工具调用数据的
  真实模型验收未声明支持。
- AI-U3 瞬时 TLS 读失败仍保留历史记录；本次 PASS 不用于宣称稳定 CI 门禁。
- 未创建 release/tag；CI 镜像刷新与父级晋升由各自工单跟踪。
