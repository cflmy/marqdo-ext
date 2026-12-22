# 商品多规格语义可恢复性案例（product-variants）

本案例演示 [ADR-0001](../../docs/ADR-0001-semantic-recoverability.md) 中的核心语义损失场景：多规格商品价格与库存表、购买状态场景切换，以及诚实标注为 `unverifiable` 的 raw HTML 与代码围栏区域。

- 设计根：`extensions/domains/web/examples/product-variants/`
- 根设计单元：`index.mq.md#商品详情页`
- 子组件：
  - `components/variants.mq.md#规格价格卡`：包含 `规格 | 价格 | 库存` 三行表格（128GB ¥3999 缺货 / 256GB ¥4499 有货 / 512GB ¥5299 有货），以及 raw HTML 块与 JS 围栏（验证 `unverifiable_regions` 披露）。
  - `components/status.mq.md#购买状态栏`：包含 `in_stock` / `out_of_stock` 两状态有限场景与交互切换。

## 可复现命令

```sh
marqdo web check index.mq.md --unit 商品详情页 --root . --semantic-audit
marqdo web check index.mq.md --unit 商品详情页 --root . --semantic-audit --query "min:规格价格表:价格:where:库存=有货" --format json
marqdo web preview index.mq.md --unit 商品详情页 --root . --out ./preview-out --emit-semantic
marqdo web handoff index.mq.md --unit 商品详情页 --root . --out ./semantic.md --semantic-format markdown --query "min:规格价格表:价格:where:库存=有货"
```

注意：本案例仅用于机制正确性与契约验证，不代表真实外部网页的普遍分布（E0–E4 外部基准状态为 `UNVERIFIED`）。
