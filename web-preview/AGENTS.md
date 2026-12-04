# AGENTS.md：marqdo-web-preview 维护指引

<!-- marqdo:repo-conventions v1 -->

生态级仓库开发规范：https://github.com/cflmy/marqdo/blob/main/docs/REPOSITORY-CONVENTIONS.md


本文件约束在本仓库工作的维护者与 AI Coding Agent。仓库状态为 `planned`：只有文档，
没有实现源码、`Cargo.toml`/`Cargo.lock`、`tool.json` 实体、CI 入口或发布制品，也没有
接入 `marqdo-ext-web` 的 gitlink。

## 开工前必须确认

1. 读 [README.md](README.md) 的状态与边界、[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)
   的激活门禁、[docs/SECURITY.md](docs/SECURITY.md) 的安全合同。
2. 唯一 Web 作者合同是
   [marqdo-ext-web 的 docs/WEB-DESIGN.md](https://github.com/cflmy/marqdo-ext/blob/main/domains/web/docs/WEB-DESIGN.md)；
   唯一设计解释实现是 [marqdo-web-design](https://github.com/cflmy/marqdo-ext/tree/main/web-design)。
   本仓库不维护第二份作者面规范。
3. 判断任务是否属于本仓库：本仓库负责 Tool 宿主、安全渲染、离线导出与分发；设计解释、
   Markdown 解析、链接绑定、Handoff 内容属于 Design；作者面语义与领域组合属于 Ext-Web。

## 责任边界

| 在本仓库做 | 不在本仓库做 |
| --- | --- |
| 三条 `web` 子命令、退出码、stderr 诊断/stdout 摘要 | 新增公共命令、JSON 命令协议、`web serve`/`deploy`/`agent`/`generate-react` |
| 从 Design 模型投影静态 HTML、固定主题与 CSS、固定场景 JS | 解释 `组件`/`场景`/`交互` 表格，或复制 CLI parser / Markdown 解析器 |
| 递归 Grid、390px 重排、键盘/焦点、实例隔离与重置 | 任务/页面/业务专用 renderer 分支，业务状态与真实后端 |
| 离线制品、raster 资产校验、CSP、staging 原子发布 | 启动服务、联网、真实表单提交、执行文档或 `@exec` |
| `tool.json` + 二进制 bundle 与现行 `marqdo tool` 协议 | 伪造 `entry`、版本号、CI 徽章、PASS、gitlink 或生产实现 |
| 真实 `file://` 浏览器、XSS、冷安装、确定性证据 | 把 mock、DOM snapshot 或字符串检查当浏览器/安全验收 |

## 硬性禁止

- 不复制 Design 解释逻辑、Markdown/语言解析器或 CLI 私有 crate；不通过 `../design`
  路径依赖或搜索父目录定位依赖。
- 不新增 CLI 核心语法、Web 专属关键字或第二套表头方言；作者面变更只在 Ext-Web 走 ADR。
- 不引入 HTML 注入默认通道、`eval`/`Function`/`innerHTML`/`srcdoc`/`on*`、任意脚本资源或
  外部网络请求。
- 不在本仓库实现生产业务、真实登录/支付/数据库/网络，也不生成或修改生产前端源码。
- 不修改其他仓库（Design/Ext-Web/根）的源码；跨仓改动必须在各自责任仓库提交。
- 不提交构建产物、`target/`、`dist/`、浏览器 artifacts、凭证或本地绝对路径。
- 不推送、不创建远端、不改根仓库 gitlink；集成晋升由领域与根维护者执行。

## 变更与晋升流程

1. 在**本仓库**建工单：按 Web 领域规范 §12.2 记录责任组件、类型、影响消费者、候选
   SHA、CLI/Design 制品 SHA-256 与平台、最小 fixture/命令/实际结果、预期结果与合同链接、
   修复范围与验收。
2. 计划阶段（当前）只允许改文档，且必须保持“计划 vs 现行”“已验证 vs UNVERIFIED”的区分。
3. 激活门禁全部满足后才允许加入实现文件：Design 候选 API 与真实 CLI 夹具可用、`tool.json`
   与 `scripts/ci.sh`/`scripts/package-tool.sh` 实际存在且真实通过、冷安装与安全负例有绑定
   候选的证据、README/AGENTS 与实现一致。激活顺序与本文件门禁见 DEVELOPMENT。
4. 功能提交（C2）先通过组件 CI；领域 PR 更新 `marqdo-ext-web` 子 gitlink 至 C2 并通过领域
   CI（B2）；根 PR 再更新领域 gitlink（A2）。先推送子仓库提交，再更新 gitlink。
5. 合同语义变更：先在 Ext-Web 提 ADR/Issue 明确语义，再由 Design 与 Preview 配对候选
   同候选验证；旧作者面不保留兼容探测。CLI 公共协议缺陷向 CLI 提 issue，不在本地兜底。

## 测试与证据纪律

- 只用真实输入：固定 `MARQDO_BIN`（候选锁定制品）、真实 Design 发布/锁定制品、真实
  Chromium 打开实际 `file://` 制品；mock CLI 不能作为正例证据。
- 安全负例必须是真实浏览器执行验证（W21–W25），不能只断言字符串不在 HTML 中。
- 冷安装验证：空 HOME、无 checkout、禁网，执行 `tool install`、实际 `web` 分发与
  `tool remove`，并核对 CLI 二进制 SHA-256 前后一致；篡改 bundle 必须被拒绝。
- 证据 manifest 至少含：根/领域/组件 SHA、Design 依赖版本与摘要、CLI 版本与摘要、平台与
  工具链、真实命令与退出码、fixture 摘要、制品摘要、浏览器版本、日志位置、测试范围、
  未验证项。FAIL/UNVERIFIED 不得写成 PASS；测试不存在不等于通过。

## 文档纪律

- 中文、结论式、表格优先；区分现行合同、计划实现、已验证、UNVERIFIED、责任仓库。
- 不复制规范整段正文；用章节号与链接引用。文件链接格式统一为
  `https://github.com/cflmy/<repo>/src/branch/main/<path>`。
- 现状来源唯一：状态以 README 与本仓库文档为准，不新增第二份“当前状态”文件。

## 常见错误路由

| 现象 | 责任仓库 |
| --- | --- |
| 手机布局溢出、场景实例串扰、键盘/焦点 | 本仓库（marqdo-web-preview） |
| XSS、CSP、raster 资产校验、路径逃逸、制品泄漏 | 本仓库（marqdo-web-preview） |
| 组件表头未识别、Link 精确绑定、`not_loaded`、anchor 定位（Analysis 正确时） | marqdo-web-design |
| Analysis 字段缺失、resolver 公共合同、Tool 安装协议 | marqdo-cli |
| 作者面语义冲突、新表格/新通用能力 | marqdo-ext-web（ADR） |
| 真实生产应用渲染/状态错误 | 目标应用仓库，不归 Web 原型 |
| gitlink/领域组合装配失败 | marqdo-ext-web / 根，按第一个违反合同者判断 |
