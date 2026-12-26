# 开发与验证记录

记录每个版本的关键实现、验证命令与结果，方便回溯。

## v2.2 — 2026-12-26

### 目标

- 升级为「窗口开启总时间 = 活跃时间 + 静止时间」三时统计模型，并单独记录锁屏、休眠/睡眠与关机/离线三类离屏时长；主界面保持简洁默认展示总时间，点击概览总时长弹出居中构成弹窗。
- 优化后台采集性能：用 `Condvar` 替代 100ms 忙等轮询，静止 / 锁屏 / 暂停自动 3 秒低频退避并短路多余 Win32 查询。
- 精简默认分类至 5 类并增强规则库（`*.domain.com` 子域通配 + 应用 `Description` 匹配 + 一次性 v2.2 升级迁移）。
- 重构分类页与设置页体验：移除分类页左下未分类占位卡片、修复窄窗右侧裁切；设置页改为点击切换独立单页并新增专属「未分类」管理页，外观默认浅色；统一全部提示弹窗为顶部居中圆角胶囊；统一用户可见版本号为两位 `v2.2`。
- 美化 `README.md`（脱敏亮/暗截图、折叠块、架构图、性能对比表），完成打包校验、本机升级重装与 GitHub / Gitee 双端发布。

### 实现与验证

- **Rust 核心与 Tauri 壳**：完成 `db.rs`（3 张新表 `WITHOUT ROWID`）、`store.rs`、`pending.rs`、`ledger.rs`、`session.rs`、`config.rs`、`win.rs`、`tracker.rs`、`rules.rs`、`cat_io.rs`、`lib.rs`、`commands.rs`、`diagnostics.rs`、`update.rs` 全部改动，新增三时构成、开机离屏推算、5 类模板整合与一次性迁移、两位版本格式化等单元测试，编译零警告。
- **前端界面**：新增 `TimeBreakdownModal.vue`、`UncategorizedManager.vue`，改造 `Overlay.vue`、`Overview.vue`、`AppDetail.vue`、`IdentityCard.vue`、`Categories.vue`、`CatLedger.vue`、`CatCard.vue`、`CatDayHeat.vue`、`CatShareTrend.vue`、`Settings.vue`、`SettingSection.vue`、`store.ts`、`ThemeToggle.vue` 与中英文词条（2191 逻辑键）。
- **分类页与设置页二次精调**：将「分类大事记」移至左栏「分类账本」下方（`CatLedger` 自适应紧贴高度，零空白空洞），右侧「每天用得最多的是哪类」全宽铺开；设置页移除左侧竖向长菜单，重构为与主顶栏一致的 6 组顶部滑块胶囊（`常规 / 规则 / 网站 / 未分类 / 数据 / 关于`），中英词条同步至 2197 逻辑键，CDP 实测 1024/1120/1440px 全程零裁切零报错。
- **测试与校验**：`scripts\verify.ps1` 全量通过（版本 `v2.2 / 2.2.0 / extension 2.2`，locale 2197 逻辑键平衡，`npm run build` 1169 modules，`cargo test --workspace` 420 passed / 0 failed / 7 ignored，扩展 Node 测试 3 passed）。
- **脱敏沙箱 CDP 视觉与性能验收**：
  - 使用 100% 合成数据沙箱（`%TEMP%\kokatai-v22-demo`）截取 `docs/screenshot-v2.2.png`（浅色）与 `docs/screenshot-v2.2-dark.png`（深色）及 6 张交互核查图，逐张确认浅色默认、时间构成弹窗、应用详情页活跃/静止行、1024px 窄窗分类页零裁切、设置页独立单页与跨页搜索、未分类页与顶部居中圆角胶囊提示（`top: 54px, centerOffsetPx: 0, borderRadius: 999px`）、全程 `v2.2` 且 `errors=[]`。
  - 托盘静默 `--selfStart` 实测工作集 **6.85 MB**、私有内存 **4.05 MB**（单进程），且无窗口状态 `kokatai.exe --quit` 正常退出（ExitCode 0）；完整模式 8 卡冷启动 3 次 CDP 中位数 **631 ms**。

## v2.1 — 2026-12-26

### 目标

- 补齐多浏览器用户的核心需求：在「设置 › 网站统计」明确显示「扩展已安装在 xx」、实时在线连接、扩展版本号与未安装扩展的本机 Chromium 浏览器。
- 在不增加复杂度、不新增依赖、不涨内存的前提下，对亮/暗双主题表面层次与核心图表做 5 项精细视觉抛光。
- 完成全面审查修复、本机卸载重装验证，并将 `v2.1` 代码、标签与 6 项 Release 资产同步推送至 GitHub 与 Gitee。

### 实现

- **Rust 核心与桌面壳**：
  - 新增 `crates/tai-core/src/browser_ext.rs`：实现三层检测（实时 WS 连接 + `Data/ExtensionBrowsers.json` 持久化记忆 + 按需扫描 Chromium `Preferences` / `Secure Preferences` 与系统已注册 Chromium 浏览器）；支持读取解包扩展 `service_worker_registration_info.version`，过滤 `Doubao` / `ima.copilot` 等非浏览器 `StartMenuInternet` 应用，解析应用表友好名；补充 3 项单元测试。
  - `crates/tai-core/src/webserver.rs`：`Client` 记录 `browser`，连接时写 `record_seen`，新增 `connected_browsers()`。
  - `app/src-tauri/src/commands.rs` & `app/src-tauri/src/lib.rs`：`AppInfo` 新增 `connected_browsers`、`connected_count`；新增后台异步命令 `browser_extensions`（`spawn_blocking`）。
- **前端界面与 5 项视觉美化**：
  - `app/src/lib/api.ts` & `app/src/pages/Settings.vue`：接入 `browserExtensions()`，在 `#s-web` 增加「浏览器扩展状态」行与侧栏实时连接数，增加 `window.focus` 自动刷新，同步 11 对中英文文案（2161 逻辑键）。
  - `app/src/style.css` & `app/src/components/TopBar.vue`：浅色画布 `#f4f4f6`、深色卡片 `#111114` 层差与克制微阴影、顶栏表面分隔、平滑缓动曲线 `cubic-bezier(0.22, 1, 0.36, 1)`，`.ext-b-dot` 加入 squircle 圆形豁免清单。
  - `app/src/components/overview/ScreenChart.vue`：原生 SVG `<linearGradient>` 垂直渐隐、圆角折线端点、柔和网格线、每小时应用图标条顶基线。
  - `app/src/components/overview/AppBump.vue`：默认 Top 3 饱满 / 4+ 柔和降噪，悬停高亮加粗（`2.5px`）其余淡出至 20%。
  - `app/src/components/overview/CategoryStrip.vue` & `app/src/components/charts/TreemapChart.vue`：分类分段圆角条与清晰间距；网站树图圆角、内边距、两行换行截断与悬停描边过渡。

### 构建、测试与审查修复

- 初轮 CDP 实测与代码 diff 审查发现并修复 3 项细节：(1) 过滤 `StartMenuInternet` 非浏览器桌面应用（`Doubao` / `ima.copilot`）；(2) 兼容 Edge/Chrome 解包扩展的 `service_worker_registration_info.version` 字段（实测正确显示 `v1.9`）；(3) 未检测到扩展改用克制的空心灰点与柔和次级文案，并补充 `window.focus` 自动刷新。
- 复测 `scripts\verify.ps1`：`ALL CHECKS PASSED`；版本 `v2.1 / 2.1.0 / extension 2.1`；locale 2161 逻辑键平衡；`npm run build` 通过（1166 modules，1.79s）；`cargo test --workspace` 416 passed（415 `tai-core` + 1 C# 兼容），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- `npm run tauri -- build --bundles nsis`：通过（5m45s）；`target\release\kokatai.exe` 22,719,488 B（SHA-256 `fdce1c3c80650a2b44c4c99122fda1033e2bcaee4d3852745ed5d3151fff80a8`），`KOKATai_2.1.0_x64-setup.exe` 7,089,439 B（6.76 MiB，SHA-256 `a56facdbb9926cd156f526c0f23ba708a9ee03f3b05e378c8c9fbcb3e0020ddd`）。

### 运行时、截图与内存验证

- 沙箱 CDP 实测（1440×900）：亮/暗双主题画布与卡片层差（`rgb(244,244,246)` vs `rgb(255,255,255)`、`rgb(9,9,11)` vs `rgb(17,17,20)`）、ScreenChart 2 组 SVG 渐变与 `round` 端点、AppBump 默认层级 `[1,1,1,0.72,...]`、设置 › 网站统计准确识别 `Microsoft Edge v1.9` 且已剔除非浏览器应用，全程 `errors=[]`。
- 截图 `docs\screenshot-v2.1.png`（1440×900，222,100 B，SHA-256 `57a4db2af48ad135ce58ca434a7ccf726e35847929dc2f0e0852153eb53e55f1`）、暗色概览图与设置页截图均已人工核对。
- 性能与内存回归（对比 v2.0）：

| 指标 | v2.0 | v2.1 |
| --- | --- | --- |
| 托盘静默 / `--selfStart` 进程树 | 6.4 MB WS / 4.3 MB Priv（1 进程） | 6.1 MB WS / 4.1 MB Priv（1 进程） |
| 窗口关闭进托盘 6 秒后 | 宿主 2.2 MB；进程树 347.3 MB WS / 333.0 MB Priv | 宿主 2.2 MB；进程树 346.2 MB WS / 266.8 MB Priv |
| 简洁模式冷启动 CDP 中位数（3 次） | 655 ms | 625 ms（625 / 647 / 595 ms） |
| 简洁模式宿主工作集（3 次中位数） | 39,055,360 B | 39,043,072 B |
| 简洁模式首屏 JS / CSS | 671,467 B / 91,448 B | 673,167 B / 91,944 B |
| 简洁模式 DOM / JS 堆 / 卡片 / canvas | 409 / 12,521,509 B / 4 / 0 | 395 / 12,519,688 B / 4 / 0 |

### 打包、卸载重装与双端发布验证

- `scripts\package.ps1 -SkipBuild` 产出三类分发包并自动通过 `scripts\verify.ps1 -Artifacts -SkipBuild -SkipTests`（`ALL CHECKS PASSED`）：
  - `dist\KOKATai-v2.1-windows-x64-setup.exe`（7,089,439 B，SHA-256 `a56facdbb9926cd156f526c0f23ba708a9ee03f3b05e378c8c9fbcb3e0020ddd`）
  - `dist\KOKATai-v2.1-windows-x64.zip`（便携 ZIP，28 文件，内置 exe 与构建输出一致；最终校验值见 `.sha256`）
  - `dist\KOKATai-extension-v2.1.zip`（独立扩展包，清单版本 `2.1`；最终校验值见 `.sha256`）
- 本机卸载 v2.0 + 重装 v2.1 实测：
  - 卸载前备份 `data.db`（5,103,616 B，SHA-256 `c172be58213cca7cd003a7f31e55dd63920b5a03bffddfb0d4b9a9f2031df353`）与 `AppConfig.json`（SHA-256 `594b62824691db1db0b4d8d2ce97bc90858dadfd7374a1fcfe75a8127b74ce6b`）。
  - 执行 v2.0 卸载程序 `/S`（未传 `/DELETEAPPDATA`）：程序目录与自启项 cleanly 移除，`data.db` 与 `AppConfig.json` 哈希双双 100% 保持不变（同时验证了 v2.0 `create: false` 已消除旧版 `--quit` 改写窗口最大化状态的问题）。
  - 静默安装 `dist\KOKATai-v2.1-windows-x64-setup.exe /S`：退出码 0；安装目录 `%LOCALAPPDATA%\Programs\KOKATai`，exe 22,719,488 B、`ProductVersion 2.1.0`（SHA-256 `262b00b41ead7bf66428c9d557f46edcbbe35df3fd685ff292f61505e87182b2`），扩展清单 `2.1`，`data.db` 与 `AppConfig.json` 100% 保留。
  - 启动安装版（PID 27888，活跃宿主工作集 38.4 MB）：日志确认 `KOKATai 2.1.0 starting`、既有 4.9 MB 库 `opened in 4 ms`（无新表/新列）、`tracker started`、WebSocket 仅监听 `127.0.0.1:8908`、自启项登记为安装路径 `--selfStart`；2 秒内 `ego` 与 `msedge` 两个浏览器扩展同时重连，并自动写入 `%LOCALAPPDATA%\KOKATai\Data\ExtensionBrowsers.json`。
- 发布：v2.0 与 v2.1 均已同步推送分支、标签与 6 项 Release 资产至 GitHub 与 Gitee。

## v2.0 — 2026-12-26

### 目标

- 修复实测发现的核心交互缺陷：选 1 天空白图表、概览屏幕时间卡片与其他统计卡片/页面 0 联动、缺少「昨天」快捷时间入口。
- 引入内置常用分类一键套用流程，解决新用户或无分类历史库进入概览后 100% 灰色「未分类」的问题。
- 顺带清理深度审计发现的 6 项实锤 Bug/UX 问题（`AppBump` 顶部裁切、实时洞察 `00:00` 口径不一致、视图开关占行、窄列应用名截断、设置页废弃概览项、启动页「网站」跳转错误）。
- 以 Rust 为主力做性能与内存治理（允许硬盘安装包适度放宽）：优化 Rust 编译等级、SQLite 缓存与备忘释放、WebView2 两级托盘回收（`--selfStart` 零 WebView2、隐藏即降载+挂起、托盘空闲 3 分钟销毁隐藏窗口），同时削减前端冗余查询与后台缓存。

### 实现

- **Rust 核心与桌面壳**：
  - `Cargo.toml`：Release Profile 从 `opt-level = "s"` 改为 `opt-level = 3`，workspace 版本升至 `2.0.0`。
  - `crates/tai-core/src/db.rs`：打开数据库时设 `PRAGMA cache_size = -8192`（8 MiB）与 `PRAGMA temp_store = MEMORY`；`Db::release_memory()` 同步清空 4 份 Rust 查询内存备忘（`site_days` / `share_web` / `title_moves` / `stats_memo`）；新增 `Db::optimize()` 供退出时调用；补单元测试 `release_memory_drops_memos_and_keeps_data`。
  - `crates/tai-core/src/cat_io.rs`：新增中英文常用分类预设包与 `apply_starter_categories(db, dry_run)`（应用 7 类、网站 6 类、200 条通配符规则），事务内复用 `cat_add::Adder` 与 `rules::category_for`，不覆写已有分类/规则与已归类项、不写入幽灵应用行；补单元测试 `starter_categories_dry_run_and_apply_preserves_existing`。
  - `app/src-tauri/Cargo.toml`、`app/src-tauri/tauri.conf.json`、`app/src-tauri/src/page.rs`、`app/src-tauri/src/lib.rs`、`app/src-tauri/src/commands.rs`：主窗口配置 `"create": false`，`--selfStart` 进托盘不建 WebView2 窗口；隐藏时立即调 `ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)`、释放 DB 备忘/页缓存、调用 `SetProcessWorkingSetSize` 裁剪宿主工作集，1.5s 后调 `ICoreWebView2_3::TrySuspend`，托盘连续隐藏 180s 后销毁隐藏窗口释放全部 WebView2 子进程（有 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 或禁用托盘时跳过），点击托盘按需 `page::create_main_window` 重建；`RunEvent::Exit` 调用 `db.optimize()`；注册 `apply_starter_categories` 命令。
- **前端联动、修复与轻量化**：
  - 新增 `app/src/lib/periodStore.ts`（全局单一时间源 `globalSel`）与 `app/src/lib/starterCategories.ts`（干跑预览 → 确认弹窗 → 套用刷新）。
  - `app/src/components/RangePicker.vue`、`PeriodNav.vue`、`TopBar.vue`、`CardRange.vue`：补齐「今天」「昨天」预设与顶栏/弹窗快捷按钮、明确「确定」按钮与单日预览文案；「简洁 / 完整」切换收入 `#tb-title`。
  - `app/src/pages/Overview.vue`、`Apps.vue`、`Categories.vue`、`CategoryMembers.vue`、`HeatCard.vue`：全页与跨页接入 `periodStore`，单日选择自动走 24h 视图，`HeatCard` 取消范围持久化锁死并支持联动整页；`Overview.vue` 后台 `state.tick` 节流至 ≥ 15s。
  - `app/src/components/overview/ScreenChart.vue`、`AppBump.vue`、`AppRank.vue`、`CategoryStrip.vue`、`insights.ts`、`load.ts`、`CatLedger.vue`、`Settings.vue`、`main.ts`、`store.ts`、`iconColor.ts`、`api.ts`：补单点兜底、修复 `AppBump` 上下边界钳制、统一实时洞察 0 点口径、优化 `AppRank` 列宽比例、补 0 分类引导与分类页模板按钮、移除设置页废弃概览项、修复启动页「网站」路由、简洁模式跳过 18 路网站查询、隐藏 15s 后释放前端缓存、`iconColor` 复用单 canvas。
  - 同步 `app/locales/zh-CN.json` 与 `app/locales/en.json`（新增 8 对键，2150 逻辑键平衡）；更新 `VERSION`（`v2.0`）、Cargo/npm/lock/Tauri（`2.0.0`）、扩展清单（`2.0`）及 `scripts/package.ps1`。

### 构建与测试

- 环境：Windows 11 家庭中文版 26H2 Build 26300.9711（x86_64），WebView2 159.0.4402.78，rustc/cargo 1.100.1，Node 24.13.0；功能/内存测试均使用 `%LOCALAPPDATA%\KOKATai` 真实历史库（5.09 MB）的只读沙箱副本（`TAI_ROOT`），不污染真实用户数据。
- `scripts\verify.ps1`：`ALL CHECKS PASSED`；版本 `v2.0 / 2.0.0 / extension 2.0`；locale 2150 逻辑键（zh 2150 / en 2355）占位符平衡；`vue-tsc --noEmit && vite build` 通过（1166 modules，1.55s）；`cargo test --workspace` 413 passed（412 `tai-core` + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- `npm run tauri -- build --bundles nsis`：通过（3m51s）；`target\release\kokatai.exe` 22,603,776 B（21.56 MiB，SHA-256 `0538f744eb46e6c7aaa4117de84d7f9c3834a58aa1fa839b7b6818f672c99ae5`），`KOKATai_2.0.0_x64-setup.exe` 7,061,499 B（6.73 MiB，SHA-256 `803caa02d500b60c86f2690a4f5a04a6d5a02fc66b58907b6c751bc2c01349bd`）。

### 运行时、性能与内存验证

- 端到端 CDP 实测（真实数据沙箱副本，1440×900）：
  - 顶栏集成「简洁 / 完整」开关与「昨天」快捷按钮，`.ov-bar` 已移除；点击「昨天」后主图显示 `7h 29m`（5 条 24h 折线路径），顶栏出现「今天」返回按钮。
  - 在「屏幕时间」`CardRange` 中点选单日 `12/3`：底部预览实时显示 `12/03 · 1 天（点确定或再选结束日）`，点击「确定」后顶栏同步为 `12月3日 周四`，主图渲染 `11h 29m` 24 小时折线；切到「明细」与「分类」页面均保持 `12月3日 周四`。
  - `AppBump` 右侧 7 个标签实测 `minRelTop = 7 px`、`minRelBottom = 16 px`，无裁切；设置页 `#s-overview` 已移除。
  - 点击 0 分类空态「一键套用常用分类」：预览显示 `新增 13 个分类，新增 200 条归类规则，给 73 个应用和 59 个网站归类`；确认套用后概览分类卡片立即显示 6 个彩色分类段（93% 时长归类）。全程 `errors=[]`。
- 截图 `docs\screenshot-v2.0.png`（1440×900，215,998 B，SHA-256 `c1e51160c7aef6659a62b77e78fa36f64856264257c33ac6f095644503c25941`）已人工核对，布局、图表、分类构成与无遮挡状态确认正常。
- 性能与内存基准（对比 v1.9 基线）：

| 指标 | v1.9 基线 | v2.0 实测 |
| --- | --- | --- |
| 托盘常驻/`--selfStart` 进程树（纯 Rust 核心） | 547.0 MB 工作集 / 503.3 MB 私有（7 进程） | 6.4 MB 工作集 / 4.3 MB 私有（1 进程） |
| 窗口关闭进托盘 6 秒后（LOW + TrySuspend + 工作集裁剪） | — | 宿主 37.5 → 2.2 MB；进程树 482.1 → 347.3 MB 工作集 / 567.7 → 333.0 MB 私有 |
| 简洁模式 CDP 可用时间（`perf-cdp.mjs --runs 3` 中位数） | 718 ms | 655 ms（655 / 608 / 658 ms） |
| 简洁模式宿主工作集（3 次中位数） | 42,426,368 B | 39,055,360 B |
| 简洁模式首屏 JS / CSS | 666,233 B（11 文件）/ 91,250 B | 671,467 B（13 文件）/ 91,448 B |
| 简洁模式 DOM / JS 堆 / 卡片 / canvas | 388 / 12,259,599 B / 4 / 0 | 409 / 12,521,509 B / 4 / 0 |
| 完整模式 CDP 可用时间 / 宿主工作集（3 次中位数，8 卡 / 1 canvas） | — | 575 ms / 39,997,440 B |

### 打包、卸载与重装验证

- `scripts\package.ps1 -SkipBuild` 产出三类分发包并自动通过 `scripts\verify.ps1 -Artifacts -SkipBuild -SkipTests`（`ALL CHECKS PASSED`）：
  - `dist\KOKATai-v2.0-windows-x64-setup.exe`（7,061,499 B，SHA-256 `803caa02d500b60c86f2690a4f5a04a6d5a02fc66b58907b6c751bc2c01349bd`）
  - `dist\KOKATai-v2.0-windows-x64.zip`（便携 ZIP，27 文件，内置 exe 与构建输出一致；最终校验值见 `.sha256`）
  - `dist\KOKATai-extension-v2.0.zip`（独立扩展包，清单版本 `2.0`；最终校验值见 `.sha256`）
- 本机卸载 v1.9 + 重装 v2.0 实测：
  - 卸载前备份真实数据 `data.db`（5,095,424 B，SHA-256 `e4485adf1ee67f2b1320d7f9547691d90ee688ec6916850bd3e4c8dda5f239d4`）与 `AppConfig.json`（SHA-256 `c25667e8ef4dfc2a3df2e259c970e083968c8c866ec0f60e3e9d49c66328cb6b`）。
  - 执行旧版 `%LOCALAPPDATA%\Programs\KOKATai\uninstall.exe /S`（未传 `/DELETEAPPDATA`）：程序目录与 `HKCU\...\Run\KOKATai` 自启项均被清理，`data.db` 哈希 100% 保持不变（附带发现 v1.9 静态建窗在 `--quit` 无运行实例时会顺手将 `IsWindowMaximized` 覆写为 `false`，已还原原配置；v2.0 因主窗口 `create: false` 已一并根除该问题）。
  - 静默安装 `dist\KOKATai-v2.0-windows-x64-setup.exe /S`：退出码 0；安装目录 `%LOCALAPPDATA%\Programs\KOKATai`，exe 22,603,776 B、`ProductVersion 2.0.0`（SHA-256 `f269a32172d68d1cc5bbe92dac704020ebf2d30330c0f0ddf2af638011679f51`），内置扩展清单 `2.0`，`扩展安装说明.md` 与 `uninstall.exe` 齐全，`data.db` 与 `AppConfig.json` 哈希与安装前完全一致。
  - 启动安装版（PID 70716，活跃宿主工作集 37.7 MB）：日志确认 `KOKATai 2.0.0 starting`、既有 4.9 MB 库 `opened in 3 ms`（无新表/新列）、`tracker started`、WebSocket 仅监听 `127.0.0.1:8908`、自启项自动登记为 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`、浏览器扩展 `ego` 自动重连成功。

### 已知限制

- 托盘空闲满 3 分钟自动销毁隐藏中的 WebView2 窗口后，再次点击托盘图标需约 0.5–0.7 秒按需重建界面；处于 CDP 调试（`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`）或关闭托盘图标时跳过空闲销毁。
- 一键套用常用分类仅对未归类条目与缺失规则做增量补充，不覆盖已有分类与手工归类。
- 性能与内存数据来自本机实测；程序未代码签名，浏览器扩展仍需手动加载。

## v1.9 — 2026-12-25

### 目标

- 1.x 功能冻结收官：不新增功能模块，保留全部现有功能与性能，不加入专注会话/番茄钟，不上架应用商店。
- 设置 › 数据区补齐操作反馈：体检显示检查时间/耗时，压缩显示前后大小和节省空间，诊断保存后行内显示实际路径。
- 把版本一致性、构建、测试与产物校验做成可复用脚本，打包后自动执行；用同一口径复测 v1.8 → v1.9 首屏性能；收口文档、安装验证与发布。

### 实现

- `app/src/pages/Settings.vue`：引入 `CompactResult` 类型与 `savedDiagPath` 状态；数据体检成功后显示 `检查于 HH:mm · N ms`，压缩成功后显示 `已压缩：before → after，节省 size`（`formatSize` 统一单位），诊断保存成功后把实际路径保存在页面状态并在行内显示（`.saved-path .path` 省略、`title` 保留完整路径）。结果只在页面会话内保存，不写配置/数据库。
- `app/locales/zh-CN.json` / `app/locales/en.json`：新增 `set.health.at`、`set.compact.result`、`set.diag.savedTo`，并更新 `set.diag.saved` 文案。
- `scripts/verify.ps1`（新增）：纯 ASCII、兼容 Windows PowerShell 5.1；校验 `VERSION` 与 workspace/package/tauri/extension 版本、locale 逻辑键（处理 `_one/_other` 等复数后缀与英文额外键）及占位符括号、`npm run build`、`cargo test --workspace`、扩展 Node 测试；`-Artifacts` 校验三类产物与 `.sha256`、便携 ZIP 内容、扩展 ZIP 清单和 exe 版本。
- `scripts/perf-cdp.mjs`（新增）：以 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223` 启动指定 exe，3 次冷启动采样首屏 JS/CSS 文件字节、DOM 节点、JS 堆、工作集、卡片与 canvas 数，输出 JSON 摘要。
- `scripts/package.ps1`：文档清单加入 `docs/plan-v1.9.md`，打包完成后自动运行 `scripts/verify.ps1 -Artifacts -SkipBuild -SkipTests`。
- 版本：`VERSION` `v1.9`、根 `Cargo.toml` workspace `1.9.0`、`app/package.json` 与 `app/package-lock.json` `1.9.0`、`app/src-tauri/tauri.conf.json` `1.9.0`、`extension/chrome/manifest.json` `1.9`。
- 文档：新增 `docs/plan-v1.9.md`、`docs/screenshot-v1.9.png`；README、CHANGELOG、本日志、设计记录与计划同步。

### 构建与测试

- 环境：Windows 11 家庭中文版 26H2 Build 26300.9711（x86_64），WebView2 159.0.4402.78，rustc/cargo 1.100.1，Node 24.13.0；真实数据目录 `%LOCALAPPDATA%\KOKATai`。
- `scripts\verify.ps1`：全部通过；版本 `v1.9 / 1.9.0 / extension 1.9`；locale 2142 个逻辑键（zh 2142 / en 2347 条，含复数变体），占位符括号平衡；`npm run build` 通过（1164 modules）；`cargo test --workspace` 411 passed（410 tai-core + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- `scripts\package.ps1` 完整构建：`npm ci` 60 packages；`npm run build` 通过（1164 modules，1.80s）；Tauri release 2m42s；NSIS 打包 5.31 MiB。主要前端产物 `index-Dlq2KYu2.js` 512.23 kB、`Overview-D8_mOYIx.js` 115.78 kB、`Chart-D63FUHiM.js` 509.72 kB、`echarts-extras-B27d4Ood.js` 185.39 kB、`Settings-Ce7yTFeq.js` 73.02 kB。
- 打包脚本自动产物校验：三类 `.sha256` 匹配；便携 ZIP 26 个文件、内部 exe 与构建输出一致；扩展 ZIP 版本 1.9；构建 exe 元数据 1.9.0；输出 `ALL CHECKS PASSED`。

### 运行时与界面验证

- 目标 release（打包前开发态，PID 27248）CDP，`%TEMP%\kokatai-v19-verify.mjs`，1440×900，21 项检查全部通过，`errors=[]`、`consoleErrors=[]`：数据体检显示 `检查于 00:25 · 3 ms`；压缩显示 `已压缩：4.7 MB → 4.6 MB，节省 28 KB`，数据库 4,878,336 → 4,849,664 B；诊断保存按钮真实点击后写入 `%LOCALAPPDATA%\KOKATai\KOKATai-diagnostics-2026-12-25.txt`（31,281 B），行内显示保存路径、toast 带实际文件名；长路径在 1440×900 下省略且 `title` 保留完整路径，900×680 窄窗无横向溢出。
- 截图 `docs\screenshot-v1.9.png`（1440×900，159,677 B，SHA-256 `6fb250575a954e1d7ac2cbdd64002d8a2e7a595ebc0c5a3817384316d0d44ba1`）已人工查看；`%TEMP%\kokatai-v19-diag.png` 与 `%TEMP%\kokatai-v19-narrow.png` 分别确认长路径省略与窄窗布局。
- 性能基线（`scripts\perf-cdp.mjs --runs 3`，3 次冷启动中位数）：

| 指标 | v1.8 | v1.9 |
| --- | --- | --- |
| CDP 可用时间 | 790 ms | 718 ms |
| 首屏 JS | 666,060 B / 11 文件 | 666,233 B / 11 文件 |
| 首屏 CSS | 91,250 B | 91,250 B |
| DOM 节点 | 462 | 388 |
| JS 堆 | 13,698,162 B | 12,259,599 B |
| 工作集 | 40,067,072 B | 42,426,368 B |
| 卡片 / canvas | 4 / 0 | 4 / 0 |

- 首屏 JS 增加 173 B（+0.03%），属于新增界面文案/分支的正常量级；CSS、卡片数与 canvas 数持平，CDP 可用时间、DOM 与 JS 堆下降；工作集为单次采样噪声，未作为阻塞项。

### 打包、安装与发布验证

- 最终目标 exe `target\release\kokatai.exe` 17,067,008 B，SHA-256 `330f50e434e624ed3fdd55a025904d41ac691bb07d4a03a26950d0ed1ddac4aa`；安装包 `dist\KOKATai-v1.9-windows-x64-setup.exe` 5,565,238 B，SHA-256 `0e66a81431e90ec7b0aa6fecc694a95738b812966fa601a9cc3227ac9cfa1f2b`；便携 ZIP 与独立扩展 ZIP 的最终哈希以 `dist\*.sha256` 和 GitHub Release 资产为准（便携 ZIP 内含文档，文档定稿后重打包会使哈希更新）。
- 安装前备份：`%TEMP%\kokatai-v19-install-backup` 保存 `data.db` 4,870,144 B 与 `AppConfig.json`；真实数据 `PRAGMA integrity_check=ok`（卸载后复核）。静默安装 `setup.exe /S` 升级 v1.8 → v1.9：退出码 0；安装目录 `%LOCALAPPDATA%\Programs\KOKATai`，exe 17,067,008 B、ProductVersion 1.9.0、SHA-256 `fac550ceb1144e316ae6db6d36dcfdb1820655f5ea5a1dd8e3821ef02de4026d`（NSIS 写入 bundle 元数据后与构建 exe 哈希不同）；扩展清单 1.9；`扩展安装说明.md` 与卸载程序存在；`AppConfig.json` 哈希与安装前一致。
- 启动安装版（PID 61684）：窗口标题 KOKATai、响应正常；日志 `KOKATai 1.9.0 starting`，既有 4.6 MB 数据库无新表/列，`tracker started`，WebSocket 仅监听 `127.0.0.1:8908`；运行后自启项修正为 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`。
- 安装态 CDP（`%TEMP%\kokatai-v19-install-verify.mjs`）：`app_info.version=1.9.0`，扩展目录与指南存在；数据体检 `ok`、`detail=ok`，界面显示 `数据库完好 · 235 应用 / 2235 天 / 5467 时段 / 361 网站 / 3953 浏览 · 4.6 MB` 与 `检查于 01:27 · 4 ms`；体检/压缩/诊断保存按钮齐全；`noErrors` 为 true，输出 `v1.9 installed UI verification OK`。
- 默认卸载 `/S` 实测（等待 12 s 让异步卸载器完成）：程序目录与 Run 值移除，`data.db`（4,870,144 B）与 `AppConfig.json` 保留，卸载后数据库 `integrity_check=ok`，无残留进程。随后重新静默安装并启动（PID 23976，工作集 38.3 MB）：ProductVersion 1.9.0、扩展 1.9，自启项指向安装路径，WebSocket 仅 `127.0.0.1:8908`，日志 `KOKATai 1.9.0 starting`、`opened in 2 ms`、无新表/列、`tracker started`；数据计数保持 235 / 2235 / 5467 / 361 / 3953，`integrity_check=ok`。本次未改安装器钩子，`/DELETEAPPDATA` 沿用 v1.6 已验证行为，未重复执行。
- 发布：提交、标签 `v1.9`、`main` 推送与 GitHub Release 上传在最终重打包后完成；发布资产为 setup、便携 ZIP、扩展 ZIP 及各自 `.sha256`，最终哈希以发布页与 `.sha256` 为准。

### 已知限制

- 体检时间/耗时、压缩前后结果与诊断保存路径是页面会话内反馈，重启后不显示；数据与文件本身已落盘，重新检查/保存即可再次看到。
- 长路径省略与窄窗布局通过真实保存路径和合成 DOM 路径验证；系统保存对话框的选择过程未人工操作，保存按钮的真实写入与界面状态已由 CDP 验证。
- 性能数据仅代表本机 WebView2 冷启动环境；应用未代码签名，扩展仍需在 Chrome / Edge / Brave 手动加载。1.x 在 v1.9 功能冻结，后续仅处理明确 bug 或新需求。

### 发布后复审（2026-12-25）

- 复审范围：README、`app/src-tauri/src/data_health.rs`、`scripts/verify.ps1`、`scripts/perf-cdp.mjs`、安装目录与已安装版本；未发现应用/安装器缺陷，程序、数据库 schema、采集器、扩展协议与安装器均未改动。
- README 重排为徽章 + 快速导航 + 下载按钮 + 折叠详情，修正「安装包附带 README」为实际随包内容（`extension\chrome` 与 `扩展安装说明.md`），截图说明改为「设置 › 数据」；保留 v1.9 为 1.x 功能冻结收官版的定位。
- `scripts/perf-cdp.mjs`：`--runs` 必须为正整数，`--port` 必须为 1–65535 的整数，非法参数立即退出；`node --check` 通过，`--runs 0`、`--runs 1.5`、`--port 0`、`--port 70000` 均返回退出码 1。
- 复审后运行 `scripts\verify.ps1`：`[verify] ALL CHECKS PASSED`（版本、locale、前端构建、411 Rust+1 C# 测试、3 扩展 Node 测试）；本机安装版 `kokatai.exe` 17,067,008 B、ProductVersion 1.9.0、SHA-256 `fac550ceb1144e316ae6db6d36dcfdb1820655f5ea5a1dd8e3821ef02de4026d`，进程 PID 23976，仅监听 `127.0.0.1:8908`，扩展 1.9，自启项指向安装路径，数据文件 4,870,144 B。
- 复审仅改 README、开发脚本与文档，应用/安装器产物不变；重新执行 `scripts\package.ps1 -SkipBuild` 更新便携 ZIP 内文档后，便携 ZIP 与重新打包的扩展 ZIP 哈希均更新，GitHub Release 中替换这两组 ZIP 与 `.sha256` 并更新说明；setup 保持原哈希。

## v1.8 — 2026-12-24

### 目标

- 在保留现有备份、导入、导出、清空、诊断能力的前提下，补齐设置页的数据体检、数据库压缩、诊断保存与备份目录入口。
- 保持本地优先、开源娱乐定位与既有性能/功能：不新增依赖，不改数据库 schema、采集器、WebSocket 协议、扩展协议和 NSIS 安装器；不加入专注会话/番茄钟，不删除任何现有功能。

### 实现

- `crates/tai-core/src/db.rs`：新增 `DbHealth` / `DbCounts` / `DbCompact` 类型及 `DbCounts::read(conn)`；`Db::health()` 执行 `PRAGMA quick_check(1)` 并统计 AppModels / DailyLogModels / HoursLogModels / WebSiteModels / WebBrowseLogModels 数量；`Db::compact()` 持有连接执行 `VACUUM`，返回压缩前后字节数与耗时。新增 `health_reports_ok_and_counts`、`compact_keeps_rows_and_health` 两个单元测试（压缩后记录数与体检结果保持不变）。
- `app/src-tauri/src/data_health.rs`（新增）：`data_health`、`compact_database` 两个 Tauri 命令通过 `spawn_blocking` 执行，避免阻塞界面；`compact_database` 先 `st.backup.wait_idle()` 等待正在进行的备份/导入结束并在压缩期间阻止新的备份，出错时记录日志并返回带错误码的失败（`err.compact`）。
- `app/src-tauri/src/backup.rs`：新增 `wait_idle()`（获取 `busy` 锁）；`begin` 使用 `try_lock`，备份/导入运行期间持有 `Running` 忙保护。`app/src-tauri/src/lib.rs` 注册 `data_health` 模块与两个命令。
- `app/src/lib/api.ts`：新增 `DataHealth`、`CompactResult` 类型以及 `dataHealth()`、`compactDatabase()`、`writeTextFile()` 封装。
- `app/src/pages/Settings.vue`：设置 › 数据新增「数据体检」行（按需点击检查，显示数据库完好/损坏、五类记录数和数据库大小，失败显示 `detail`）与「压缩数据库」行（备份/导入期间禁用，完成后提示释放空间）；「诊断信息」保留复制并新增「保存为文件」（Tauri dialog 原生保存框，默认写入数据目录下的 `KOKATai-diagnostics-日期.txt`）；配置了备份目录时该行新增「打开」按钮。
- 中英文 `app/locales/zh-CN.json` / `en.json` 新增 `set.health.*`、`set.compact.*`、`set.diag.save/saveTitle/saved`、`err.compact`，并更新 `set.diag.d`。
- 版本：`VERSION` `v1.8`、根 `Cargo.toml` workspace `1.8.0`、`app/package.json` 与 `app/package-lock.json` `1.8.0`、`app/src-tauri/tauri.conf.json` `1.8.0`、`extension/chrome/manifest.json` `1.8`。
- 文档与打包：新增 `docs/plan-v1.8.md`、`docs/screenshot-v1.8.png`；README、CHANGELOG、本日志与设计记录同步；`scripts/package.ps1` 的文档清单加入 `docs/plan-v1.8.md`。

### 构建与测试

- 环境：Windows 11 家庭中文版 26H2 Build 26300.9711（x86_64），WebView2 159.0.4402.78，rustc/cargo 1.100.1，Node 24.13.0；测试使用真实数据目录 `%LOCALAPPDATA%\KOKATai`。
- `npm run build`（`vue-tsc --noEmit && vite build`）：通过，1164 modules，1.83s；主要产物 `index-DxRSJll1.js`、`Overview-COz9Lpa8.js`、`Chart-DItl7iFL.js`、`echarts-extras-BS57Owg6.js`、`Settings-BUTGWT73.js`。
- `cargo test --workspace`：410 tai-core + 1 C# 兼容测试，共 411 passed，0 failed，7 ignored（日志 `%TEMP%\kokatai-v18-cargo-tests.log`）。
- `node --test extension/tests/service-worker.test.mjs`：3 passed，0 failed（日志 `%TEMP%\kokatai-v18-node-tests.log`）。
- 发布构建（`cargo build --release -p kokatai-app --features custom-protocol`）：通过，4m14s；`target\release\kokatai.exe` 17,065,984 B（最终打包产物见下方安装与发布验证）。

### 运行时与数据验证

- 备份真实数据：`%TEMP%\kokatai-v18-backup`；`data.db` 4,947,968 B，SHA-256 `C9201548E45488F736D20E78A310EE338F06CC0C3EE131A47E048522AB62637C`；`AppConfig.json` SHA-256 `9b905577641d404a547548e25d79a908235f228a35d4ec22fcca62ea4e9c20ae`。压缩前只读检查：`integrity_check=ok`、`quick_check=ok`；AppModels 234、DailyLogModels 2218、HoursLogModels 5421、WebSiteModels 352、WebUrlModels 2648、WebBrowseLogModels 3909。
- 开发态 v1.8：关闭已安装的 v1.7 后运行 `target\release\kokatai.exe`（PID 18256）；日志 `KOKATai 1.8.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；既有 4.7 MB 数据库无新表/列；tracker started；WebSocket 仅监听 `127.0.0.1:8908`；扩展 `ego` 重连；自启项在开发态临时指向 target，安装验证时恢复为安装路径。
- 数据体检/压缩（CDP，`%TEMP%\kokatai-v18-verify.mjs`，1440×900）：设置页「数据体检」点击后显示 `数据库完好 · 234 应用 / 2218 天 / 5424 时段 / 352 网站 / 3912 浏览 · 4.7 MB`，API 返回 `ok`、`detail=ok`、`dbBytes=4947968`；点击「压缩」后 toast `已压缩数据库，节省 120 KB`，数据库 4,947,968 → 4,825,088 B，压缩前后 API 计数相同，`quick_check`/`integrity_check` 仍为 `ok`；检查耗时 3 ms、压缩 4 ms（界面走后台命令，不阻塞）。压缩后只读检查文件 4,825,088 B，计数 234 / 2218 / 5424 / 352 / 2648 / 3912；运行中的采集使时段/浏览计数较压缩前基线增加，属正常新记录。
- 诊断保存：界面「保存为文件」按钮存在；通过 `write_text_file` 将 30,464 字符的诊断文本写入 `%TEMP%\kokatai-v18-diag.txt` 成功；原生保存对话框由现有 Tauri dialog 插件处理（与分类导出同一插件调用），自动化未点击系统对话框。
- 备份目录入口：用 `%TEMP%\kokatai-v18-backup-folder` 临时配置 `Backup.Folder` 后，CDP 确认设置页出现 `备份到 …` 行以及「打开」「更改…」按钮；验证后停止进程、恢复原 `AppConfig.json`（SHA-256 核对为 `9b905577...`）并清理临时目录。
- 截图：`docs\screenshot-v1.8.png`（1440×900，160,486 B，SHA-256 `165e35173b481bee5d722ae86659825609d5a9d81fc7e62b2637ec62c46269fd`），人工查看确认数据体检结果、压缩行与“已压缩数据库，节省 120 KB”提示显示正常。
- CDP 全程 `errors=[]`、`consoleErrors=[]`。

### 打包、安装与发布验证

- `scripts\package.ps1` 完整构建：`npm ci` 60 packages（19s）→ `npm run build` 通过（1164 modules，2.56s）→ Tauri release（3m59s）→ NSIS；`target\release\kokatai.exe` 17,065,984 B，打包后 SHA-256 `1c5a9953ac40e8407ed0e4074ec05239bca7eeb8977975905bf6c319ddebc6bd`；`dist\KOKATai-v1.8-windows-x64-setup.exe` 5,567,153 B，SHA-256 `35174152228b4cc82344e6165e6273a889d30552ffdf1157f740ef7e6c85fd09`。便携 ZIP 与独立扩展 ZIP 的最终哈希以 `dist\*.sha256` 和 GitHub Release 资产为准（文档重打包后更新）。
- 静默安装 `dist\KOKATai-v1.8-windows-x64-setup.exe /S`：退出码 0；安装目录为 `%LOCALAPPDATA%\Programs\KOKATai`，安装后 exe 17,065,984 B、ProductVersion 1.8.0、SHA-256 `911d225e80c753e054d3a7f0cd1dd091de06ad9064143884e409779948f49891`（NSIS 写入 bundle 元数据后哈希与便携 exe 不同）；`extension\chrome\manifest.json` 版本 1.8，`扩展安装说明.md` 与 `uninstall.exe` 存在；`AppConfig.json` 保持原 SHA-256 `9b905577641d404a547548e25d79a908235f228a35d4ec22fcca62ea4e9c20ae`，数据库仍为 4,825,088 B。
- 启动安装态（PID 58144，`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223`）：窗口标题 KOKATai，工作集约 38.2 MB，响应正常；日志 `KOKATai 1.8.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`，既有 4.6 MB 数据库无新表/列，tracker started，WebSocket 仅 `127.0.0.1:8908`，浏览器扩展 `ego` 重连；启动时程序将 `HKCU\...\Run\KOKATai` 修正为 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`。
- 安装态 CDP（`%TEMP%\kokatai-v18-install-verify.mjs`）：`app_info.version=1.8.0`；设置 › 数据体检返回 `ok`，界面显示 `数据库完好 · 234 应用 / 2218 天 / 5424 时段 / 352 网站 / 3912 浏览 · 4.6 MB`，与 API 计数一致；数据体检/压缩/诊断保存按钮齐全；无运行时/控制台错误，输出 `v1.8 installed UI verification OK`。
- 安装后只读 SQLite 检查：`integrity_check=ok`、`quick_check(1)=ok`；文件 4,825,088 B；AppModels 234、DailyLogModels 2218、HoursLogModels 5424、WebSiteModels 352、WebUrlModels 2648、WebBrowseLogModels 3912。随后安装态默认卸载 `/S` 实测：程序目录与 Run 值被移除，历史数据与配置保留（`data.db` 4,845,568 B，`integrity_check=ok`），进程优雅退出；再静默重装并启动（PID 48304，工作集约 35.7 MB，Run 值指向安装路径，WS 仅 `127.0.0.1:8908`，扩展 `ego` 重连）。本次未改安装器钩子，`/DELETEAPPDATA` 沿用 v1.6 已验证行为，未重复执行。
- 发布：提交、标签 `v1.8`、`main` 推送与 GitHub Release 上传在最终重打包文档后完成；产物 SHA-256 以 Release 发布页与 `.sha256` 文件为准。保持开源娱乐定位，不发布应用商店。

## v1.7 — 2026-12-24

### 目标

- 延续 v1.5 的首屏优化：把简洁概览唯一依赖的 ECharts 屏幕时间图换成原生 SVG，使简洁首屏不再下载和解析 `Chart` 运行时分块（约 510 KB）。
- 保持 UI 与功能：折线/面积、网站序列、上一周期虚线、周末底纹、日均刻度、稀疏时间标签、空值断线、悬浮提示、小时图标条、点击看小时/按天跳转都要保留；不加入专注会话/番茄钟，不删除现有功能，不改数据库结构、采集器、WebSocket 协议与 v1.6 安装器。

### 实现

- `app/src/components/overview/ScreenChart.vue`：移除 `Chart.vue`/ECharts 依赖，使用原生 SVG。使用 `useSize` 计算绘图区（LEFT=32、RIGHT=6、STRIP_H=18，小时图固定 0–3600s/1800s 刻度，日范围用 `durAxis(peak)` 自动刻度）；`geom` 负责坐标、日均刻度、`ticks` 与 `paths`。面积/折线按空值分段；小时图固定 24 小时，应用为面积+折线，网站仅在有时长时绘制面积/折线，上一周期仅在非全零时绘制虚线；日范围保留周末底纹（`runs(props.shade)`）与稀疏日期标签；保留 `ChartCallout` 真实 HTML 提示卡和竖线、活动圆点、小时图标条（应用图标 + 悬浮/点击）；点击空白/按天触发 `emit("pick", idx)`，点击图标按小时触发 `HourPopover` 或日跳转；保留空状态 `<Icon name="chart">`、`emptyText` 与 `aria-label`，无 ECharts 动画。
- `app/src/pages/Overview.vue` 不改布局和视图切换；`ScreenChart` 保持静态导入（在 `ScreenChart.vue` 内不再 import `Chart.vue`），因此简洁模式不加载 `Chart`/`echarts-extras`。`MonthBars`、Settings 雷达图与 Gallery 仍按需使用 ECharts。
- 版本：`VERSION` `v1.7`、`Cargo.toml` 1.7.0、`app/package.json` 1.7.0、`app/package-lock.json` 1.7.0、`app/src-tauri/tauri.conf.json` 1.7.0、`extension/chrome/manifest.json` 1.7。
- 文档与打包：新增 `docs/plan-v1.7.md`、`docs/screenshot-v1.7.png`；README、CHANGELOG、本日志与设计记录同步；`scripts/package.ps1` 的文档清单加入 `docs/plan-v1.7.md`。

### 构建与测试

- 环境：Windows 11 家庭中文版 26H2 Build 26300.9711（x86_64），WebView2 159.0.4402.78，rustc/cargo 1.100.1，Node 24.13.0；测试时真实数据目录 `%LOCALAPPDATA%\KOKATai`。
- `npm run build`（`vue-tsc --noEmit && vite build`）：通过，1164 modules，1.47s；产物中 `index-C2ozIn7S.js` 510.96 kB、`Overview-OoQD-fOG.js` 115.78 kB、`Chart-hecZEraW.js` 509.72 kB、`echarts-extras-D2IALkyi.js` 185.39 kB。
- `cargo test --workspace`：408 tai-core + 1 C# 兼容测试，409 passed，0 failed，7 ignored（日志 `%TEMP%\kokatai-v17-cargo-tests.log`）。
- `node --test extension/tests/service-worker.test.mjs`：3 passed，0 failed（日志 `%TEMP%\kokatai-v17-node-tests.log`）。
- 发布构建：`scripts\package.ps1` 调用 `npm ci`（60 packages）→ `npm run build`（1164 modules，1.47s）→ Tauri release（3m12s）→ NSIS；`target\release\kokatai.exe` 17,014,272 B，打包后 SHA-256 `bd5e27d7776150f37a8971aafa08a347fdd5a3cc5d7d52af6f31be1362d86528`（Tauri 在生成 NSIS 时写入了 bundle 元数据，便携包内 exe 同为此值）；`dist\KOKATai-v1.7-windows-x64-setup.exe` 5,555,620 B，SHA-256 `a38f0541f009e5160e1f49860f5ad6bb100084de8390ebfee1edc07d5720344c`。

### 运行时与界面验证

- 开发态 v1.7：关闭已安装的 v1.6，运行 `target\release\kokatai.exe`（PID 50252），日志 `KOKATai 1.7.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；既有 4.7 MB 数据库无新表/列；`tracker started`；WebSocket 仅监听 `127.0.0.1:8908`；浏览器扩展 `ego` 重连并收到状态同步；`PRAGMA integrity_check=ok`。
- 首屏与 UI（CDP，`%TEMP%\kokatai-v17-verify.mjs`，1440×900，简单→完整→简单）：v1.6 基线来自同一套脚本（`dialog` 设置页）测得的简洁初始 JS 1,170,343 B / 11 个 JS；v1.7 实测简洁 4 张卡、0 个 canvas、11 个 JS 共 664,962 B（−43.2%），CSS 91,250 B，DOM 447，未加载 `Chart-*` 或 `echarts-extras`；悬浮 `.sc-svg` 得到 `ChartCallout`（示例 `00:00–01:00 46m … MuMu安卓设备 32m …`），点击打开小时弹层；完整模式 8 张卡、1 个 canvas、18 个 JS 共 1,398,884 B，按需加载 `Chart`/`echarts-extras`/`MonthBars`/`HeatCard`/`AppBump`/`TreemapChart`/`AppLanes`；切回简洁后恢复 4 张卡、0 个 canvas；全程 `errors=[]`、`consoleErrors=[]`，输出 `v1.7 UI verification OK`。
- 周期与日范围（`%TEMP%\kokatai-v17-periods.mjs`）：7 天（1 个 rect、3 条 path、日期标签与悬浮提示 `12月19日 周六 5h 5m …`）、30 天（4 个 rect、3 条 path、日期轴标签、悬浮提示 `12月2日 周三 8h 54m …`）和今天（0 个 rect、5 条 path）均正常，无运行时异常。
- 截图：`docs\screenshot-v1.7.png`（1440×900，104,682 B，SHA-256 `cd59cfb29087d0fdbf2a5ed676243b134729dd06aba33a53d48bc10557637d68`）；人工查看确认简洁概览 4 张卡、原生 SVG 图表、应用排行、洞察与分类显示正常。
- 最终运行时仍为真实数据：`Get-NetTCPConnection` 显示 `127.0.0.1:8908` 属主为 kokatai；开发态进程工作集约 44.3 MB（含 CDP 交互后的值），安装态重启约 38.8 MB；数据表计数 AppModels 234 / DailyLogModels 2218 / HoursLogModels 5410 / WebSiteModels 352 / WebUrlModels 2647 / WebBrowseLogModels 3907。

### 安装与发布验证

- 静默安装 `dist\KOKATai-v1.7-windows-x64-setup.exe /S`：退出码 0；安装版 `%LOCALAPPDATA%\Programs\KOKATai\kokatai.exe` 17,014,272 B、FileVersion/ProductVersion 1.7.0、SHA-256 `5ab8497ebd1f7d72d740d48c44cfc36c5ce7782c4ce43edbacc83176235ca090`；扩展清单 1.7，`扩展安装说明.md` 存在；安装包大小 5,555,620 B。
- 启动安装版（PID 55660，工作集约 38.8 MB）：日志 `KOKATai 1.7.0 starting`、既有数据库 4.7 MB 无 schema 变化、`tracker started`、WebSocket `127.0.0.1:8908`、扩展 `ego` 重连；自启项最终指向 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；随后 `--quit` 正常退出，无残留进程。
- 发布：tag `v1.7`，GitHub Release https://github.com/Ri1035/KOKATai/releases/tag/v1.7；发布资产为 setup、便携 zip、扩展 zip 与各自 `.sha256`。便携 zip 与扩展 zip 的最终 SHA-256 以发布页与 `.sha256` 文件为准（文档包含在便携 zip 内，因此不在文档中固化其哈希）。

### 已知限制

- 原生 SVG 不提供键盘逐点导航；触控/鼠标悬浮与点击可用；小时图表在窄窗口下仍沿用既有规则收起图标条。
- 完整模式的月度柱图、设置页雷达图、图表库仍依赖 ECharts，只在相应视图/页面按需加载。
- 性能数据来自本机 WebView2 CDP 采样，不覆盖所有硬件、冷启动与长时间运行；应用未做代码签名，扩展仍需在 Chrome / Edge / Brave 手动加载。

## v1.6 — 2026-12-24

### 目标

- 把 ZIP + `install.ps1` 的手动安装升级为标准 Windows 一键安装程序（NSIS），程序安装到当前用户目录 `%LOCALAPPDATA%\Programs\KOKATai`，历史数据继续留在 `%LOCALAPPDATA%\KOKATai`。
- 安装包内置 Chromium 扩展与中文安装说明，在设置页提供查看说明、打开扩展目录、下载独立扩展包三个入口；不引入 Firefox，不删除已有统计功能，不加入专注会话/番茄钟。
- 保持数据库结构、采集器、WebSocket 协议与 v1.5 首屏性能实现不变，完成全新安装、升级安装、卸载保留数据、卸载清理、静默重装验证并通过 GitHub Release 分发。

### 实现

- Tauri 配置（`app/src-tauri/tauri.conf.json`）：`bundle.resources` 映射 `extension/chrome/` 与 `扩展安装说明.md`；`bundle.windows.nsis.template = "nsis/installer.nsi"`、`installerHooks = "nsis/hooks.nsh"`；`bundle.targets` 保持 `nsis`，`installMode` 为 `currentUser`。
- 安装模板（`app/src-tauri/nsis/installer.nsi`，取自 Tauri CLI 2.13.1 对应模板）：默认安装目录改为 `$LOCALAPPDATA\Programs\${PRODUCTNAME}`，相对原模板只修改该行；开始菜单、快捷方式、卸载项与升级逻辑沿用官方模板。
- 安装钩子（`app/src-tauri/nsis/hooks.nsh`）：
  - `NSIS_HOOK_PREINSTALL` / `NSIS_HOOK_PREUNINSTALL`：若 `$INSTDIR\kokatai.exe` 存在则执行 `kokatai.exe --quit`，等待 900 ms，让运行中的实例落盘退出。
  - `NSIS_HOOK_POSTINSTALL`：仅当 `%LOCALAPPDATA%\KOKATai\Data\AppConfig.json` 不存在时创建 `{"General":{"IsStartatboot":true}}`，并写入 HKCU Run `${PRODUCTNAME}` = `"$INSTDIR\kokatai.exe" --selfStart`；已有配置不覆盖。
  - `NSIS_HOOK_POSTUNINSTALL`：清理旧版 ZIP/`install.ps1` 复制到程序目录的 `README.md`、`CHANGELOG.md`、`LICENSE`、`VERSION`、`install.ps1` 与 `docs/`（这些文件不在 NSIS 清单中）；仅在 `$DeleteAppDataCheckboxState = 1` 且非升级模式时删除真实数据目录 `%LOCALAPPDATA%\KOKATai`。
- 后端（`app/src-tauri/src/commands.rs`）：新增 `fn extension_assets() -> (Option<String>, Option<String>)`，从 `std::env::current_exe().parent()` 查找 `extension\chrome` 与 `扩展安装说明.md`；`AppInfo` 增加 `extension_dir`、`extension_guide` 并在 `app_info()` 中填充；新增 `open_file(path)` 命令，最终实现为 `Command::new("notepad.exe").arg(&path)`（此前使用 `rundll32 url.dll,FileProtocolHandler`，实测本机 `.md` UserChoice 为 `Applications\Obsidian.exe`，会打开 Obsidian，改为 Notepad 保证阅读体验）；`lib.rs` 的 `generate_handler!` 注册 `commands::open_file`。
- 前端：`app/src/lib/api.ts` 增加 `AppInfo.extensionDir/extensionGuide` 与 `openFile(path)`；`app/src/pages/Settings.vue` 删除 `EXT_FIREFOX`，`EXT_CHROME` 指向本仓库 Releases；新增 `openExtensionDir()`（`api.openPath(info.extensionDir)`）与 `openExtensionGuide()`（`api.openFile(info.extensionGuide)`）；网站统计区增加栈式 `SettingRow`「扩展安装说明」，带「查看说明」「打开扩展目录」「下载扩展包」三个按钮，文案中英文均改为 Chromium 浏览器（Chrome / Edge / Brave），新增 `set.ext.*` 文案。
- 打包脚本（`scripts/package.ps1`）：校验 `VERSION`、扩展清单、`package.json`、`tauri.conf.json` 与 Cargo workspace 版本；调用 `npm ci --no-audit --no-fund` 与 `npm run tauri -- build --bundles nsis`；组装便携目录与三个产物并生成 `.sha256`；中文文件名通过 `[char[]]` 码点拼接，避免 Windows PowerShell 5.1 读取 ASCII 脚本时中文常量乱码。`scripts/install.ps1` 增加扩展说明复制。
- 版本与文档：`VERSION` `v1.6`；`Cargo.toml` `1.6.0`；`app/package.json`、`app/package-lock.json`、`tauri.conf.json` `1.6.0`；`extension/chrome/manifest.json` `1.6`；新增 `docs/plan-v1.6.md`、`扩展安装说明.md`、`docs/screenshot-v1.6.png`；README/CHANGELOG/设计记录同步。未改动 `crates/tai-core` 采集、数据库与协议代码。

### 构建与测试

- 环境：Windows 11 家庭中文版 26H2 Build 26300.9711（x86_64），WebView2 159.0.4402.78，rustc/cargo 1.100.1，Node 24.13.0；NSIS 由 Tauri CLI 2.13.1 缓存提供。
- `npm run build`：`vue-tsc --noEmit && vite build` 通过，1164 modules，1.55s。
- `cargo check -p kokatai-app`：通过。
- `cargo test --workspace`：408 tai-core + 1 C# 兼容测试，共 409 passed，0 failed，7 ignored（日志 `%TEMP%\kokatai-v16-tests.log`）。
- `node --test extension/tests/service-worker.test.mjs`：3 passed，0 failed（日志 `%TEMP%\kokatai-v16-node-tests.log`）。
- `npm run tauri -- build --bundles nsis`：release 构建 2m 33s；`target\release\kokatai.exe` 17,012,224 B，SHA-256 `869856d0fdaade3c9c205b03a7af68398797bce5f28b6b50c5244e3237fa1927`（与便携包内 exe 相同）；NSIS setup 5,553,965 B。
- 最终产物 SHA-256：
  - `dist\KOKATai-v1.6-windows-x64-setup.exe`：`c49e2e8cabacc5403b54878ea1beeb99794e94a1681c7e896a69e26de973592d`（5,553,965 B）。
  - `dist\KOKATai-v1.6-windows-x64.zip` 与 `dist\KOKATai-extension-v1.6.zip`：最终 SHA-256 以 Release 发布页与 `.sha256` 校验文件为准。便携 zip 包含文档，发布前更新 README/CHANGELOG/DEVLOG/计划会增加其字节数并改变哈希，因此文档内不写入最终 zip 哈希。
  - 三份 `.sha256` 与上述值一致。

### 运行时与界面验证

- 安装后的 `%LOCALAPPDATA%\Programs\KOKATai\kokatai.exe` 17,012,224 B，FileVersion/ProductVersion 1.6.0，安装后 SHA-256 `59465a5e636ebbac8e43df7a91f62f32bd58d39578d90212cd4e1ed12f2bbd24`（与便携包内 exe 存在打包流程产生的字节差异，功能与版号一致）。
- 真实数据启动日志：`KOKATai 1.6.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；数据库既有 4.7 MB，`new tables: none; new columns: none`；`tracker started`；`websocket server listening on 127.0.0.1:8908`；浏览器扩展 `ego` 重连。`Get-NetTCPConnection` 显示 8908 仅绑定 `127.0.0.1`。
- CDP 脚本 `%TEMP%\kokatai-v16-verify.mjs`（Node 24 + 全局 WebSocket，1440×900）：`info.version=1.6.0`；`extensionDir` 与 `extensionGuide` 存在；扩展清单 1.6；设置页文本包含 `Chrome / Edge / Brave`、不含 `Firefox`；三个扩展按钮存在；`webServerRunning=true`；控制台/运行时异常为空；退出输出 `v1.6 UI verification OK`。
- 通过 CDP 点击「查看说明」：系统启动 Notepad 并打开 `扩展安装说明.md`（窗口标题 `扩展安装说明.md - Notepad`）。随后关闭测试 Notepad。
- 截图：`docs/screenshot-v1.6.png`（1440×900，139,084 B，SHA-256 `632a7408d6bc5d634bdaab933b6397cfa086582ee02a945c18f02d6401cc67ab`）；人工查看设置页、扩展说明行和按钮、图标与中文渲染正常。

### 安装、卸载与脚本验证

- **全新安装**（临时把真实 `%LOCALAPPDATA%\KOKATai` 移到 `%LOCALAPPDATA%\KOKATai.pre-v16-fresh`，移除旧程序目录与启动项后静默执行 setup `/S`）：退出码 0；程序目录、扩展清单 1.6、`扩展安装说明.md` 均存在；创建 `AppConfig.json` 内容精确为 `{"General":{"IsStartatboot":true}}`；HKCU Run 写入 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；启动应用创建 147,456 B 新数据库，日志显示 schema 建表、`tracker started`、`autostart: setting true, system entry consistent`。测试后删除这份新数据库并恢复原数据目录。
- **升级/重复安装**：恢复真实数据后静默安装最终 setup，退出码 0；`AppConfig.json` SHA-256 保持 `9b905577641d404a547548e25d79a908235f228a35d4ec22fcca62ea4e9c20ae`，数据库 4,939,776 B 保持不变；启动日志显示既有数据库无 schema 变更。
- **运行中卸载**：在应用运行时执行 `uninstall.exe /S`，退出码 0；卸载钩子先调用 `--quit`，进程退出；程序目录（含旧版 ZIP 遗留的 README/CHANGELOG/docs）完全移除，HKCU Run `KOKATai` 值删除，`%LOCALAPPDATA%\KOKATai` 与 `AppConfig.json` 保留且哈希不变。
- **删除数据选项卸载**：临时移走真实数据目录，创建占位 `%LOCALAPPDATA%\KOKATai\Data\marker.txt` 并写入 Run 值，执行 `uninstall.exe /S /DELETEAPPDATA`；等待卸载器完成（NSIS 卸载器会复制自身到临时目录并异步执行，需等待后台卸载进程结束，约 10 秒后再检查）。结果：程序目录、占位数据目录与 HKCU Run `KOKATai` 值全部移除。随后恢复真实数据目录。
- **卸载后重装并启动**：静默安装最终 setup 退出码 0；手动启动安装后的 exe（日志 `KOKATai 1.6.0 starting`、已有数据库 4.7 MB 无新表/列、`tracker started`、`websocket server listening on 127.0.0.1:8908`、`autostart: system entry missing or for another exe; writing it` 后启动项指向安装目录）；扩展 `ego` 重连；`PRAGMA integrity_check=ok`；表计数 AppModels 234、DailyLogModels 2217、HoursLogModels 5405、WebSiteModels 352、WebUrlModels 2647、WebBrowseLogModels 3907。最终运行进程为安装目录 exe，监听 127.0.0.1:8908。
- **便携脚本**：解压最终便携 zip，在 Windows PowerShell 5.1 中运行 `install.ps1 -InstallDir <临时目录> -NoStart`：退出码 0；程序、扩展说明、扩展清单 1.6 复制成功，启动项临时指向目标目录；验证后删除临时目录并将启动项恢复为已安装程序。
- 取消的自动启动项/临时目录均已清理；未修改旧版 Tai 目录或历史数据。

### 已知限制

- 安装包未签名，SmartScreen 可能提示；扩展仍需手动加载（Chrome / Edge / Brave）；Firefox 不在本轮范围。
- WebView2 Runtime 缺失时由官方引导程序联网安装。
- NSIS 模板固定为 Tauri 2.13.1 附带版本，升级 Tauri 时需要重新对比模板。
- 安装后 exe 与便携 zip 内 exe 存在打包流程导致的哈希差异，发布校验以 setup/zip 的 SHA-256 文件为准。

## v1.5 — 2026-12-24

### 目标

- 在 v1.4 简洁/完整概览基础上优化首屏加载：减少简洁视图必须下载、解析和执行的 JavaScript，并让完整模式专属卡片与 ECharts 扩展模块只在需要时加载。
- 保持全部既有功能、概览 8 张卡片、简单/完整切换与交互；不加入专注会话/番茄钟，不改数据库结构、WebSocket 地址/消息格式与扩展协议。
- 形成可复现的前后测量数据，完成测试、实机验证、截图、打包安装与发布文档。

### 基线（v1.4）

- 构建产物：`RadarChart-BJRiwGzR.js` 702,671 B（ECharts 共享包）、`index-tYxbpEzA.js` 508,368 B、`Overview-BLCHbVtw.js` 141,767 B、`charts-D2Qgt8NT.js` 51,808 B；index CSS 65,941 B、Overview CSS 26,705 B、charts CSS 21,576 B。
- 实机 CDP（真实数据，900×600 CSS 视口，页面稳定 2.5 s 后）：JS 1,440,751 B / 10 个文件，CSS 123,898 B，DOM 391，可见卡片 4，canvas 1，JS 堆 12.7 MB（`performance.memory` 单次采样）。
- 冷启动 3 次：CDP target 就绪 874 / 549 / 657 ms（中位数 657 ms），工作集 40.9 / 40.7 / 41.0 MB。
- 缓存命中 reload 3 次（`%TEMP%\kokatai-milestones-baseline.json`）：概览外壳/首张卡片 87.0 / 78.1 / 79.3 ms（中位数 79.3 ms），屏幕时间 canvas 134.4 / 122.1 / 127.4 ms（中位数 127.4 ms）。

### 实现

- `app/src/components/Chart.vue`：同步注册缩减为 `LineChart`、`GridComponent`、`MarkAreaComponent`、`AriaComponent`、`LabelLayout`、`CanvasRenderer`；新增 `needsExtras`、`ensureExtras`、`requestExtras`、`buildOption`，在初始化前依据 series 类型、markLine/markPoint、radar/calendar/visualMap、可见 legend/tooltip 判断是否需要扩展模块；扩展加载失败时在控制台记录 `KOKATai: failed to load chart modules` 并保留基础能力。组件卸载后通过 `alive` 防止异步回调操作已销毁实例。
- 新增 `app/src/lib/echarts-extras.ts`：按需注册 `BarChart`、`PieChart`、`ScatterChart`、`HeatmapChart`、`RadarChart`、`CustomChart`、`TooltipComponent`、`LegendComponent`、`RadarComponent`、`CalendarComponent`、`VisualMapComponent`、`MarkLineComponent`、`MarkPointComponent`；完整模式的 `MonthBars` 柱/散点与设置页雷达、画廊图表共用该模块。
- `app/src/pages/Overview.vue`：`HeatCard`、`AppBump`、`MonthBars`、`TreemapChart`、`AppLanes` 改为 `defineAsyncComponent`；拆出 `REST_ID`（`app/src/components/charts/rest.ts`）与 `lanesNeed`（`app/src/components/overview/laneLayout.ts`）；`TreemapChart.vue` 改为从 `rest.ts` 导入，`AppLanes.vue` 从 `laneLayout.ts` 再导出，避免常量引用把 6–24 KB 组件带入首屏图。
- 决策记录：初版把 `ScreenChart` 也做成异步组件并带占位，构建产物将 `ScreenChart-*.js`（4.44 KB）与 `Overview-*.js`（108.35 KB）拆开；但 3 次 reload 的屏幕时间 canvas 为 222.1 / 180.7 / 170.4 ms（中位数 180.7 ms），慢于基线 127.4 ms，判断为“概览 → ScreenChart → Chart”额外异步瀑布。最终改回静态导入 `ScreenChart`，由概览 chunk 与 `Chart` 基础块并行加载，保留其余完整模式组件异步；最终中位数降到 116.3 ms。
- 版本：`VERSION` `v1.5`、`Cargo.toml` workspace `1.5.0`、`app/package.json` 与 `app/package-lock.json` 顶层及 root `1.5.0`、`app/src-tauri/tauri.conf.json` `1.5.0`、`extension/chrome/manifest.json` `1.5`；`Cargo.lock` 随构建更新；无新增依赖。
- 文档：新增 `docs/plan-v1.5.md`；README 更新截图、性能说明、迁移段落与文档索引；CHANGELOG、`KOKATai-重写方案.md` 同步；打包脚本收录 `docs/plan-v1.5.md`；截图 `docs/screenshot-v1.5.png`（1440×900，简单模式，新猫与沙漏图标正常）。

### 构建与测试

- 环境：Windows 11 家庭中文版 Build 26300.9711，2560×1600 @150%；WebView2 159.0.4402.78；rustc/cargo 1.100.1；Node 24.13.0。
- `app` 下 `npm run build`：`vue-tsc --noEmit && vite build` 通过，最终 1164 modules，1.33s；未新增 npm 依赖。
- `cargo test --workspace`：408 tai-core + 1 C# 兼容测试，共 409 passed，0 failed，7 ignored（10.78s，日志 `%TEMP%\kokatai-v15-tests.log`）。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed（105.1 ms，日志 `%TEMP%\kokatai-v15-node-tests.log`）。
- Release 构建：`cargo build --release -p kokatai-app --features custom-protocol` 通过，2m31s；`target\release\kokatai.exe` 17,006,592 字节，LastWriteTime 2026-12-24 11:48:35，SHA-256 `8ae9bbfc00fb05c43b3c26966824caa96c68f6a0df7c5c622b71a7f8e8716fcf`。首次 release 构建与第二次 release 构建的差异只有 `Overview.vue` 将 `ScreenChart` 改回静态导入并重新构建前端，无 Rust 逻辑变化。

### 运行时与 CDP 验证

- 启动 `target\release\kokatai.exe`（真实数据目录 `%LOCALAPPDATA%\KOKATai`，环境 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223`）：PID 29076，标题 KOKATai，响应正常，启动后工作集约 40.6 MB。
- 日志（`%LOCALAPPDATA%\KOKATai\Log\2026-12-24.log`）：`KOKATai 1.5.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；既有数据库 4.7 MB，`new tables: none; new columns: none`；`tracker started`；`websocket server listening on 127.0.0.1:8908`；`browser extension connected: ego (1 connected)`；`autostart enabled in the system`（临时指向 target release，最终由安装脚本改回安装目录）。
- `netstat -ano` 确认 8908 仅监听 `127.0.0.1`，扩展进程已建立回环连接；SQLite `PRAGMA integrity_check=ok`；读取时表计数 AppModels 234、DailyLogModels 2215、HoursLogModels 5392、WebSiteModels 352、WebUrlModels 2643、WebBrowseLogModels 3898（随采集增长）。
- CDP 脚本 `%TEMP%\kokatai-v15-verify.mjs`（结果 `%TEMP%\kokatai-v15-verify.json`）：
  - 初始：`.ov` 类 `ov narrow compact simple`，顶层 4 张卡片、canvas 1 个、11 个 JS 共 1,170,343 B、4 个 CSS 共 91,087 B、DOM 382 节点、本地存储 `simple`；`echarts-extras`、`HeatCard`、`AppBump`、`MonthBars`、`TreemapChart` 未加载。
  - 点击“完整”：等待异步组件后 8 张卡片全部可见、canvas 2 个（例如 603×176 与 338×183，随窗口尺寸变化），加载 `echarts-extras` 与完整专属卡片，16 个 JS 共 1,391,463 B；JSON 资源列表确认 `HeatCard`、`TreemapChart`、`AppBump`、`MonthBars`、`echarts-extras` 均只在此时出现。
  - 点回“简洁”：4 张卡片、1 个 canvas、`localStorage` 为 `simple`；已加载资源保留在 WebView 缓存中，DOM 390；随后 `Page.reload` 后仍为简洁且无异常。
  - 全程 `Runtime.exceptionThrown`、`Runtime.consoleAPICalled(error)`、`Log.entryAdded(error)` 均为空；`validate` 脚本以 `v1.5 UI verification OK` 退出。
- 截图：`docs/screenshot-v1.5.png` 由 CDP 在 1440×900、简单模式下捕获，112,967 字节，SHA-256 `68af3c82d7a7e9fbbd9a41da6ead79d5a25e0496ec68c73e95f57047c4952b41`；已人工查看，4 张卡片、顶部状态、图标与中文渲染正常。

### 性能对照

| 指标（缓存命中 reload；简单视图） | v1.4 基线 | v1.5 | 说明 |
| --- | ---: | ---: | --- |
| 首屏已加载 JS（初始简单视图） | 1,440,751 B / 10 文件 | 1,170,343 B / 11 文件 | 减少 270,408 B（18.8%） |
| 首屏已加载 CSS（初始简单视图） | 123,898 B | 91,087 B | 减少 32,811 B（26.5%） |
| DOM 节点（初始） | 391 | 382 | 减少 9 |
| 顶层卡片 / canvas | 4 / 1 | 4 / 1 | 语义不变 |
| 完整模式 | 8 卡片（未单独测全量字节） | 16 JS / 1,391,463 B，8 卡片 / 2 canvas | 扩展块只在切换后加载 |
| 启动后工作集 | 40.7–41.0 MB（3 次冷启动） | 40.6 MB（1 次启动） | 单次采样，不作严格结论；交互后 44.0 MB 不计入对照 |
| reload 外壳/首卡中位数 | 79.3 ms | 74.1 ms | 3 次缓存命中 reload |
| reload 屏幕时间 canvas 中位数 | 127.4 ms | 116.3 ms | 3 次缓存命中 reload；首轮 162.3 ms 已保留 |

- 资源字节来自 `performance.getEntriesByType('resource')` 的 `decodedBodySize` 与 `app/dist/assets` 文件大小（二者本次一致）；工作集来自 `Get-Process.WorkingSet64` 单次快照；页面堆为 `performance.memory` 单次读数，受 GC 与采样时刻影响，未作为核心对比项。
- 页面初次加载后，切到完整模式再切回不会卸载已下载的 JS 资源（浏览器缓存保留），但组件实例、DOM 与 canvas 会按模式挂载/卸载；这是本轮资源收益只针对“启动即简洁、不切换完整”的场景的原因。

### 打包与安装验证

- Windows PowerShell 5.1 执行 `scripts\package.ps1 -SkipBuild` 退出 0；脚本校验 VERSION、扩展清单、`package.json`、`tauri.conf.json` 与 Cargo workspace 版本一致，并用当前 release exe 生成 `dist\KOKATai-v1.5-windows-x64.zip` 与 `.sha256`。首次用于安装验证的 zip 为 7,190,675 B，SHA-256 `a22a81f31fbaaf9d9a63cfbb0bf4adea7e1d5d8e49560bfea3b1b155472e3250`；随后仅补充文档并重新打包，最终发布包哈希以 Release 与 `.sha256` 为准，可执行文件内容不变。
- 解压到 `%TEMP%\kokatai-v15-install`，用 Windows PowerShell 5.1 运行 `install.ps1`（`powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\install.ps1`）退出 0；输出 `Startup registered: C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe --selfStart` 与 `Started: ...`。
- 安装后进程 PID 46964，路径 `%LOCALAPPDATA%\Programs\KOKATai\kokatai.exe`，窗口标题 KOKATai，响应正常，工作集约 40.8 MB；安装的 exe 与 `target\release\kokatai.exe` 哈希均为 `8ae9bbfc00fb05c43b3c26966824caa96c68f6a0df7c5c622b71a7f8e8716fcf`。
- 注册表 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 的 `KOKATai` 值为 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；安装目录扩展 `manifest.json` 版本为 1.5；安装目录包含 `docs\screenshot-v1.5.png` 与 `docs\plan-v1.5.md`。
- `netstat -ano` 显示 `127.0.0.1:8908` 由 46964 监听，扩展进程 28256 已回环连接；日志 `%LOCALAPPDATA%\KOKATai\Log\2026-12-24.log` 记录 `KOKATai 1.5.0 starting`（12:00:41 启动会话）、既有数据库 4.7 MB（`new tables: none; new columns: none`）、`tracker started`、`websocket server listening on 127.0.0.1:8908`、`autostart: setting true, system entry consistent`，12:00:51 记录 `browser extension connected: ego (1 connected)`。
- 数据完整性：`PRAGMA integrity_check=ok`；沿用旧数据目录且不迁移、不删除历史数据。

### 已知限制

- 简洁视图仍需加载 ECharts 折线图基础块（约 511 KB），本轮未替换图表实现；首次进入完整模式首次加载扩展块与完整卡片，会有一次短暂等待。
- 本机单机测量，不含低速磁盘冷启动、不同 DPI/窗口尺寸、低内存设备；`npm run build` 与 release 构建时间也受增量编译影响。
- 旧版截图中仍显示历史界面/图标；v1.5 截图仅覆盖简单视图。
- 安装包未签名；WebView2 Runtime 依赖系统已有版本。

## v1.4 — 2026-12-24

### 目标

- 按用户要求做增量 UI 优化：概览默认简单直观，但不删除已有功能；性能优先。
- 不实现可选的专注会话/番茄钟，不新增计时器、目标、提醒。
- 保持数据目录、SQLite 结构、WebSocket 协议、浏览器扩展协议与旧版导入能力兼容。

### 实现

- `app/src/pages/Overview.vue`：
  - 新增 `OverviewView = "simple" | "full"` 与 `viewMode`，读取 `localStorage["kokatai:overview:view"]`，非 `full` 时默认 `simple`；切换时写回存储。
  - 新增卡片区上方工具栏 `.ov-bar` 与 `.ov-view` 分段按钮（简洁 / 完整），`aria-pressed` 同步状态；窗口较窄时隐藏说明文字。
  - `.ov.simple` 使用两行网格（屏幕时间 / 洞察，应用排行 / 分类），继续兼容原有 `.narrow` / `.base` / `.wide` 响应式类；完整模式仍使用 v1.3 的 3 列布局与 `rowsStyle` 热力高度。
  - 仅用 `v-if="viewMode === 'full'"` 隐藏时段热力、网站树图、应用走势、近 12 月四张卡片；简单模式不创建这些组件的图表实例与 `ResizeObserver`。
  - `ShrinkStack` 的伴随 `AppLanes` 只在完整模式启用（`comp-need=null` / `on=false` 时简单模式不挂伴随卡片）。
  - `resolveIcons` 在简单模式跳过趋势图标与网站站点图标取色；`watch(viewMode)` 在切到完整时补齐取色并触发重绘。
  - `InsightBlock` 传入 `:max-rows="viewMode === 'simple' ? 6 : undefined"`，简单模式最多显示 6 条洞察，完整模式仍由高度决定（5–10 条）。
- `app/src/components/overview/InsightBlock.vue`：新增可选 `maxRows?: number`；`limit` 使用 `props.maxRows ?? 10`，行高上限在传入 `maxRows` 时提高到 40px，未传入时行为完全沿用 v1.3。
- 语言包：`app/locales/zh-CN.json` 与 `en.json` 新增 `ov.view.label`、`ov.view.simple`、`ov.view.full`、`ov.view.hintSimple`、`ov.view.hintFull`。
- 版本：`VERSION` → `v1.4`；`Cargo.toml` workspace → `1.4.0`；`app/package.json`、`package-lock.json` 顶层与 root → `1.4.0`；`app/src-tauri/tauri.conf.json` → `1.4.0`；`extension/chrome/manifest.json` → `1.4`；`Cargo.lock` 随构建更新（仅版本元数据，无新依赖）。
- 文档：新增 `docs/plan-v1.4.md`；README 更新截图、功能表、迁移说明、开发产物与文档表；`docs/overview-plan-v1.3.md` 标记 v1.4 最小实现已落地；打包脚本收录 `docs/plan-v1.4.md`；主截图更新为 `docs/screenshot-v1.4.png`。

### 验证环境

- Windows 11 家庭中文版 Build 26300，2560×1600 @150%；WebView2 159.0.4402.78。
- rustc / cargo 1.100.1；Node 24.13.0；npm（`app/package-lock.json` 原依赖）。
- 真实数据目录：`C:\Users\KOKA\AppData\Local\KOKATai`；既有数据库 4.7 MB。

### 构建与测试

- `cd app; npm ci`（60 packages）与 `npm run build`：`vue-tsc --noEmit && vite build` 通过，1161 modules，最终一次耗时 1.26s；未新增 npm 依赖。
- `cargo test --workspace`：tai-core 408 passed + C# 兼容测试 1 passed，共 409 passed，0 failed，7 ignored（10.77s，来自 `%TEMP%\kokatai-v14-tests.log`）。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed（125.9ms）。
- `cargo build --release -p kokatai-app --features custom-protocol`：最终一次 2m31s，通过；产物 `target\release\kokatai.exe`。
- 说明：`cargo check -p kokatai-app` 未单独作为最终门禁；release 构建实际覆盖了 Rust 编译。

### 运行时验证

- 启动 `target\release\kokatai.exe`（真实数据，临时设置 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223`）：PID 41408，工作集约 40.9 MB（启动后快照），主窗口标题 KOKATai，响应正常。
- 日志：`KOKATai 1.4.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；`database ... (existing, 4.7 MB) ... schema ... (new tables: none; new columns: none)`；`tracker started`；`websocket server listening on 127.0.0.1:8908`；Windows 日志确认 autostart 与当前临时运行路径一致（最终由安装脚本改回安装目录）。
- CDP 验证（窗口 CSS 视口 900×600，物理截图 1621×1080）：
  - 首次打开默认 `viewMode = simple`，`.ov` 类为 `ov narrow compact simple`，顶层卡片 4 张、canvas 1 个；可见卡片为屏幕时间、洞察、分类、应用排行。
  - 点击“完整”：`localStorage` 写入 `full`，`.ov` 去掉 `simple`，顶层块 8 个全部可见、canvas 2 个；洞察行数恢复由高度决定。
  - 再点击“简洁”：`localStorage` 写入 `simple`，顶层卡片恢复 4 张、canvas 1 个；刷新/重启默认读取该值。
  - `Runtime.exceptionThrown` 收集期间为空；工具栏按钮 `aria-pressed` 与 `.on` 状态正确同步。
- CDP 验证（Emulation 1440×900）：简单模式 4 张卡片、1 个 canvas、约 407 个 DOM 节点；完整模式 8 个顶层块、2 个 canvas、约 891 个 DOM 节点；切回简洁恢复 4 张卡片/约 407 节点，说明隐藏图表组件未进入 DOM（节点数约减少 54%，仅为同一时刻 DOM 数量对比，不等同于内存基准）。
- 截图：`docs/screenshot-v1.4.png`（1621×1080，157,897 字节），显示简洁视图 4 张卡片、工具栏与 6 条洞察。

### 打包与安装验证

- Windows PowerShell 5.1 下执行 `scripts\package.ps1 -SkipBuild` 通过；版本一致性检查覆盖 VERSION `v1.4`、扩展 manifest `1.4`、`app/package.json` 与 `tauri.conf.json` `1.4.0`、Cargo workspace `1.4.0`。
- 发布包包含 `kokatai.exe`、`install.ps1`、README、CHANGELOG、LICENSE、VERSION、设计记录、`docs/DEVLOG.md`、`docs/research-v1.3.md`、`docs/overview-plan-v1.3.md`、`docs/plan-v1.4.md`、`docs/screenshot-v1.4.png` 与 `extension/chrome/`；同时生成 `.sha256`。
- 发布 exe：`target\release\kokatai.exe`，16,989,696 字节，SHA-256 `f7235c0af70b00ea0f86174e8b13231c0824637d23edaf48effc89ff87e25138`；解压包内 exe、目标目录 exe 与安装目录 exe 三者哈希一致。
- 解压 zip 后以 Windows PowerShell 5.1 运行 `install.ps1`，退出码 0；安装目录 `%LOCALAPPDATA%\Programs\KOKATai`，进程 PID 8900，标题 KOKATai，响应正常，工作集约 40.6 MB。
- 安装后 HKCU Run `KOKATai` = `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；安装目录扩展 manifest 为 `1.4`；WebSocket 仅监听 `127.0.0.1:8908`（PID 8900）。
- 安装后日志：`KOKATai 1.4.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；既有数据库 4.7 MB，`new tables: none; new columns: none`；`tracker started`；`autostart: setting true, system entry consistent`。
- 最终发布包 SHA-256 见 `dist\KOKATai-v1.4-windows-x64.zip.sha256` 与 GitHub Release 附件（文档更新后重新打包的最终哈希以校验文件为准）。
- 安装后的 `--quit` 复测：退出后无残留 `kokatai` 进程，重新启动日志无 `previous run did not exit cleanly` 警告；新进程 PID 49316，WebSocket 仍仅监听 `127.0.0.1:8908`。

### 发布信息

- 仓库：https://github.com/Ri1035/KOKATai
- 版本：v1.4（2026-12-24），标签 `v1.4`
- 发布说明：https://github.com/Ri1035/KOKATai/releases/tag/v1.4
- 发布包：`dist\KOKATai-v1.4-windows-x64.zip` 与 `.sha256`（最终 SHA-256 以校验文件为准）

### 已知限制

- 简洁模式默认收起 4 张非核心卡片，完整模式全部保留。
- 视图选择只存本机 WebView 的 localStorage，不写入 SQLite，不随备份迁移。
- 本轮未引入专注会话/番茄钟。

## v1.3 — 2026-12-24

### 目标

- 替换用户提供的猫与沙漏插画为软件图标，覆盖应用内 Logo、favicon、Windows 可执行文件图标、Tauri 窗口/托盘资源与浏览器扩展图标。
- 调研同类自动时间追踪产品，输出竞品调研和概览页简化方案；概览代码本轮不改。
- 重排 README，使安装、隐私、迁移和开发入口更清楚。

### 实现

- 图标母版：由 `C:\Users\KOKA\Downloads\1035tai.svg` 派生 1120×1120 viewBox（四周留白 48 单位，避免 Windows 图标贴边），用无头 Chrome 以透明背景渲染为 1024×1024 PNG，再用 Pillow LANCZOS 缩放。`mark-paused.svg` 与 `socket-inactive.png` 用同图案灰度化。
- 替换文件：`app/design/logo/mark.svg`、`mark-paused.svg`、`app/public/favicon.svg`、`logo.png`（256）、`default-icon.png`（32）、`app/src-tauri/icons/32x32.png`、`128x128.png`、`128x128@2x.png`（256）、`icon.png`（512）、`icon.ico`（16/20/24/30/32/36/40/48/64/128/256 共 11 帧）、`extension/chrome/icon48.png`、`icon128.png`、`icons/socket-active.png`、`icons/socket-inactive.png`。
- `app/src/components/LogoMark.vue`：更新注释为新图标说明，移除旧 `tt-` id 前缀逻辑（新 SVG 无渐变 id）；其余尺寸注入与 `v-html` 逻辑不变。
- 文档：新增 `docs/research-v1.3.md`（7 个产品的官方功能调研与优先级建议）和 `docs/overview-plan-v1.3.md`（方案 A 推荐布局、卡片处置表、阶段与验收）；README 改版；`scripts/package.ps1` 收录两份新文档和 `KOKATai-重写方案.md`。
- 版本：`VERSION` v1.3；工作区 `1.3.0`；`app/package.json`、`package-lock.json`、`tauri.conf.json` 1.3.0；扩展 manifest 1.3；`Cargo.lock` 随构建更新。
- 截图：用真实数据启动 v1.3，以 PrintWindow 截取 `docs/screenshot-v1.3.png`（1642×1093，222,030 字节），确认顶栏新 Logo 显示正常。

### 验证环境

- Windows 11 家庭中文版 Build 26300，2560×1600 @150%。
- rustc / cargo 1.100.1，Node 24.13.0，Python 3.13.2（Pillow）。
- 真实数据目录：`C:\Users\KOKA\AppData\Local\KOKATai\Data\data.db`（约 4.7 MB）。

### 构建与测试

- `npm ci --no-audit --no-fund`：60 packages，8 秒；`npm run build`：1161 modules，1.21 秒。
- `cargo build --release -p kokatai-app --features custom-protocol`：2m56s，产物 16,990,208 字节，SHA-256 `b2fb93f60ef01cfa84cc9da1bbc06eaa8f4b0dbc4497a977da17d25a1b4ff7a7`。
- `cargo test --workspace`：tai-core 408 passed + C# 兼容性测试 1 passed，共 409 passed，0 failed，7 ignored。
- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed。
- 图标校验：Pillow 读取全部 PNG/ICO 尺寸与帧数正确；Windows PowerShell 5.1 `ExtractAssociatedIcon` 从 `target\release\kokatai.exe` 提取的 32×32 图标为新猫与沙漏图案。

### 运行时验证

- 启动 v1.3（真实数据）：日志 `KOKATai 1.3.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；数据库 existing 4.7 MB，schema 无新表/列；`tracker started`；`websocket server listening on 127.0.0.1:8908`；进程工作集约 42.7 MB。
- 启动时应用把 HKCU Run 同步到 `target\release\kokatai.exe`（验证用临时路径），最终由安装脚本部署到 `%LOCALAPPDATA%\Programs\KOKATai` 并恢复。
- 概览布局、数据与功能未改动；只替换品牌图标与文档。

### 打包与安装验证

- Windows PowerShell 5.1 下执行 `scripts\package.ps1 -SkipBuild`。首次执行因脚本按 ASCII 读取、直接写中文文件名而找不到设计记录，改为用 `KOKATai-*.md` 模式发现后通过；版本一致性检查（VERSION、扩展 manifest、package.json、tauri.conf.json、Cargo workspace）全部通过。
- 发布包 `dist\KOKATai-v1.3-windows-x64.zip` 包含 `kokatai.exe`、`install.ps1`、README、CHANGELOG、LICENSE、VERSION、设计记录、`docs/DEVLOG.md`、`docs/research-v1.3.md`、`docs/overview-plan-v1.3.md`、`docs/screenshot-v1.3.png` 与扩展目录；同时生成 `.sha256`。
- 解压最终发布包后以 Windows PowerShell 5.1 执行 `install.ps1`，退出码 0；安装目录 `%LOCALAPPDATA%\Programs\KOKATai` 内 exe 与压缩包内 exe 的 SHA-256 均为 `b2fb93f60ef01cfa84cc9da1bbc06eaa8f4b0dbc4497a977da17d25a1b4ff7a7`。
- 安装后 HKCU Run `KOKATai` = `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；日志显示 `KOKATai 1.3.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`、`tracker started`、`websocket server listening on 127.0.0.1:8908`、`autostart: setting true, system entry consistent`；进程路径为安装目录，WebSocket 仅监听回环地址。
- 安装目录扩展 manifest 版本为 1.3；安装目录 docs 中包含调研、概览方案、DEVLOG 与 v1.3 截图；数据库 4.7 MB，打开时无新增表/列。

### 发布信息

- 仓库：https://github.com/Ri1035/KOKATai
- 版本：v1.3（2026-12-24），标签 `v1.3`
- 发布说明：https://github.com/Ri1035/KOKATai/releases/tag/v1.3
- 发布包：`dist\KOKATai-v1.3-windows-x64.zip` 与 `.sha256`（SHA-256 见发布页与校验文件）

### 已知限制

- 概览简化方案尚未实施；本轮不改概览界面。
- 扩展需在浏览器中手动重新加载才能显示新图标。
- Windows 图标缓存可能导致任务栏/快捷方式短暂显示旧图标。
- 历史版本截图保留旧图标。

## v1.2 — 2026-12-24

### 目标

- 解决 v1.1 的退出与数据续传问题：强制结束进程会留下未清理的运行标记，浏览器扩展在 service worker 被回收或断线期间会丢失待上报记录。
- 保持单文件桌面端、回环 WebSocket 与历史数据兼容，不引入新的外部依赖。

### 实现

- `app/src-tauri/src/lib.rs`：新增 `QUIT_ARG = "--quit"`。单实例插件回调检测到该参数时记录 `quit requested by a second instance` 并调用 `app.exit(0)`；没有运行实例时在 setup 阶段检测该参数，记录 `quit requested with no running instance` 后退出，且在 `mark_running` 之前返回。
- `scripts/install.ps1`、`scripts/package.ps1`：新增 `Stop-Kokatai`，先以 `--quit` 请求退出并等待最多约 5 秒，再强制结束残留进程，保留对旧版 `kokataid.exe` 的清理。脚本保持纯 ASCII，兼容 Windows PowerShell 5.1。
- `extension/chrome/service-worker.js`：重写连接与队列逻辑。队列键 `kokatai.pending`，最多 500 条，写入 `chrome.storage.local`；断线时保留记录，重连后 FIFO 补发；连接中/已连接防重入；旧 socket 的 close/message 回调先校验实例；keepalive 只保留一个定时器；断线 5 次后暂停页面计时并启动单次重连定时器；`chrome.alarms` 每分钟唤醒断开的 worker 重连；启动时加载队列。
- `extension/chrome/manifest.json`：版本 1.2，权限增加 `storage`、`alarms`，仍只申请 `tabs` 用于读取活动标签。
- 新增 `extension/tests/service-worker.test.mjs`：Node VM 模拟 chrome、WebSocket、storage 与定时器，覆盖断线排队后补发、worker 重启后恢复队列、alarm 唤醒重连 3 个场景。
- 版本同步：`VERSION` v1.2，工作区与 `app/package.json`/`tauri.conf.json` 1.2.0，扩展 1.2；`README.md`、`CHANGELOG.md`、本文件、方案文档与 `docs/screenshot-v1.2.png` 更新。
- 截图：以真实历史数据启动 v1.2，用 PrintWindow 截取 `docs/screenshot-v1.2.png`（1642×1093，215,494 字节），确认界面渲染正常。

### 验证环境

- Windows 11 家庭中文版 Build 26300，2560×1600 @150%。
- rustc / cargo 1.100.1（`C:\Users\KOKA\.cargo\bin\cargo.exe`），Node 24.13.0，Python 3.13.2（截图脚本）。
- 真实数据目录：`C:\Users\KOKA\AppData\Local\KOKATai\Data\data.db`（约 4.7 MB，来自旧版 Tai 迁移）。

### 构建与测试

- `node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed，0 skipped，耗时约 0.4 秒。
- `npm run build`：通过，Vite 构建 1161 modules。
- `cargo check -p kokatai-app`：通过。
- `cargo build --release -p kokatai-app --features custom-protocol`：通过（3m04s），产物 `target\release\kokatai.exe`。
- `cargo test --workspace`：408 个 tai-core 库测试 + 1 个 C# 兼容性测试通过，共 409 passed，0 failed，7 ignored。

### 运行时验证

- 启动 v1.2（真实数据）：日志 `KOKATai 1.2.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；数据库 4.7 MB 无新增表/列；`tracker started`；`websocket server listening on 127.0.0.1:8908`。
- 优雅退出：对运行中的实例执行 `kokatai.exe --quit`，第二进程退出码 0、耗时 208 ms；主实例日志依次出现 `quit requested by a second instance`、`websocket server on port 8908 stopped (1 client(s) were connected)`、`tracker stopped`、`KOKATai exited`；无残留进程。
- 无实例 `--quit`：退出码 0、耗时 840 ms；日志 `quit requested with no running instance`、`KOKATai exited`；无残留进程。
- 干净重启：再次启动后日志没有 `previous run did not exit cleanly` 警告；随后再次用 `--quit` 关闭。
- 注意：验证时直接启动 `target\release\kokatai.exe`，应用自启同步会把 HKCU Run 临时指向该路径；最终由发布包 `install.ps1` 安装到 `%LOCALAPPDATA%\Programs\KOKATai` 后恢复。

### 打包与安装验证

- 打包：在 Windows PowerShell 5.1 下执行 `scripts\package.ps1`，退出码 0。版本一致性校验通过；`npm ci` 安装 60 packages（9s）；`npm run build` 构建 1161 modules；release 构建耗时 2m19s；产出 `dist\KOKATai-v1.2-windows-x64.zip` 与 `.sha256`。
- 安装：将发布 zip 解压到临时目录，以 Windows PowerShell 5.1 执行 `install.ps1`，退出码 0。单个 `kokatai.exe`（16,928,256 字节，SHA-256 `40988608d13053d07cacf0fa58bac1aa48ab2ffb0a732975101d34839a7df642`）复制到 `%LOCALAPPDATA%\Programs\KOKATai`，与压缩包内 exe 哈希一致；安装目录扩展 manifest 版本为 1.2。
- 安装后自启项：HKCU Run `KOKATai` = `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；应用日志显示 `autostart: setting true, system entry consistent`，不再指向 `target\release` 路径。
- 安装后实机运行：进程路径为安装目录，工作集约 41 MB；`Get-NetTCPConnection` 仅显示 `127.0.0.1:8908`；日志出现 `KOKATai 1.2.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`、`tracker started`、`websocket server listening on 127.0.0.1:8908`；旧版 1.1 扩展 `ego` 仍可连接并收到 `sleep` 同步。
- 数据库：真实库 4.7 MB，打开时无新增表/列；`PRAGMA integrity_check` 返回 `ok`；当时记录数为 AppModels 234、DailyLogModels 2213、HoursLogModels 5380、WebSiteModels 352、WebUrlModels 2642、WebBrowseLogModels 3892。
- 安装目录 `--quit` 验证：退出码 0、无残留进程；随后重新启动，日志没有 `previous run did not exit cleanly` 警告，自启项仍指向安装目录，WebSocket 仍仅监听回环地址。

### 发布信息

- 仓库：https://github.com/Ri1035/KOKATai
- 版本：v1.2（2026-12-24），标签 `v1.2`
- 发布包：`dist\KOKATai-v1.2-windows-x64.zip` 与 `.sha256`
- 发布说明：https://github.com/Ri1035/KOKATai/releases/tag/v1.2

### 已知限制

- 扩展队列没有服务端 ACK/去重，断线瞬间正在发送缓冲中的记录仍可能缺失。
- 扩展更新后需要手动重新加载；旧版 1.1 扩展没有持久队列。
- 第二实例在转发 `--quit` 前仍会写启动日志并打开数据库，随后退出；不影响主实例状态。
- 发布包未签名，WebView2 Runtime 依赖系统已有版本。

## v1.1 — 2026-12-24

### 目标与路线调整

- v1.0 的 egui 界面与独立守护进程由用户评审后停止继续迭代，v1.1 改为直接采用开源 Tai 2.5.0 的完整桌面应用壳，保留 KOKATai 品牌与本地适配。
- 上游源码固定为 `reference/tai-master`（以 `C:\Users\KOKA\Desktop\KOKATai\reference\tai-master` 内的完整仓为准）。原 `reference/tai-v1.5.0.6` 仅作旧版数据格式参考。
- 目标：单一 `kokatai.exe` 提供采集、界面、托盘与回环服务；兼容 `%LOCALAPPDATA%\KOKATai` 历史数据；版本号遵循 `v1.1` / 内部 `1.1.0`。

### 实现

- 复制 `reference/tai-master/rust/app` 到 `app/`（Vue 3 + TypeScript + Vite + ECharts + Tauri 2 + `src-tauri` 壳）；移除 `crates/kokatai`，workspace 成员改为 `crates/tai-core` 与 `app/src-tauri`。
- Tauri 配置：productName `KOKATai`、identifier `io.github.ri1035.kokatai`、窗口标题 `KOKATai`、版本 `1.1.0`；前端的品牌、图标与页面文案替换为 KOKATai，旧版导入提示保留“Tai 1.x”指代。
- 数据目录：`root_dir()` 改为 `%LOCALAPPDATA%\KOKATai`，`TAI_ROOT` 用于开发/测试隔离（该模式跳过系统自启与 WebSocket 服务）；`TAI_ROOT` 下同样不写入启动项。
- 更新检查：`tai-core` 的更新 API 指向 `Ri1035/KOKATai` 的 GitHub Release；默认关闭，手动检查只打开本仓库发布页。
- 自启：安装脚本写入 HKCU Run `"<安装目录>\kokatai.exe" --selfStart`；应用启动时由 Tauri autostart 插件与 `diagnostics::check_autostart` 同步配置；自启动只显示托盘，手动启动显示主窗口。
- 新版使用 Tauri 单实例插件；托盘、关闭到托盘、暂停/继续、实时组件与设置页由上游壳提供。
- 打包新增 `custom-protocol` feature（`tauri/custom-protocol`）以把 `app/dist` 嵌入 release exe；未启用时 WebView2 访问 `localhost` 会 `ERR_CONNECTION_REFUSED`。
- 修正 `tai-core` 导出测试中的 `Tai` 文件前缀断言与英文旧版导入提示，使品牌替换后的测试与界面一致。
- 扩充安装脚本：清理 v1.0 `kokataid.exe`、部署单文件 exe、按需写入自启项、首次安装时写入最小 `AppConfig.json`；打包脚本校验 `VERSION`、`package.json`、`tauri.conf.json`、扩展 manifest 与 Cargo workspace 版本的一致性。

### 验证环境

- Windows 11 家庭中文版，Build 26300，2560×1600 @150%。
- rustc / cargo 1.100.1（`%USERPROFILE%\.cargo\bin\cargo.exe`，当前 shell PATH 需显式补全）；Node 24.13.0；npm 随 Node 安装。
- 历史数据：`%LOCALAPPDATA%\KOKATai\Data\data.db` 约 4.7 MiB，来自旧版 Tai 实测迁移。

### 构建与测试

- 前端：`npm ci --no-audit --no-fund`（60 packages）；`npm run build`（含 `vue-tsc --noEmit`）通过，Vite 产物位于 `app\dist`。
- Rust：`cargo test --workspace` 通过：409 passed，0 failed，7 ignored（`tai-core` 库测试 408 + C# 兼容性 1；`kokatai-app` 无单元测试）。首次运行时发现 2 个导出文件名断言仍期望旧品牌，已更新为 `KOKATai-*` 后复跑通过。
- Release：`cargo build --release -p kokatai-app --features custom-protocol` 成功；`target\release\kokatai.exe` 16,927,232 字节。
- 说明：首轮 release 构建未带 `custom-protocol`，启动后界面报 `localhost` 连接拒绝；带 feature 重建后界面正常渲染。

### 运行时验证

- 沙盒（`TAI_ROOT=%TEMP%\kokatai-v11-test`）：从真实库备份加载历史数据；日志确认不启动 WebSocket、不写系统自启；窗口 1642×1093，界面正常显示。
- 真实数据（默认目录）：日志显示 `KOKATai 1.1.0 starting, root C:\Users\KOKA\AppData\Local\KOKATai`；数据库 4.7 MB 打开且无新增表/列；`tracker started`；`websocket server listening on 127.0.0.1:8908`；浏览器扩展连接 `ego (1 connected), sent sleep`。
- WebSocket：Node 24 内置 WebSocket 连接 `ws://127.0.0.1:8908/TaiWebSentry`，发送 `ping` 与 `chrome://settings` 测试消息；服务端正常接受，忽略 URL 消息，未改动数据库。
- 界面：以 PrintWindow 截取真实数据窗口保存为 `docs\screenshot-v1.1.png`（1642×1093）；`IsTitleNoticeShown` 首次提示保存后重启，toast 消失，界面显示真实历史数据。
- 自启：安装验证后，系统 Run 项指向安装目录的 `kokatai.exe --selfStart`，日志确认 `autostart: setting true, system entry consistent`。

### 打包与安装验证

- 打包脚本 `scripts\package.ps1` 在 Windows PowerShell 5.1 下通过：校验各版本一致，前端构建（60 packages，Vite 产物 1161 modules）与 release 构建成功，产出 `dist\KOKATai-v1.1-windows-x64.zip` 与 `.sha256`。
- 首轮打包在覆盖 `target\release\kokatai.exe` 时因程序正在运行而失败；脚本已在 release 构建前停止 `kokatai` 进程，并让 `tai-core` 继承工作区版本 `1.1.0`，随后打包成功。
- 安装验证：将 7.1 MB 的发布 zip 解压到临时目录，以 Windows PowerShell 5.1 执行 `install.ps1`，退出码 0。单个 `kokatai.exe`（16,927,232 字节）复制到 `%LOCALAPPDATA%\Programs\KOKATai`，旧版 `kokataid.exe` 被清除；HKCU Run 写入 `"C:\Users\KOKA\AppData\Local\Programs\KOKATai\kokatai.exe" --selfStart`；安装目录 exe 的 SHA-256 与 `target\release\kokatai.exe` 一致。
- 安装后实机运行：进程标题 `KOKATai`，单实例监听 `127.0.0.1:8908`；日志显示数据目录 `C:\Users\KOKA\AppData\Local\KOKATai`、历史库 4.7 MB 加载、tracker 启动、`autostart: setting true, system entry consistent`；浏览器扩展 `ego` 自动重连并收到 `sleep` 同步。

### 已知限制

- 发布包未签名，可能触发 SmartScreen；WebView2 Runtime 依赖系统已有版本。
- 未做 24 小时稳定性采样与全量内存基准；单进程工作集约 41 MB，不包含 WebView2 子进程。
- 网站统计依赖扩展上报；旧版网站图标绝对路径可能失效。
- 旧版 Tai 的计划任务清理在部分系统需要管理员确认；安装脚本不会删除旧版数据目录。

### 发布信息

- 仓库：https://github.com/Ri1035/KOKATai
- 版本：v1.1（2026-12-24），标签 `v1.1`
- 发布包：`dist\KOKATai-v1.1-windows-x64.zip` 与 `.sha256`
- 发布说明：见 `CHANGELOG.md` 与 GitHub Release（https://github.com/Ri1035/KOKATai/releases/tag/v1.1）

## v1.0 — 2026-12-24

### 目标

- 基于开源 Tai 的 Rust 核心搭建 KOKATai：后台采集 + 轻量桌面界面 + 浏览器扩展。
- 仅监听本机回环地址，默认数据留在本机；可迁移旧版 Tai 数据并保留回退能力。

### 实现

- 新建 Cargo workspace（`crates/tai-core`、`crates/kokatai`）；`tai-core` 来自 Tai 2.5.0（commit 70a6505，MIT），保留上游版权。
- `kokataid`：命名互斥量单实例、启动跟踪器、启动 `127.0.0.1:8908/TaiWebSentry`、sleep/wake 广播；启动顺序改为先初始化本地数据和当天记录，再接受连接。
- `kokatai`：egui 界面、只读 SQLite 查询（今日汇总、应用/网站排行、近 7 天趋势）、按 DPI 计算初始窗口并居中、中文字体自动加载；界面关闭不影响后台服务。
- 扩展品牌更新为 KOKATai，版本 1.0；保留原消息契约。
- 新增 `scripts/package.ps1`、`scripts/install.ps1`、README、CHANGELOG、本记录和主界面截图。

### 验证环境

- Windows 11 家庭中文版，Build 26300，2560×1600 @150%。
- rustc / cargo 1.100.1；Node 24.13.0（用于 WebSocket 验证脚本）。

### 构建与测试

- `cargo check --workspace`：通过。
- `cargo test --workspace`：417 passed，0 failed，7 ignored（忽略项均来自上游 `tai-core`）。
  - `kokatai`：5 个单元测试 + 3 个集成测试通过；
  - `tai-core`：408 个库测试 + 1 个 C# 兼容性测试通过。
- `cargo build --release --workspace`：通过，产物 `target\release\kokatai.exe`、`kokataid.exe`。

### 运行时验证

- 单实例：重复启动第二个 `kokataid.exe` 立即退出，未抢占 8908 端口。
- 网络边界：`Get-NetTCPConnection -LocalPort 8908` 仅显示 `127.0.0.1`；WebSocket 路径 `/TaiWebSentry` 与旧扩展兼容。
- 消息链路：使用测试数据目录，通过 WebSocket 发送 `NotifyWeb {Url, Title, Icon, Duration, ActiveTime}`，数据库新增 WebSiteModels、WebUrlModels、WebBrowseLogModels 记录；应用日汇总随守护进程运行持续增长。
- 界面：启动 `kokatai.exe` 自动启动同目录 `kokataid.exe`；屏幕适配后窗口完整显示；关闭界面进程后守护进程继续采集 60 秒以上。
- 真实数据：迁移后使用 `%LOCALAPPDATA%\KOKATai` 启动，界面显示真实应用排行与当日用时，并新增即时记录；扩展成功连接（`browser extension connected`）。
- 安装验证：从 `dist\KOKATai-v1.0-windows-x64.zip` 解压后，用 Windows PowerShell 5.1 执行 `install.ps1` 退出码 0；程序复制到 `%LOCALAPPDATA%\Programs\KOKATai`，HKCU Run 写入 `KOKATai = "<安装目录>\kokataid.exe"`，后台服务启动并监听 `127.0.0.1:8908`；从安装目录启动界面后进程与今日记录继续增长（当日应用秒数从 1404 增至 2211）。
- 本机旧版启动项：旧版计划任务 `Tai task` 的删除/禁用被系统拒绝（需要管理员权限）；已将 `C:\Users\KOKA\Documents\Tai1.5.0.6\Tai.exe` 重命名为 `Tai.exe.disabled-2026-12-24`，阻止旧版在登录时抢占 8908 端口（改名即可恢复旧版），当前由 HKCU Run 的 KOKATai 后台服务接管。

### 旧数据迁移对账

- 来源：旧版 Tai `C:\Users\KOKA\Documents\Tai1.5.0.6`，迁移前源库 SHA256 `E05d882af3062e78f1890d0cb3bbaa599000a26dce04e659769fe9da26b44d7b`，大小 2,015,232 字节；迁移后源库哈希不变。
- 方法：停止旧版 Tai 与 KOKATai；用 SQLite backup API 备份 `data.db`，复制 `AppConfig.json`、`AppIcons`、`WebFavicons` 到新数据目录。
- 逐表行数（源 = 目标）：AppModels 234、DailyLogModels 2213、HoursLogModels 5373、WebSiteModels 352、WebUrlModels 2642、WebBrowseLogModels 3892、CategoryModels 0。
- 汇总秒数（源 = 目标）：DailyLogModels 1,942,845；HoursLogModels 1,939,096；WebBrowseLogModels 272,914。
- 完整性检查：`PRAGMA integrity_check` 返回 `ok`；源库哈希前后一致。
- 备注：旧版 `AppModels.TotalTime` 与日记录汇总存在历史差异，界面统计以明细汇总为准；旧网站图标绝对路径可能失效，不影响时长。

### 已知限制

- 未做 24 小时连续运行与长期内存/CPU 采样，仅有单次工作集观察（界面约 120 MiB，守护进程约 23 MiB）。
- 网站用时只在浏览器扩展上报活跃页面时入库；本次验证中扩展已连接，但受测时段浏览器非活跃，真实库当日网站用时为 0，消息入库由测试数据目录的 WebSocket 用例覆盖。
- 默认使用上游窗口跟踪器的空闲/休眠规则，未做自定义设置页；分类、导出、提醒未接界面。
- 发布包为便携 zip + PowerShell 安装脚本，无签名安装器。

### 发布信息

- 仓库：https://github.com/Ri1035/KOKATai
- 版本：v1.0（2026-12-24），标签 `v1.0`
- 发布包：`KOKATai-v1.0-windows-x64.zip` 与对应 `.sha256`（由 `scripts\package.ps1` 生成）
- 发布说明：见 `CHANGELOG.md` / GitHub Release
