# 候选镜像平台 lane（AI-U1/I08）

Date: 2026-12-01. Branch: `codex/platform-candidate-lane`.
默认 CI：`.woodpecker/ci.yml`（rc.6 发布镜像，不含 `document.*`/Bundle 0.3.0）。
本文件与 `.woodpecker/candidate.yml` 描述 **manual-only 候选 lane**。

## 候选输入

- CLI：`marqdo-cli` 合并提交 `afea4f947473ae4cd5688e53a6545cce7f327b2f`
  （含 `document.outline`/`document.read`；本地 release 构建，`--version` 3.0.0-rc.6）。
- Bundle：官方根候选 Bundle **0.3.0**，tree
  `sha256:4e47b0ff4b1e17d252cc74f20837014298fed4831050d65ca0c69f9cbdac55e9`
  （含 `json.严格解析`，由根 `scripts/build-stdlib.py` 从 paired root commit
  `ad88b1e9` 生产）。
- 镜像：基于已发布 `marqdo-ci-shell:3.0.0-rc.6` 追加候选 CLI/Bundle，
  tag `marqdo-ci-shell:3.0.0-rc.6-candidate.afea4f9.b0.3.0`
  digest `sha256:48b9a38f51b158e1546538aaf2e25a8cbf092ba75c4852daf9f716ca79e81dc6`
  （工作流按 digest 固定）。

## Lane 内容

```sh
sh scripts/ci.sh test                    # 默认 39 cases
sh scripts/candidate_document_cycle.sh   # AI-U1/I08 case（outline→read→classify→计算→解释）
```

## 平台结果

- 合并 PR #10 后，在 `main`（merge commit `215aaf9304f450bee853023f5d5daf61af99e82a`）
  以 `event=manual` 触发 Woodpecker pipeline **#22**：
  - workflow `candidate`（候选镜像）**success**：默认 39 cases + `document_cycle`；
  - workflow `ci`（rc.6 默认镜像）**success**：默认 39 cases 不受影响。
- 该结果与本地候选 lane 一致，说明 `document.*`/Bundle 0.3.0 候选输入在平台
  CI 上可运行；仍不是产品发布验证。

## 边界

- 该镜像是 **候选 CI 基础设施**，不是产品发布；未创建 tag/Release。
- 默认 `ci.yml` 不依赖本镜像；候选 lane 仅 manual 触发，避免让默认门禁依赖未发布制品。
- 严格 JSON 切换（删除词法兜底）仍要求默认镜像/发布包含 Bundle 0.3.0，未在本 lane
  冒充默认 CI 已验证。
