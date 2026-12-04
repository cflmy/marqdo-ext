# 验收测试

- `unit/internal.mq.md`：白盒回归，直接导入本包 `lib/` 模块；返回失败名称列表，空列表表示通过。离线，不联网、不写文件。
- `integration/*.mq.md`：消费者侧入口（`import: ai: "@ai"`），由 `scripts/run_cases.py` 复制进临时消费者工程后执行。
- `cases/*.json`：候选 case 清单（`marqdo.ai-test-case` v1）：fixture 场景、真实 CLI 参数/授权、期望 Observation 值、请求计数与请求体断言。

运行方式见仓库根 README 的「独立验收」；必须显式提供 `MARQDO_BIN` 与 `MARQDO_STDLIB_DIR`，不得读取父仓或兄弟仓。修改期望值等于声明公开行为变化，需同时更新 `docs/STATUS.md` 与证据。
