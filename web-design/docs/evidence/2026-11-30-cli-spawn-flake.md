# CLI spawn transient failure flake（WEB-01 测试稳定性）

Date: 2026-11-30. Branch: `codex/fix-cli-spawn-retry`.
Baseline: main `b64bdc2`（revert protected publish workflow）。

## 现象

`tests/design_contract.rs::detects_a_changed_source_digest_during_one_load` 在两次
真实运行中出现瞬时失败：

- 本地根 `scripts/integration.sh` 第 1 次运行：`web.engine.cli_missing`
  （同一候选第 2 次 PASS）。
- 平台根 PR #339 `candidate` 阶段曾失败（重跑 #340 success；日志不可得）。
- 组件测试单独运行 24/24 PASS，失败不可稳定复现。

## 诊断

`src/analysis.rs` 把 `Command::new(cli).output()` 的**任何 spawn 失败**都映射为
`web.engine.cli_missing`。测试使用真实 CLI（环境变量 `MARQDO_BIN`），在 CI/并发
主机资源紧张时，`fork/exec` 可能返回瞬时 `EAGAIN`/`EINTR`（Rust 映射为
`WouldBlock`/`Interrupted`），与“CLI 不存在”不可区分，造成假失败。

## 修复

`run_check` 对 spawn 的瞬时错误做**有界重试**（最多 5 次、25–125ms 退避），只对
`WouldBlock`/`Interrupted`/`EAGAIN(11)`/`EINTR(4)` 重试；其他错误、重试耗尽仍返回
原错误与真实 OS 信息（诊断消息保留）。不改变 Analysis 校验、路径或测试语义。

```text
$ MARQDO_BIN=<candidate> cargo test --locked
test result: ok. 24 passed; 0 failed

$ cargo fmt --all -- --check / cargo clippy --all-targets --locked -- -D warnings
PASS
```

## 边界 / 未验证

- 未稳定复现根因；以有界重试消除“资源瞬时不足”误报，不掩盖真实 CLI 缺失
  （非瞬时错误仍立即失败）。
- 平台 CI 结果以 PR 为准；若再次出现 `web.engine.cli_missing`，诊断消息包含
  CLI 路径与实际 OS 错误，可继续定位。
- 未创建 release/tag。
