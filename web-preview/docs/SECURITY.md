# 安全边界执行合同：marqdo-web-preview

本文件是 `marqdo-web-preview` 的安全执行合同，细化 Web 领域规范 §10.2/§10.3 与验收
W21–W25。仓库当前 `planned`，本文是接入后必须实现并**用真实浏览器验证**的目标合同，
不是已实现或已验收事实。

范围：Preview 对设计模型的安全投影、离线制品导出、本地资产复制、CSP、staging 发布与证据
输出。不属于范围：Design 的设计解释安全（归 `marqdo-web-design`）、CLI 的 Analysis/resolver
公共合同（归 `marqdo-cli`）、生产应用的安全（归目标应用仓库）。

## 1. 信任模型与责任

- **所有输入均为不可信**：`.mq.md` 源文本、Design 模型中的文本/链接/场景/来源说明、本地
  资产候选文件、CLI 输出的 Analysis 数据，都按敌意输入处理。
- **Tool 不是安全沙箱**：`web` 以当前 OS 用户权限运行；安全性来自不执行文档、不联网、
  受限路径与有界输出，而不是进程隔离。不得宣称 Preview 提供 CLI 级别的隔离或权限模型。
- **允许的副作用**只有：一次受控静态 `check --emit`（经 Design）、读取 `--root` 内允许的
  输入与 raster 资产、在 staging/输出目录写制品。不执行文档、`@exec`、脚本、插件、Worker、
  Foreign；不联网；不 `lock`/`install`；不启动服务或监听端口。
- **失败即失败**：任何校验不通过、超限、来源可疑或环境异常必须非零退出；不产生新的“成功
  制品”，不部分渲染为成功，不静默跳过组件或资产。

## 2. 强制控制总表（规范 §10.3）

| 风险 | 强制控制 | 验收 |
| --- | --- | --- |
| 原文 HTML/JS 注入 | 原文 HTML 只作文本或明确占位；无 `eval`/`Function`/`innerHTML`/`outerHTML`/`insertAdjacentHTML`/`srcdoc`/`on*` 属性/`javascript:` 属性值/任意脚本资源 | W21 |
| 恶意 Markdown 链接 | 协议 allowlist（制品内锚点或显式 `http`/`https`）；拒绝 `javascript:`/`data:`/`file:`/`vbscript:`/`blob:` 等；绝不自动网络请求 | W21/W22 |
| 图片/资源泄漏 | 只复制明确展示的项目内普通 raster（PNG/JPEG/WebP/GIF），路径/大小/魔数校验；远端图片文本占位；SVG/HTML 作为代码或参考，不内联执行 | W22/W23 |
| 任意 CSS | 只使用内置固定 CSS；作者 CSS 围栏与 CSS 资源仅作为设计交付显示，不自动应用 | W22 |
| 资产/源码越界 | 固定 `--root`、一次解码、canonical 检查、拒绝 symlink/路径逃逸/特殊文件；不复制完整 Analysis、环境或 server 源 | W23/W24 |
| 内容与 script 数据混合 | 上下文相关转义；`</script>`、`<img onerror>`、Unicode、双引号等恶意 fixture 在真实浏览器中不执行 | W21 |
| 权限误解 | 明确 Tool 以 OS 用户权限运行；不执行文档/插件/进程业务；仅受控静态 `check` | W25 |
| 离线制品外联 | CSP `default-src 'none'`、`connect-src 'none'`、hash 化固定脚本/样式、受限本地图片；禁止表单提交与嵌入 | W22 |
| 资源耗尽 | 解析、图遍历、资产、输出文件/HTML 大小与静态进程均受限；超限确定失败并报来源 | W13/W23/W26 |

## 3. HTML/文本转义与脚本上下文注入

### 3.1 投影规则

- 设计内容只能进入固定模板的**文本位置**或经过白名单属性；标记由 Preview 构造
  （静态标记或 `createElement`/`textContent`），不使用字符串拼接 HTML。
- 源文档中的 raw HTML 节点显示为文本或明确占位（例如“原始 HTML 不渲染”），不解释为活动
  HTML。
- 链接 `href` 只接受 allowlist 后的值（见 §4）；`title`/`alt`/`aria-*` 等属性值按属性上下文
  转义，禁止出现未转引号、换行注入或事件属性。
- 场景按钮标签、状态名、组件职责、验收文本、诊断说明等字段一律按文本处理。
- CSS 只来自固定资产；主题参数只接受枚举 `light|dark`，不把作者文本拼入样式。
- 不生成 `<form>`、`<iframe>`、`<object>`、`<embed>`、`<portal>`、`srcdoc`、`<base>` 指向
  外部，也不生成提交按钮的真实提交行为。模拟按钮是普通 `button` + 固定 JS 状态转换。

### 3.2 数据序列化与 CSP hash

- 优先不内嵌动态数据：把渲染所需结构在生成阶段写成静态标记/白名单 `data-*`，由固定 JS
  读取 `textContent`/`dataset`，避免“内容与 script 数据混合”。
- 若必须内嵌数据，安全序列化至少转义 `<`、`>`、`&`、`"`、`'` 及 U+2028/U+2029，防止
  `</script>` 与 HTML 特殊字符打断容器；禁止把源文本当 JavaScript 代码片段插入。
- 内嵌固定脚本/样式由制品生成阶段计算 CSP hash；通用 `preview.js`/`preview.css` 的 hash 在
  所有示例内容不同时保持相同（只随发布版本变化），不允许按业务内容改写脚本。
- 不从 `file://` fetch 外部 JSON，不引入 CORS 转接器或开发服务器。

### 3.3 注入负例 fixture（真实浏览器必须不执行）

| 载荷位置 | 载荷示例 | 预期 |
| --- | --- | --- |
| 内容文本 | `</script><script>alert(1)</script>`、`<!--`、`]]>` | 显示为文本；无脚本执行 |
| 内容/属性 | `<img src=x onerror=alert(1)>`、`"><svg onload=alert(1)>` | 不产生活动元素或事件 |
| 链接 | `javascript:alert(1)`、`data:text/html,<script>…`、`vbscript:`、`blob:`、`file:///etc/passwd` | 拒绝为可点击目标；只显示为来源提示 |
| 场景/状态/按钮标签 | 引号、换行、反引号、`${alert(1)}`、`__proto__` 键、Unicode 双向控制符 | 纯文本显示；状态转换只按合法状态 ID |
| 编码/Unicode | 双重百分号编码、`%2e%2e%2f`、NUL、非法 UTF-8、U+2028/U+2029 | 拒绝或安全显示；不逃逸路径或脚本上下文 |
| 代码围栏 | CSS/SVG/JS 围栏 | 只显示为代码，不自动应用/执行 |
| 诊断/摘要 | 含 HTML/引号/换行的项目相对路径或错误文本 | 文本转义，不注入 |

测试必须在真实 Chromium 中执行并记录错误/控制台/网络观察；只断言“字符串不在 HTML 中”
不构成通过（W21）。

## 4. Link allowlist 与导航

允许的链接目标只有两类：

1. 生成制品中实际存在的本页锚点（`#anchor`，且 anchor 由 Preview 生成并确认存在）。
2. 用户显式触发的 `http`/`https` 外部链接（文本展示 + `rel="noopener noreferrer"`，只在点击
   时导航）。

拒绝并只显示为文本/来源提示：`javascript:`、`data:`、`file:`、`vbscript:`、`blob:`、`about:`、
`sms:`、`tel:` 等其它协议；相对路径指向未打包本地文件时也只显示为来源提示，不从 `file://`
跳出原型范围。不自动加载远端内容、图片、字体或 iframe；外部跳转必须由用户明确触发。

## 5. 本地 raster 资产

只允许明确展示的项目内普通 raster：PNG、JPEG、WebP、GIF。

| 校验 | 要求 |
| --- | --- |
| 路径 | 相对 `--root` 的项目内路径；一次解码；canonical 后仍在 `--root` 内；拒绝绝对路径、`..` 逃逸、`file:` 与网络 URL |
| 文件类型 | 拒绝 symlink、特殊文件（FIFO/设备/socket）；只读普通文件 |
| 魔数 | 按文件内容校验签名（PNG `\x89PNG\r\n\x1a\n`、JPEG `\xff\xd8\xff`、GIF `GIF87a`/`GIF89a`、WebP `RIFF....WEBP`）；扩展名与内容不符拒绝 |
| 大小 | 单图片 ≤ 4 MiB、资产总量 ≤ 24 MiB（规范 §9.3 初始上限）；超限确定失败并报来源 |
| 命名 | 复制到 staging 时使用生成的安全名与相对映射；不保留作者任意路径/查询串 |
| 其它 | SVG/HTML 不内联执行；远端图片只文本占位；不解码图片像素内容，也不据此执行任何逻辑 |

UI 展示遵守：宽图允许组件内部滚动，390px 页面不得横向溢出；`alt` 文本按属性上下文转义。

## 6. CSP 与离线浏览器策略

目标基线（由制品生成阶段按实际资产计算，禁止使用 `*`、`http:`、`https:` 等宽来源）：

```text
default-src 'none';
script-src 'sha256-<preview.js hash>';
style-src 'sha256-<preview.css hash>';
img-src 'self';
font-src 'none';
media-src 'none';
connect-src 'none';
form-action 'none';
base-uri 'none';
frame-src 'none';
object-src 'none';
worker-src 'none';
```

约定：

- 通过 `<meta http-equiv="Content-Security-Policy">` 写入单页 `file://` 制品（`file://` 无法
  依赖响应头）；`meta` 无法表达 `frame-ancestors`/`sandbox`，因此对应防护由“不生成嵌入元素、
  不提供服务”保证，并在测试中验证。
- `img-src 'self'` 在 `file://` 下的实际匹配行为必须用真实 Chromium 验证；若不能稳定放行
  同目录 raster，改用显式受限本地来源或 `data:`（仅限经校验的小图），仍不得放开任意网络
  来源。该选择与实测结果必须记录在 evidence 中。
- 禁止生成表单提交、iframe/object/embed、外部字体/媒体、Worker、`<base>` 外部指向。
- 验证必须观察浏览器实际行为：真实网络请求应为零（W22），注入载荷不执行（W21），CSP 违规
  按预期发生并被记录，而不是只检查 `index.html` 字符串。

## 7. 路径逃逸、符号链接与大小限制

### 7.1 阅读边界

- 以显式 `--root` 为唯一项目范围；对每个来源路径做一次解码、固定根前缀拼接、canonical
  解析，确认结果仍在 `--root` 内。
- 拒绝：绝对路径、`..` 逃逸、盘符/UNC、`file:`、URL 编码/双重编码逃逸、NUL、symlink
  （含指向根内的 symlink 也按拒绝处理，除非实现明确证明安全并记录）、FIFO/设备/socket、
  非普通文件。
- 不从 `--root` 外搜索同名文件，不按文件名猜测目标；跨包设计引用按 Design 公开合同拒绝。
- 已知边界：本工具不是 OS sandbox，无法可靠识别同用户创建、路径合法但内容来自根外的硬链接；
  该限制必须在 evidence 中说明，不得宣称 inode 级隔离。

### 7.2 大小与时限上限（规范 §9.3 初始上限）

| 项 | 上限 |
| --- | --- |
| 独立设计文档 / 定义 / 实例 | 100 / 200 / 1000 |
| 递归深度 / 每行槽 / 每组件场景 / 每组件转移 | 12 / 12 / 32 / 128 |
| 单源文件 / 总输入 / 单 Analysis | 1 MiB / 16 MiB / 32 MiB |
| 单图片 / 资产总量 | 4 MiB / 24 MiB |
| 输出 HTML | 16 MiB |
| 静态调用 | 总 120 s，单次 20 s |

超限必须确定失败、报告来源并清理 staging；不提供“无限制模式”。上限若按实测调整，须有
证据并保持统一默认，不对单个示例放宽。

## 8. staging 原子发布与输出冲突

- `--out DIR`（preview）默认必须不存在；`--out FILE`（handoff）默认不得覆盖。覆盖需由
  显式选项开启时，仍不得写入源文件、项目锁/清单、符号链接目标。
- 发布流程：在输出目标**同父目录**创建私有 staging（`0700`，随机不可预测名）→ 生成完整
  制品 → 校验（路径、转义、CSP、资产、大小、隐私扫描、链接）→ 同文件系统原子 `rename`
  发布 → 失败清理 staging 且不留半成品。
- 不删除用户既有目录；不递归清空输出父目录；目标已存在时拒绝而不是合并覆盖。
- 写文件使用不跟随 symlink 的方式，拒绝目标为 symlink；避免 TOCTOU：先确认不存在，再在
  同目录写临时文件并原子改名，冲突时失败。
- 构建失败无新成功制品；之前成功的制品不被静默修改。

## 9. 隐私：绝对路径、凭证与完整 Analysis

制品、构建摘要、诊断与 evidence 均不得泄漏：

- 本地绝对路径（`/root`、`/home`、仓库 checkout 绝对位置、临时目录路径）、用户名/HOME；
- 环境变量值、令牌、私钥、cookie、代理配置、URL 中的凭证；
- 完整 Analysis 或未选择的私密模块/依赖源码；只列真正使用的设计输入与项目相对路径；
- 设计文档中未选择的内容、`@exec` 源码详情、生产 API key（即使出现在源文档也只按不可信
  文本处理，不复制到制品）。

实现要求：输出统一使用项目相对路径；构建摘要只含仓库相对身份、依赖版本/摘要、资产 hash、
模拟标识；诊断中的本地根路径做根相对化（无法相对化时明确提示而非输出绝对路径）；evidence
日志在入库前做凭证扫描与 HOME 路径剥离。W24 用真实制品扫描验证。

## 10. 零执行 sentinel（W25）

源文档中放置 sentinel 载荷（例如写文件、网络请求、启动插件/进程、调用 `@exec`、读取环境、
`lock`/`install`）。执行 `check`/`preview`/`handoff` 后必须证明：

- sentinel 目标文件不存在/未变更；无新网络请求；无子进程/插件/Worker 启动；无凭证读取；
- stderr/stdout 与制品中不出现 sentinel 执行结果；
- 唯一允许的外部进程是经 Design 的受控静态 `check --emit`（记录命令、工作目录、超时与
  输出上限）。

## 11. 验收映射（W21–W25）

| ID | 本仓库真实测试与通过条件 | 当前状态 |
| --- | --- | --- |
| W21 | 恶意 HTML、`</script>`、`on*`、`javascript:` URL、恶意属性/内容在真实浏览器中均不执行；恶意 fixture 覆盖 §3.3 | UNVERIFIED |
| W22 | 远程图片/危险 SVG/HTML/CSS/代码块不自动执行；真实网络观察为零外部请求；CSP 违规符合预期 | UNVERIFIED |
| W23 | 安全本地 raster 可用；路径逃逸、符号链接、伪装文件、超大小全部拒绝并报来源 | UNVERIFIED |
| W24 | 制品不含未选择私密模块、完整 Analysis、绝对路径、环境值或凭证；隐私扫描通过 | UNVERIFIED |
| W25 | 静态 check/preview/handoff 零执行 sentinel；文件/网络/插件调用不发生且证据绑定候选 | UNVERIFIED |

W13（预算）、W26（失败无伪制品）、W27（Tool 篡改/冷安装）与本文件 §7.2、§8 和
[DEVELOPMENT](DEVELOPMENT.md) §7.3 共同验收。在绑定候选 SHA 与制品摘要的真实证据产生前，
一律记 `UNVERIFIED`；测试不存在不等于通过，mock 或字符串检查不能替代真实浏览器。

## 12. 已知边界与不声称的能力

- 不声称 OS 级隔离、权限降级、审计日志或恶意本地同用户攻击防护；这些属于 CLI/平台安全。
- 不声称能证明自然语言验收条件；原型测试 PASS 不能当生产测试 PASS（W34）。
- 不声称对所有浏览器/平台成立；基线平台与浏览器版本在 evidence 中固定，其他平台
  `UNVERIFIED`。
- 不提供作者任意 CSS/HTML/SVG 执行通道；确有高级表达需求时先在 `marqdo-ext-web` 提领域
  工单评估通用机制，不通过放宽本文件的注入限制解决。

## 13. 安全缺陷路由与报告

| 现象 | 责任仓库 |
| --- | --- |
| 转义/注入、CSP、链接 allowlist、资产校验、路径/符号链接、staging、制品泄漏 | marqdo-web-preview（本仓库） |
| 设计来源绑定错误、`not_loaded` 处理、anchor 精确定位（Analysis 正确时） | marqdo-web-design |
| Analysis 字段/路径事实、resolver 或 Tool 安装协议缺陷 | marqdo-cli |
| 作者面允许了不安全表达（需要语义变更） | marqdo-ext-web（ADR，配对 Design/Preview 候选） |
| 生产应用自身 XSS/认证/网络缺陷 | 目标应用仓库 |

缺陷报告必须附：绑定 SHA 与制品摘要、最小恶意 fixture、真实浏览器/命令、实际与预期、
影响范围；不得在公开 issue、日志或 evidence 中粘贴凭证、私钥、生产 token 或完整私密源。
修复先在责任仓库通过组件 CI，再按领域/根逐层晋升；安全修复不保留旧不安全兼容路径。
