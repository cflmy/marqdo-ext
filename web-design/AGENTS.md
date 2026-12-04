# marqdo-web-design 维护指引

<!-- marqdo:repo-conventions v1 -->

生态级仓库开发规范：https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md


1. 只以 `marqdo-ext-web` 的 [WEB-DESIGN](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/WEB-DESIGN.md) 为现行作者合同；本仓库是实现者，不是合同所有者。合同语义冲突先在领域仓库开 ADR 工单，不同时维护两套解释。
2. 只消费 CLI 公开接口（`check --emit` 的 Analysis 3 与文档化的 CLI/Tool 合同）。禁止复制 parser、读取 CLI 私有结构或以 `inspect` 等私有输出替代 Analysis；边界不够用时先取证再向 CLI 开通用工单。
3. 不启动服务、不渲染 DOM、不写 HTML、不读密钥、不调用模型、不执行文档、不修改源文件。库失败必须返回带稳定错误码与来源 span 的 `Diagnostics`，禁止静默跳过子组件。
4. 公共 API 变更与 Preview 配对：先在该领域内确认候选 API，再让 Preview 以同候选或新发布 crate 迁移；破坏性替换一次完成，不保留旧 API fallback。最终发布用 `Cargo.lock` 固定身份，不用浮动 branch。
5. 测试使用真实 CLI 制品与独立期望（正例 + 恶意/错误负例），不得把生产解释器当测试 oracle。证据记录 CLI SHA/制品摘要、平台、命令、退出码、日志范围；未运行即 `UNVERIFIED`，不得伪造 PASS。
6. 独立构建与测试；只有在真实入口、测试和领域 gitlink 就绪后才由领域仓库激活。不得创建占位实现、占位 CI 入口或假版本。
