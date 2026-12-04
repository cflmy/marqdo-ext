# WEB-03 Handoff、组件/依赖图与单组件交付证据

日期：2026-11-27。责任仓：`marqdo-web-design`；工单：[marqdo-web-design#2](https://github.com/cflmy/marqdo-ext/issues)（WEB-03）；父工单：根 [marqdo#6](https://github.com/cflmy/marqdo/issues)。

## 输入身份

| 对象 | 身份 |
| --- | --- |
| CLI | 由根固定 `cli/deadf6e` 构建的 `marqdo 3.0.0-rc.4`，`sha256:6ede3b9e...` |
| Design | `marqdo-web-design@8cd72b87b6291ceae769de081debe1b5dc826010` |
| 平台 | Linux x86_64（本机验证） |

## 已验证（24/24 真实 CLI 契约测试）

- `handoff`/`handoff_relative_to`：确定性输出（同输入两次逐字节一致）；包含 design id、源摘要、递归组件树、视觉包含边、非视觉依赖边、每组件源链接/职责视觉说明/输入/事件/场景/交互/依赖/验收、明确“原型/模拟、真实功能由目标应用实现”边界；输出到其它目录时源链接相对输出目录重算。
- `graph()`：视觉包含边（含 slot）与非视觉依赖边分离；依赖循环组可报告（load 仍以 `web.dependency.cycle` 拒绝组合，要求协调）。
- `slice()`：单组件只包含其视觉子树定义/实例与实际使用源，未知组件报错。
- `drift()` + `design_id()`：源改动后受影响组件与源变化可定位，未变组件不误报；相同 design 的 id 稳定、改动后变化。
- 负例保持：错误输入拒绝、验收文本不被自动翻译成测试结论、交付只含模型派生内容不复制整仓源码。
- 非视觉依赖目标作为定义加载，使交付图显式；该路径成环报告依赖环错误。

## 未验证 / 后续

- WEB-04 的三领域组合案例与成熟框架生产交付试验未开始。
- WEB-05 根接入、web Tool 冷安装、领域激活未开始。
- 交付的“视觉说明/参考”目前来自 Design 安全内容投影；参考图/外部资源在 Preview/生产交付中的表达仍属 WEB-02/WEB-04 范围。
