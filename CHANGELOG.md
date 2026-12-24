# 更新日志

版本规则：`VERSION` 采用 `v主版本.次版本`（如 v1.0、v1.1），次版本逢 10 进 1（v1.9 之后为 v2.0），不出现三段式版本号。

## v1.5 — 2026-12-24

概览首屏性能优化：拆分 ECharts 模块，完整模式专属卡片与图表扩展按需加载；功能、数据与协议保持不变。

### 新增与变更

- `app/src/components/Chart.vue`：基础注册只保留折线图及网格、标线区域、无障碍与布局模块；柱状、饼图、散点、热力、雷达、自定义系列及图例、提示框、日历、视觉映射、标线、标注点等改为按需加载，由 `app/src/lib/echarts-extras.ts` 统一注册。`Chart.vue` 会依据 option 的 series 类型、标记线、雷达/日历/视觉映射与可见的 legend/tooltip 判断是否需要扩展块，首次需要时异步加载并重建图表；现有所有图表继续走同一个包装组件。
- `app/src/pages/Overview.vue`：`ScreenChart` 保持静态依赖以并行加载折线图基础块，避免异步瀑布拖慢主图；`HeatCard`、`AppBump`、`MonthBars`、`TreemapChart`、`AppLanes` 改为 `defineAsyncComponent`，简洁模式不请求这些模块。
- 新增 `app/src/components/charts/rest.ts` 与 `app/src/components/overview/laneLayout.ts`，拆出 `REST_ID` 与 `lanesNeed`，避免仅引用常量时把重量级组件带进入口依赖图；`TreemapChart.vue` 与 `AppLanes.vue` 改为从新模块导入/再导出。
- 版本更新为 `v1.5` / 内部 `1.5.0`、扩展 `1.5`、Tauri 应用清单 `1.5.0`；`Cargo.lock` 随构建更新，无新增运行依赖。
- 文档：新增 `docs/plan-v1.5.md`；README 更新截图、性能说明、迁移说明与文档索引；打包脚本收录 v1.5 计划；新增 `docs/screenshot-v1.5.png`（简洁视图，1440×900）。

### 验证摘要

- `npm run build`（`vue-tsc --noEmit` + Vite）：通过，1164 modules，1.33s。
- `cargo test --workspace`：tai-core 408 passed + C# 兼容测试 1 passed，共 409 passed，0 failed，7 ignored。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed。
- Release 构建（`cargo build --release -p kokatai-app --features custom-protocol`）通过；`target\release\kokatai.exe` 17,006,592 字节，SHA-256 `8ae9bbfc00fb05c43b3c26966824caa96c68f6a0df7c5c622b71a7f8e8716fcf`。
- CDP 实机验证（真实数据，900×600 CSS 视口）：简洁模式 4 张卡片、1 个 canvas、11 个 JS 文件共 1,170,343 字节（v1.4 基线 10 个 JS 文件共 1,440,751 字节，减少 18.8%），CSS 91,087 字节（基线 123,898 字节，减少 26.5%），DOM 382 节点（基线 391）；完整模式 8 张卡片、2 个 canvas，共 16 个 JS 文件 1,391,463 字节，`echarts-extras` 与完整专属卡片只在切换后加载；切回简洁和刷新后保持简洁，无运行时异常或控制台错误。
- 3 次缓存命中 reload 的首屏里程碑：概览外壳/首张卡片中位数 74.1 ms（v1.4 基线 79.3 ms），屏幕时间 canvas 中位数 116.3 ms（基线 127.4 ms）；首轮为 114.9 / 162.3 ms，属于单次冷缓存波动，不将中位数当作冷启动结论。
- 启动日志确认 `KOKATai 1.5.0 starting`、既有 4.7 MB SQLite 无新增表/列、tracker 启动、WebSocket 仅监听 `127.0.0.1:8908`；浏览器扩展 `ego` 重连成功；`PRAGMA integrity_check=ok`。
- Windows PowerShell 5.1 打包与解压安装验证通过；发布包 SHA-256 见发布页与 `.sha256` 校验文件，详细记录见 `docs/DEVLOG.md`。

### 已知限制

- 简洁视图仍加载 ECharts 折线图基础块（约 511 KB）；本轮仅拆分扩展模块与完整模式组件，不改图表实现。
- 性能数据来自本机 WebView2 CDP 采样与单次工作集快照，不覆盖所有硬件、冷启动或长时间运行场景。
- 视图选择仍保存在本机 WebView 存储，不写入 SQLite，不随备份/导入迁移。
- 发布包仍未签名；WebView2 Runtime 依赖系统已有版本。

## v1.4 — 2026-12-24

概览默认进入简洁视图，减少首屏信息密度，同时保留完整视图与全部既有功能；本轮不加入专注会话/番茄钟。

### 新增与变更

- 概览新增 `简洁 / 完整` 视图切换（`app/src/pages/Overview.vue`），选择保存在本机 WebView 的 `localStorage`（键 `kokatai:overview:view`）；未设置时默认简洁。
- 简洁模式采用 2 行网格，只展示屏幕时间、洞察、应用排行、分类 4 张核心卡片；洞察最多显示 6 条且行距更宽松；不挂载时段热力、网站树图、应用走势、近 12 月柱图以及 ShrinkStack 的伴随卡片，因此不创建这些图表与 `ResizeObserver`，并跳过趋势/网站图标取色。切换到完整模式时再按需挂载、取色与重绘。
- 完整模式保留 v1.3 的全部 8 张卡片（ShrinkStack 在空间足够时继续显示“什么时候用的”伴随卡片）、3×3 网格、响应式布局与原有交互；未删除数据能力、路由、后端命令、数据库表或扩展协议。
- `InsightBlock.vue` 增加可选 `maxRows` 属性（仅简洁模式传入 6）；未传入时行为与 v1.3 相同。中英文语言包新增 `ov.view.*` 文案。
- 版本更新为 `v1.4` / 内部 `1.4.0`，扩展版本 `1.4`；新增 `docs/plan-v1.4.md`，更新 README、概览方案状态与打包文档清单。
- 主截图更新为 `docs/screenshot-v1.4.png`（简洁视图）。

### 验证摘要

- `npm run build`（`vue-tsc --noEmit && vite build`）通过，1161 modules。
- `cargo test --workspace`：408 个 tai-core 测试 + 1 个 C# 兼容测试，共 409 passed，0 failed，7 ignored。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed。
- 实机 CDP 验证（1440×900 与窗口默认 CSS 视口）：默认简洁只渲染 4 张卡片；切到完整后 8 个顶层卡片块全部可见、图表 canvas 增加，再切回简洁恢复 4 张卡片；`localStorage` 在 `simple`/`full` 间正确写入，浏览器无运行时异常。简洁模式跳过的图表组件不进入 DOM。
- 启动日志确认 `KOKATai 1.4.0 starting`、SQLite 为既有 4.7 MB 数据库且无新增表/列、WebSocket 仅监听 `127.0.0.1:8908`。
- Windows PowerShell 5.1 下打包与解压安装验证通过；发布包 SHA-256 见发布页与 `.sha256` 校验文件，详细记录见 `docs/DEVLOG.md`。

### 已知限制

- 简洁模式默认收起 4 张非核心卡片；点击概览上方“完整”即可恢复，数据与交互均保留。
- 视图选择保存在本机 WebView 存储，不写入 SQLite，也不会随数据备份或导入迁移；清理 WebView 数据或换电脑后回到默认简洁。
- 本轮未实现可选的专注会话/番茄钟，也未新增目标、提醒或计时器。
- 发布包仍未签名；WebView2 Runtime 依赖系统已有版本。

## v1.3 — 2026-12-24

品牌图标替换、README 改版与下一轮优化调研。

### 新增与变更

- 使用新的猫与沙漏插画母版替换全部应用图标：`app/design/logo/mark.svg`、`mark-paused.svg`、`app/public/favicon.svg`、`logo.png`、`default-icon.png`、Tauri `32x32.png`、`128x128.png`、`128x128@2x.png`、`icon.png`、`icon.ico`（11 个尺寸帧），以及扩展的 `icon48.png`、`icon128.png`、`socket-active.png`、`socket-inactive.png`。
- `LogoMark.vue` 更新图标说明并移除旧的渐变 id 前缀替换逻辑；界面顶栏、设置页等处的 Logo 直接使用新母版，暂停状态使用预去色版本。
- 新增竞品调研文档 `docs/research-v1.3.md`：覆盖 ActivityWatch、ManicTime、RescueTime、Toggl、Clockify、Super Productivity、Timing，整理对 KOKATai 的借鉴与取舍。
- 新增概览页简化方案 `docs/overview-plan-v1.3.md`：提出“结论优先”的首屏布局、卡片处置表、分阶段实施与验收标准；本轮不修改概览代码，等待确认。
- README 重新排版：新增图标、徽章、截图、功能表、数据与隐私表、目录结构与文档导航；打包脚本同时收录调研、概览方案与设计记录文档。
- 版本更新为 `v1.3` / 内部 `1.3.0`，扩展版本 `1.3`。

### 验证摘要

- `cargo test --workspace`：409 passed，0 failed，7 ignored。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed。
- `npm ci`（60 packages）与 `npm run build` 通过；Release 构建通过（2m56s），产物 16,990,208 字节，SHA-256 `b2fb93f60ef01cfa84cc9da1bbc06eaa8f4b0dbc4497a977da17d25a1b4ff7a7`。
- 实机启动 v1.3：日志 `KOKATai 1.3.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；数据库 4.7 MB，无新增表/列；tracker 启动；WebSocket 仅监听 `127.0.0.1:8908`；从 exe 提取的 32×32 图标确认为新图案。
- 新截图 `docs/screenshot-v1.3.png`（1642×1093，222,030 字节）确认顶栏 Logo 已替换。
- Windows PowerShell 5.1 下打包与解压安装验证通过；安装目录 exe 与包内 exe 哈希一致，Run 项指向安装目录，WebSocket 仅监听回环地址，日志确认 v1.3.0 启动且无数据库结构变更。
- 发布包 SHA-256 见发布页与 `.sha256` 校验文件；详细安装与发布记录见 `docs/DEVLOG.md`。

### 已知限制

- 概览页仍是原布局；简化方案只完成文档，未进入界面实现。
- 浏览器扩展需要手动“重新加载”才能看到新图标；Windows 可能缓存旧任务栏/快捷方式图标，重新登录或清理图标缓存后更新。
- 历史截图 `screenshot-v1.0/1.1/1.2.png` 保留为版本记录，仍显示旧图标。
- 发布包仍未签名；WebView2 Runtime 依赖系统已有版本。

## v1.2 — 2026-12-24

可靠退出与断线续传。

### 新增与变更

- 桌面端新增 `kokatai.exe --quit`：已运行时通知主实例保存状态、停止采集、停止 WebSocket 并正常退出；没有运行实例时直接以退出码 0 结束，不启动界面、不写入运行标记。单实例插件在收到 `--quit` 时调用 `app.exit(0)`，不再显示窗口。
- 安装与打包脚本新增 `Stop-Kokatai`：先请求优雅退出并等待，超时后再强制结束残留的 `kokatai.exe`，随后清理旧版 `kokataid.exe`。
- 浏览器扩展升级到 1.2：断线时未能发送的记录保存在 `chrome.storage.local`，最多 500 条；service worker 重启后恢复队列，重连后按 FIFO 补发。新增 `storage`、`alarms` 权限。
- 扩展连接逻辑加固：连接中/已连接状态防重入，旧 socket 回调不再影响新连接；keepalive 只保留一个定时器；断线 5 次后暂停页面计时并每分钟重试；`chrome.alarms` 在 worker 被回收后仍能唤醒重连。
- 版本更新为 `v1.2` / 内部 `1.2.0`；扩展版本 `1.2`。新增扩展自动化测试 `extension/tests/service-worker.test.mjs`。
- README、界面截图与开发记录更新到 v1.2。

### 验证摘要

- `cargo test --workspace`：409 passed，0 failed，7 ignored。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed。
- 前端 `npm run build`、`cargo check -p kokatai-app`、Release 构建通过。
- 实机验证：`--quit` 关闭运行中的 v1.2 后日志记录 `quit requested by a second instance`、`tracker stopped`、`KOKATai exited`，无残留进程；无实例时 `--quit` 退出码 0；随后重启不再出现 `previous run did not exit cleanly` 警告。
- Windows PowerShell 5.1 下打包与安装脚本验证通过；安装目录 exe 与发布包内 exe 的 SHA-256 一致，Run 项指向安装目录，WebSocket 仅监听 `127.0.0.1:8908`，数据库完整性检查通过。
- 详细命令、耗时与安装验证见 `docs/DEVLOG.md`。

### 已知限制

- 待补发队列保存在浏览器本地，协议没有服务端确认与去重；断线瞬间正在发送缓冲中的记录仍可能缺失。
- 扩展更新后需要在浏览器扩展页手动“重新加载”；旧版 1.1 扩展可以继续连接，但不具备持久队列。
- 第二个实例在转发 `--quit` 之前仍会写启动日志并打开数据库，然后由单实例插件退出；该日志属于正常现象。
- 发布包未签名，WebView2 Runtime 依赖系统已有版本。

## v1.1 — 2026-12-24

桌面端整体切换为 Tai 2.5.0 的完整应用壳（Rust + Tauri 2 + Vue 3），替代 v1.0 的 egui 界面与独立守护进程。

### 新增与变更

- 单文件 `kokatai.exe`：采集、SQLite 存储、托盘、WebSocket 服务与图表界面合一，不再需要 `kokataid.exe`；旧版后台服务由安装脚本清理。
- 完整界面：概览、明细、分类、设置四个主页面，包含洞察、时段热力、应用/网站详情、趋势与月度对比、分类规则、提醒、忽略名单、窗口标题规则。
- 数据工具：自动备份、备份恢复、分类导入导出、旧版 Tai 数据导入（合并/替换）、旧版自启项检查。
- 系统集成：托盘常驻、单实例、暂停记录、任务栏计时与桌面统计组件、当前用户自启；关闭窗口后继续采集。
- 品牌适配：`KOKATai` 产品名与图标、中文/英文界面文案、托盘与通知标题、自启项名称；扩展版本更新为 1.1。
- 数据目录继续使用 `%LOCALAPPDATA%\KOKATai`，兼容 KOKATai v1.0 与旧版 Tai 数据；`TAI_ROOT` 用于开发与测试隔离。
- WebSocket 仍只监听 `127.0.0.1:8908`，路径 `/TaiWebSentry`；后台保护逻辑与过滤规则沿用上游核心。
- 更新检查指向本仓库 Release；默认关闭，只打开发布页，不自动替换程序。
- 打包改为 `npm ci` + 前端构建 + `cargo build --release -p kokatai-app --features custom-protocol`；安装脚本改为部署单个 exe，并按需写入自启项。
- README、界面截图与验证记录更新到 v1.1。

### 验证摘要

- 前端 `npm run build` 通过；`cargo test --workspace` 全量通过；Release 构建通过。
- 实机验证：真实历史数据加载、界面渲染、托盘与自启、回环 WebSocket 监听、扩展连接、安装脚本部署。
- 详细命令与结果见 `docs/DEVLOG.md`。

### 已知限制

- 发布包未签名，首次运行可能触发 SmartScreen 提示；WebView2 Runtime 需系统已有或另行安装。
- 网站统计依赖手动加载 `extension/chrome`；旧数据中的网站图标绝对路径可能失效。
- 旧版数据迁移由界面导入器或手工复制完成，导入旧版自启清理在部分系统上需要管理员确认。

## v1.0 — 2026-12-24

首个公开版本。

### 新增

- `kokataid.exe`：后台用量采集服务，基于 Tai 2.5.0 的 Rust 核心库（MIT），单实例运行，网站统计服务仅监听 `127.0.0.1:8908`。
- `kokatai.exe`：轻量原生界面（egui），只读展示今日应用/网站用时、应用排行 TOP 30、网站排行 TOP 30、近 7 天趋势。
- `scripts/install.ps1` 与发布包根目录 `install.ps1`：复制程序到 `%LOCALAPPDATA%\Programs\KOKATai`，注册当前用户登录自启后台服务，并启动采集。
- 旧版 Tai 数据迁移说明；实测迁移 234 个应用、2213 条日记录、5373 条小时记录、3892 条网页记录，逐表行数与秒数一致、数据库完整性检查通过。
- 浏览器扩展：复用 Tai 的 Chrome/Edge MV3 扩展，品牌名与说明改为 KOKATai。
- 中文字体自动加载；默认数据目录 `%LOCALAPPDATA%\KOKATai`，可用 `--data` 或 `KOKATAI_DATA` 覆盖。
- 中文 README、MIT 许可与原项目版权声明、便携压缩包打包脚本。

### 已知限制

- 尚未提供设置页、托盘和界面内的开机启动开关；自启由安装脚本注册到当前用户注册表 Run 项。
- 旧版数据迁移按 README 手工复制目录完成，暂无图形导入入口，也不自动删除旧版 Tai 的启动项。
- 界面只读展示应用与网站排行、近 7 天趋势；分类、导出、提醒等功能沿用核心库能力，尚未接入界面。
- 网站统计依赖手动加载 `extension/chrome` 扩展；后台服务未运行时网站数据不会入库。
- 旧版 Tai 的网站图标字段可能保存旧安装目录的绝对路径；数据迁移后旧图标路径可能失效，不影响时长统计。

### 上游与许可

- 上游项目：[Tai](https://github.com/woijfwefw/Tai)，MIT，Copyright (c) 2022 Plan shit。
- 本项目修改：新增独立守护进程入口、只读查询模块与原生桌面界面；新增安装与打包脚本；修改扩展名称与说明。
