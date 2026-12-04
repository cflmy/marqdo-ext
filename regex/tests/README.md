# 验收测试

`tests/*.mq.md` 是从迁移前 CLI 官方标准库自测迁入的真实测试源，导入已改为公开 Package 别名（`@alias`）；`tests/cases/*.json` 固定输入（stdin、CLI 参数、环境、依赖别名）与期望结果（observation 终值、stdout）。

运行入口是 `scripts/test.sh`，要求显式传入 `MARQDO_BIN` 与 `MARQDO_STDLIB_DIR`。运行器为每个 case 建立临时消费者工程（`dependencies.<alias>.path` 指向本仓 Package 副本），先 `marqdo lock` 再通过公开 `@alias` 导入执行，不读取兄弟仓路径或浮动分支。

期望值取自迁移前基线 Bundle 的真实执行结果；修改期望值等于声明公开行为变化，必须单独评审。
