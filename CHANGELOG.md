# 更新日志

版本规则：`VERSION` 采用 `v主版本.次版本`（如 v1.0、v1.1），次版本逢 10 进 1（v1.9 之后为 v2.0），不出现三段式版本号。

## v2.2 — 2026-12-26

三时统计引擎、离屏时长推算、低唤醒采集调优、5 类智能规则库与界面交互重构版：窗口开启始终累计总时间并自动区分活跃 / 静止与锁屏 / 休眠 / 关机时长；采集循环改用事件驱动条件等待与 3 秒低频退避大幅降低后台 CPU 唤醒；精简默认分类至 5 类并升级子域通配与描述匹配；分类页移除占地未分类卡片并消除窄窗裁切；设置页改为点击切换独立子页并新增专属「未分类」管理页，默认浅色主题；全站弹窗提示统一为顶部居中圆角胶囊；用户可见版本号统一呈现两位 `v2.2`。

### 新增与变更

- **三时统计模型与离屏状态记录**：
  - `crates/tai-core/src/db.rs`、`store.rs`、`models.rs`、`pending.rs`、`ledger.rs`：新增 `StillHourLogModels`、`SystemStateLogModels`、`MetaModels`（均 `WITHOUT ROWID`），向下兼容历史库且 `clear_range` 同步清理；新增 `time_breakdown` 查询与 `record_startup_offline_gap` 开机离屏推算（结合 `GetTickCount64` 与退出标记区分真正关机与手动退出）。
  - `crates/tai-core/src/session.rs`、`config.rs`、`win.rs`：窗口开启始终累计「总时间」（`活跃时间 + 静止时间 = 总时间`）；静止阈值默认值调整为 **30 分钟**（支持 5 / 15 / 30 / 60 分钟四档快捷预设），新增 `Behavior.MediaKeepsActive`（默认开启，播放音频或独占全屏游戏继续算作活跃）；引入 `QueryUnbiasedInterruptTime` 精确区分系统休眠 / 睡眠与系统校时。
  - `app/src/components/overview/TimeBreakdownModal.vue`、`Overview.vue`、`AppDetail.vue`、`IdentityCard.vue`：主界面默认直接显示总时间；点击概览屏幕总时长弹出居中**时间构成**弹窗，以堆叠构成条展示活跃 / 静止与锁屏 / 休眠 / 关机时长；应用详情页在存在静止时长时内联展示 `活跃时间 · 静止时间`。
- **低唤醒后台性能优化**：
  - `crates/tai-core/src/tracker.rs`：以 `Condvar::wait_until` 取代 100ms 忙等循环，暂停 / 退出响应 < 1ms；静止、锁屏或暂停时采样间隔自适应退避至 3 秒（后台唤醒频率降低 ~97%），锁屏/暂停跳过多余前台与音频 Win32 查询，关闭 `MediaKeepsActive` 时跳过音频/全屏检测。
- **5 类智能规则库与一次性升级迁移**：
  - `crates/tai-core/src/rules.rs`、`cat_io.rs`：精简为 5 大应用分类（开发与 AI、办公与创作、浏览与沟通、影音娱乐、系统与工具）与 5 大网站分类（开发与 AI、学习与办公、检索与资讯、影音与社交、设计与工具），全量采用 `*.domain.com` 子域通配并扩展 `AppModels.Description` 兜底匹配（350+ 规则）；新增 `apply_starter_categories_with(db, dry_run, overwrite)` 与由 `MetaModels['starter_rev'] = 'v2.2'` 保护的一次性启动迁移 `migrate_starter_v22`（整合旧默认分类并重分类存量项目，同时完整保留用户自定义分类）。
- **分类页、设置页、弹窗提示与两位版本号全面重构**：
  - `app/src/pages/Categories.vue`、`CatLedger.vue`、`CatCard.vue`、`CatDayHeat.vue`、`CatShareTrend.vue`：移除左下角「未分类 · 先归大头」卡片并将「分类大事记」移至左下填充空位，分类账本自适应行高紧贴内容，右侧「每天用得最多的是哪类」全宽展开，彻底消除左下空白与窄窗 `+ 新建`、`含未分类` 裁切。
  - `app/src/pages/Settings.vue`、`SettingSection.vue`、`UncategorizedManager.vue`：移除设置页左侧竖向长栏，改为与顶栏一致的**顶部居中滑块胶囊菜单**（合并为 6 组紧凑页面：`常规 / 规则 / 网站 / 未分类 / 数据 / 关于`，保留跨页实时搜索），新增专属「**未分类**」管理页（带实时数量徽章、一键智能补全、重置 5 类并重分类、批量/逐行归类与撤销）；静止判定时长改为 `5 / 15 / 30 / 60 分钟` 快捷分段控件；修复 `store.ts` 与 `ThemeToggle.vue` 首帧回退，默认外观统一为**浅色主题**。
  - `app/src/components/Overlay.vue`：统一 `.toasts` 与 `.utoast` 为顶部居中圆角胶囊提示栈（`border-radius: 999px`），移除原左下角遮挡卡片的定位逻辑。
  - `crates/tai-core/src/lib.rs`、`app/src-tauri/src/{commands,diagnostics,lib,update}.rs`：新增 `display_version()`，所有用户可见界面、诊断信息、启动日志与更新提示均显示两位 `v2.2`（不再暴露三段 `v2.2.0`）。
- **版本与文档**：
  - 版本更新为 `VERSION` `v2.2`、`Cargo.toml` workspace `2.2.0`、`app/package.json` 与 `app/package-lock.json` `2.2.0`、`app/src-tauri/tauri.conf.json` `2.2.0`、扩展清单 `2.2`。
  - 美化 `README.md`（亮/暗自适应脱敏截图、折叠块、Mermaid 架构图、性能对比表与宣传页入口）；新增 `docs/plan-v2.2.md`、`docs/screenshot-v2.2.png`、`docs/screenshot-v2.2-dark.png`。

### 验证摘要

- `scripts/verify.ps1`：通过；版本 `v2.2 / 2.2.0 / extension 2.2`，locale 2197 逻辑键（zh 2197 / en 2402）占位符平衡，`npm run build` 通过（1169 modules），`cargo test --workspace` **420 passed**（419 `tai-core` + 1 C# 兼容），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- 脱敏沙箱端到端 CDP 实测（1440×900 / 1280×800 / 1024×700）：验证默认浅色主题、`TimeBreakdownModal` 三时与离屏五段堆叠条、应用详情页内联 `活跃时间 · 静止时间`、1024px 窄窗分类页 `+ 新建` 与 `含未分类` 零裁切（均内缩 13px）、设置页独立单页切换与跨页搜索、未分类页归类弹出顶部居中圆角胶囊提示（`top: 54px, centerOffsetPx: 0, borderRadius: 999px`）、全程两位版本号 `v2.2` 且 `errors=[]`。
- 性能与内存实测：托盘静默 `--selfStart` **6.85 MB 工作集 / 4.05 MB 私有内存（单进程）**，且无窗口状态下 `kokatai.exe --quit` 正常退出（ExitCode 0）；完整模式 8 卡冷启动 3 次 CDP 中位数 **631 ms**（宿主工作集 38.2 MiB）。

## v2.1 — 2026-12-26

多浏览器扩展监测与轻量 UI/图表美化版：在「设置 › 网站统计」新增纯 Rust 三层浏览器扩展状态监测（一眼看清「扩展已安装在 xx」、在线状态、版本号与未装浏览器），并落地 5 项克制的亮/暗双主题 UI 与图表视觉抛光；零新增运行依赖、零 SQLite schema 变动、性能与内存零回退。

### 新增与变更

- **多浏览器扩展三层监测（「扩展已安装在 xx」）**：
  - 新增 `crates/tai-core/src/browser_ext.rs`（含 3 项单元测试）：组合「实时 WebSocket 连接」「`Data/ExtensionBrowsers.json` 历史已连接记忆」「按需 Chromium `Preferences` / `Secure Preferences` 扫描（兼容解包扩展 `service_worker_registration_info.version`）」，过滤非浏览器协议客户端并从应用记录解析友好名称。
  - `crates/tai-core/src/webserver.rs` 在活跃客户端上保存浏览器进程 key，连接时自动记录已见浏览器并提供 `connected_browsers()`；`app/src-tauri/src/commands.rs`、`app/src-tauri/src/lib.rs` 扩展 `AppInfo`（`connectedBrowsers` / `connectedCount`）并新增后台异步命令 `browser_extensions`（`spawn_blocking`）。
  - `app/src/pages/Settings.vue`、`app/src/lib/api.ts`：设置 › 网站统计新增「浏览器扩展状态」清单（区分「已连接」「已安装 · 未运行（含版本号/上次连接）」「未检测到扩展」），左侧导航栏「网站统计」摘要显示实时已连浏览器数，窗口重新聚焦时自动刷新状态。
- **5 项轻量 UI 与图表视觉抛光（0 新增依赖、内存零回退）**：
  - `app/src/style.css` & `app/src/components/TopBar.vue`：浅色画布微沉至 `#f4f4f6`、深色卡片微提至 `#111114` 并配极克制微阴影与顶栏表面分隔，强化亮/暗双主题卡片呼吸感；统一平滑缓动 `cubic-bezier(0.22, 1, 0.36, 1)`。
  - `app/src/components/overview/ScreenChart.vue`：面积填充改为原生 SVG `<linearGradient>` 垂直渐隐，折线圆角端点，网格线更柔和，底部每小时代表应用条增加细基线。
  - `app/src/components/overview/AppBump.vue`：默认 Top 3 饱满、其余柔和降噪，悬停任意折线或右侧图例时清晰加粗聚焦、其余淡出至 20%。
  - `app/src/components/overview/CategoryStrip.vue` & `app/src/components/charts/TreemapChart.vue`：分类对比条段间增加柔和圆角与清晰间隙；网站树图微调圆角、内边距、两行换行截断与悬停描边过渡。
- **版本与文档**：
  - 版本更新为 `VERSION` `v2.1`、`Cargo.toml` workspace `2.1.0`、`app/package.json` 与 `app/package-lock.json` `2.1.0`、`app/src-tauri/tauri.conf.json` `2.1.0`、扩展清单 `2.1`。
  - 同步中英文文案（`app/locales/zh-CN.json`、`app/locales/en.json`，2161 逻辑键平衡）；新增 `docs/plan-v2.1.md`、`docs/screenshot-v2.1.png`，同步更新 `README.md`、`docs/DEVLOG.md`、`KOKATai-重写方案.md`、`scripts/package.ps1`。

### 验证摘要

- `scripts/verify.ps1`：通过；版本 `v2.1 / 2.1.0 / extension 2.1`，locale 2161 逻辑键平衡，`npm run build` 通过（1166 modules），`cargo test --workspace` 416 passed（415 `tai-core` + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- 端到端沙箱 CDP（1440×900，亮/暗双主题 + 设置 › 网站统计）：验证原生 SVG 渐变与圆角端点、亮/暗画布与卡片层差、`AppBump` 层级、设置页精确识别 `Microsoft Edge v1.9` 且已过滤非浏览器应用，`errors=[]`。
- 性能与内存零回退（对比 v2.0）：托盘静默 / `--selfStart` **6.1 MB 工作集 / 4.1 MB 私有（1 进程）**；关闭进托盘 6 秒后宿主 **2.2 MB**；简洁模式 3 次冷启动 CDP 中位数 **625 ms**（v2.0 为 655 ms），宿主工作集 **39.0 MB（37.2 MiB）**，4 卡片 / 0 canvas 保持。
- 截图 `docs/screenshot-v2.1.png`（1440×900，222,100 B，SHA-256 `57a4db2af48ad135ce58ca434a7ccf726e35847929dc2f0e0852153eb53e55f1`）及暗色/设置页截图均已人工核对。

### 已知限制

- 非标准路径第三方 Chromium 浏览器（如 `ego (lite)`、便携版）需首次成功连上 `127.0.0.1:8908` 写入 `Data/ExtensionBrowsers.json` 后，才能在关闭状态被识别为「已安装 · 未运行」。
- 磁盘按需扫描限定每浏览器前 16 个 Profile 目录、单文件 ≤ 12 MiB，避免影响设置页响应或内存占用。

## v2.0 — 2026-12-26

体验重构与性能/内存专项治理版：建立全局单一时间源实现全页与跨页联动，修复选 1 天空白图与新增「昨天」快捷选择，提供一键套用常用分类预设，集中修复 6 项实测界面与统计口径缺陷，并在 Rust 与 WebView2 层落地两级后台内存治理（托盘静默常驻总内存降至 6.4 MB）。保持数据库 schema 兼容与本地优先原则，不新增运行依赖，不引入专注会话/番茄钟。

### 新增与变更

- **全局单一时间源与全页/跨页联动**：
  - 新增 `app/src/lib/periodStore.ts` 维护全局共享周期状态（`period` / `anchor` / `end`），顶部导航在「概览 / 明细 / 分类 / 分类成员」之间切换自动保持当前时间选择。
  - `app/src/pages/Overview.vue` 移除「屏幕时间」卡片独立时间状态，卡片右上角「今天 / 昨天 / 7天 / 30天 / 自定义」直接驱动全局周期，修改任意时间时全页全部卡片同步联动；进入应用/网站详情时保留当前周期。
  - `app/src/components/overview/HeatCard.vue` 移除 `localStorage` 跨重启锁死范围的行为（保留「时长 / 应用 / 网站」视图偏好），跟随全局周期并支持卡片内联动切换整页。
- **单日渲染修复、「昨天」快捷选择与确认交互**：
  - 修复在自定义区间或卡片内选择单个日期（1 天）时走按天折线（`n = 1`）导致图表空白的问题：单日自动走 24 小时视图，同时 `app/src/components/overview/ScreenChart.vue` 补齐 `n = 1` 与孤立数据点的显式圆点/柔和柱底兜底渲染。
  - `app/src/components/RangePicker.vue` 预设栏顶部新增「今天」「昨天」，选择起始日后底部即时预览单日状态并提供明确「确定」按钮（保留二次点击快速确认区间的手势）。
  - `app/src/components/PeriodNav.vue` 顶部栏与单月日历弹窗底部新增「昨天」与「今天」（查看历史日期时一键返回今日）快捷按钮。
- **一键套用常用分类预设**：
  - `crates/tai-core/src/cat_io.rs` 新增 `apply_starter_categories(db, dry_run)` 与中英文常用分类模板（应用 7 类、网站 6 类、200 条通配符规则），支持干跑预览且绝不覆盖已有分类/规则或已归类记录，不创建幽灵应用行；新增单元测试 `starter_categories_dry_run_and_apply_preserves_existing`。
  - `app/src-tauri/src/commands.rs`、`app/src-tauri/src/lib.rs`、`app/src/lib/api.ts`、`app/src/lib/starterCategories.ts` 接入预览确认流；概览「分类」卡片（0 分类空态）与分类页提供「一键套用常用分类」入口。
- **6 项实测 Bug / UX 修复**：
  - `app/src/components/overview/AppBump.vue`：右侧标签防重叠算法补充上下边界钳制与等比间距压缩，修复顶部第一名被裁切。
  - `app/src/components/overview/insights.ts`：实时今日「今天到现在」统一从 `00:00` 起算，消除与屏幕时间/分类/应用排行同屏时长矛盾。
  - `app/src/pages/Overview.vue` & `app/src/components/TopBar.vue`：「简洁 / 完整」切换移入顶部栏标题区，释放 34px 纵向网格空间。
  - `app/src/components/overview/AppRank.vue`：优化窄列名称与进度条列宽比例，减少应用名截断。
  - `app/src/pages/Settings.vue` & `app/src/main.ts`：清理新版概览已废弃的两个无用配置 UI 行（保留配置字段读写以兼容旧版），修复启动页选「网站」未切到网站标签页的问题。
- **Rust 优先的性能与内存治理**：
  - `Cargo.toml` Release Profile 改为 `opt-level = 3`（优先运行性能）。
  - `crates/tai-core/src/db.rs`：SQLite `cache_size` 调优至 8 MiB + `temp_store = MEMORY`，退出时执行 `PRAGMA optimize`；`Db::release_memory()` 同步清空 4 份 Rust 查询内存备忘并补充单元测试 `release_memory_drops_memos_and_keeps_data`。
  - `app/src-tauri/tauri.conf.json`、`app/src-tauri/src/page.rs`、`app/src-tauri/src/lib.rs`：开机 `--selfStart` 时通过 `create: false` 延迟建窗，未打开界面不启动 WebView2；隐藏窗口到托盘时立即将 WebView2 设为低内存目标（`ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)`）、1.5 秒后挂起（`ICoreWebView2_3::TrySuspend`）、清空数据库缓存并裁剪宿主进程工作集（`SetProcessWorkingSetSize`）；后台托盘连续空闲 3 分钟自动销毁隐藏 WebView2 窗口（退出全部 `msedgewebview2.exe` 子进程），再次点击托盘按需重建。
  - 前端：`app/src/lib/store.ts` 增加隐藏后 15 秒内存释放回调注册，`load.ts` / `HeatCard.vue` 缩紧缓存上限并在后台释放；简洁模式跳过 18 路网站访问与时段矩阵查询；`Overview.vue` 后台实时刷新节流（≥ 15s）；`iconColor.ts` 复用单个 32×32 canvas。
- **版本与文档**：
  - 版本更新为 `VERSION` `v2.0`、`Cargo.toml` workspace `2.0.0`、`app/package.json` 与 `app/package-lock.json` `2.0.0`、`app/src-tauri/tauri.conf.json` `2.0.0`、扩展清单 `2.0`。
  - 新增 `docs/plan-v2.0.md`、`docs/screenshot-v2.0.png`；同步更新 `README.md`、`docs/DEVLOG.md`、`KOKATai-重写方案.md`、`scripts/package.ps1` 与中英文文案（`app/locales/zh-CN.json`、`app/locales/en.json`）。

### 验证摘要

- `scripts/verify.ps1`：通过；版本 `v2.0 / 2.0.0 / extension 2.0`，locale 2150 逻辑键（zh 2150 / en 2355）占位符平衡，`npm run build` 通过（1166 modules），`cargo test --workspace` 413 passed（412 `tai-core` + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- 端到端真实数据副本 CDP（1440×900）：单日 `12/3` 选择与 24h 渲染、「昨天 / 今天」快捷联动、概览 ↔ 明细 ↔ 分类跨页保持、`AppBump` 零裁切（`minRelTop = 7 px`）、常用分类预览与套用（13 类 / 200 规则 / 73 应用 + 59 网站即时归类）、设置页清理全部通过，`errors=[]`。
- 性能与内存（对比 v1.9 基线）：托盘常驻/`--selfStart` 进程树总内存由 547.0 MB 工作集（503.3 MB 私有，7 进程）降至 **6.4 MB 工作集（4.3 MB 私有，1 进程，−98.8%）**；关闭窗口进托盘 6 秒后宿主工作集由 37.5 MB 降至 **2.2 MB（−94.1%）**，进程树总私有内存由 567.7 MB 降至 **333.0 MB（−41.3%）**；简洁模式 3 次冷启动 CDP 中位数 718 → **655 ms（−8.8%）**，宿主工作集 42.4 → **39.1 MB（−7.9%）**，4 卡片 / 0 canvas 保持。
- 截图 `docs/screenshot-v2.0.png`（1440×900，215,998 B，SHA-256 `c1e51160c7aef6659a62b77e78fa36f64856264257c33ac6f095644503c25941`）已人工核对；安装与卸载验证见 `docs/DEVLOG.md`。

### 已知限制

- 窗口在托盘空闲满 3 分钟自动回收 WebView2 后，下次点击托盘图标约需 0.5–0.7 秒重建界面；处于 CDP 调试（`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`）或关闭托盘图标模式时禁用空闲销毁。
- 一键套用常用分类仅补充未归类条目与缺失规则，不会覆盖已有分类或手工归类。

## v1.9 — 2026-12-25

1.x 功能冻结收官版：设置 › 数据区补齐操作反馈，发布/验证流程脚本化，完成首屏性能复测与分发校验收口；不新增功能模块，不改数据库 schema、采集器、扩展协议与安装器，保留全部既有功能，不加入专注会话/番茄钟，不上架应用商店。

### 新增与变更

- `app/src/pages/Settings.vue`：数据体检完成后显示 `检查于 HH:mm · N ms`；数据库压缩完成后显示 `已压缩：4.7 MB → 4.6 MB，节省 28 KB` 格式的结果；诊断信息保存完成后在行内显示实际文件路径（长路径省略、悬停查看完整路径），toast 使用实际文件名。以上结果只保存在页面会话内，不写配置或数据库。
- `app/locales/zh-CN.json`、`app/locales/en.json`：新增 `set.health.at`、`set.compact.result`、`set.diag.savedTo`，并更新 `set.diag.saved`。
- `scripts/verify.ps1`（新增）：校验版本字段、locale 逻辑键/空值/占位符括号、前端构建、Rust workspace 测试与扩展 Node 测试；`-Artifacts` 额外校验三类产物、`.sha256`、ZIP 内容与 exe 版本。
- `scripts/perf-cdp.mjs`（新增）：通过 WebView2 CDP 测量 3 次冷启动的首屏 JS/CSS 字节、DOM 节点、JS 堆、工作集、可见卡片与 canvas 数，输出 JSON。
- `scripts/package.ps1`：文档清单加入 `docs/plan-v1.9.md`，打包完成后自动调用 `verify.ps1 -Artifacts -SkipBuild -SkipTests`。脚本保持纯 ASCII，兼容 Windows PowerShell 5.1。
- 版本更新为 `VERSION` `v1.9`、`Cargo.toml` workspace `1.9.0`、`app/package.json` 与 `app/package-lock.json` `1.9.0`、`app/src-tauri/tauri.conf.json` `1.9.0`、扩展清单 `1.9`。
- 文档：新增 `docs/plan-v1.9.md` 与 `docs/screenshot-v1.9.png`；README、本日志、`docs/DEVLOG.md` 与设计记录同步；`scripts/package.ps1` 收录 v1.9 计划文档。

### 验证摘要

- `scripts/verify.ps1`：通过；版本字段一致，locale 逻辑键一致，`npm run build` 通过（1164 modules）；`cargo test --workspace` 411 passed（410 tai-core + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- 真实数据 CDP（v1.9，1440×900）：21 项检查全部通过；数据体检显示 `检查于 00:25 · 3 ms`，返回 `数据库完好 · 235 应用 / 2234 天 / 5466 时段 / 361 网站 / 3953 浏览 · 4.7 MB`；压缩后显示 `已压缩：4.7 MB → 4.6 MB，节省 28 KB`，数据库 4,878,336 → 4,849,664 B，`ok` 保持；无运行时/控制台错误。
- 诊断保存：点击真实「保存为文件」按钮，写入 `%LOCALAPPDATA%\KOKATai\KOKATai-diagnostics-2026-12-25.txt`（31,281 B），行内显示路径且 toast 带文件名；1440×900 长路径省略（合成长路径 DOM 验证）、900×680 下无横向溢出。
- 性能（3 次冷启动中位数，v1.8 → v1.9）：CDP 可用时间 790 → 718 ms；首屏 JS 666,060 → 666,233 B（+173 B，+0.03%）；CSS 91,250 → 91,250 B；DOM 462 → 388；JS 堆 13,698,162 → 12,259,599 B；工作集 40,067,072 → 42,426,368 B；4 张卡片 / 0 canvas 保持。
- 截图 `docs/screenshot-v1.9.png`（1440×900，159,677 B，SHA-256 `6fb250575a954e1d7ac2cbdd64002d8a2e7a595ebc0c5a3817384316d0d44ba1`）已人工核对。
- 安装与发布验证见 `docs/DEVLOG.md`；产物 SHA-256 以 Release 发布页与 `.sha256` 校验文件为准。
- 发布后复审（2026-12-25）：重排 README，修正「安装包包含 README」的错误描述与截图说明；`scripts/perf-cdp.mjs` 增加 `--runs` / `--port` 的整数范围校验。应用、数据库、扩展协议与安装器未改动，版本仍为 `v1.9 / 1.9.0`。

### 已知限制

- 体检时间/耗时、压缩结果与诊断保存路径是页面会话内反馈，重启应用后不显示；数据体检与压缩本身的结果已写入数据库，诊断文件已保存到磁盘。
- 长路径省略与窄窗布局使用合成 DOM 路径验证；系统保存对话框的选择过程未做人工交互测试，保存按钮的写入与界面状态由真实点击验证。

## v1.8 — 2026-12-24

数据可靠性与管理：设置 › 数据新增按需「数据体检」「压缩数据库」，诊断信息可保存为文件，配置了备份目录后可一键打开；不新增依赖、不改数据库 schema/采集器/扩展协议与安装器，保留全部现有功能，不加入专注会话/番茄钟。

### 新增与变更

- `crates/tai-core/src/db.rs`：新增 `DbHealth` / `DbCounts` / `DbCompact` 与 `Db::health()`（`PRAGMA quick_check(1)` + 五张核心表记录数）、`Db::compact()`（`VACUUM` + 前后文件大小）；补 `health_reports_ok_and_counts`、`compact_keeps_rows_and_health` 两个单元测试。
- `app/src-tauri/src/data_health.rs`（新增）：后台命令 `data_health`、`compact_database`，通过 `spawn_blocking` 避免卡住界面；压缩前调用 `backup::Job::wait_idle()` 等正在进行的备份/导入结束并阻止新的备份，压缩失败返回带日志的错误码。`app/src-tauri/src/backup.rs` 新增 `wait_idle()`；`app/src-tauri/src/lib.rs` 注册模块与命令。
- `app/src/lib/api.ts`：新增 `DataHealth`、`CompactResult` 类型与 `dataHealth()`、`compactDatabase()`、`writeTextFile()` 封装。
- `app/src/pages/Settings.vue`：设置 › 数据新增「数据体检」行（点击检查后显示数据库大小与 应用/天/时段/网站/浏览 记录数，失败显示检查信息）与「压缩数据库」行（备份/检查进行中禁用，完成后提示节省空间）；「诊断信息」保留复制并新增「保存为文件」（系统保存对话框，默认写入数据目录下的 `KOKATai-diagnostics-日期.txt`）；配置备份目录后该行新增「打开」按钮。
- 中英文文案 `set.health.*`、`set.compact.*`、`set.diag.save/saveTitle/saved`、`err.compact` 已补齐并更新 `set.diag.d`。
- 版本更新为 `VERSION` `v1.8`、`Cargo.toml` workspace `1.8.0`、`app/package.json` 与 `app/package-lock.json` `1.8.0`、`app/src-tauri/tauri.conf.json` `1.8.0`、扩展清单 `1.8`。
- 文档：新增 `docs/plan-v1.8.md` 与 `docs/screenshot-v1.8.png`；README、本日志、`docs/DEVLOG.md`、设计记录同步；`scripts/package.ps1` 收录 v1.8 计划文档。

### 验证摘要

- `npm run build`（`vue-tsc --noEmit && vite build`）：通过，1164 modules，1.83s；`cargo test --workspace`：410 tai-core + 1 C# 兼容测试，共 411 passed，0 failed，7 ignored；`node --test extension/tests/service-worker.test.mjs`：3 passed，0 failed。
- 真实数据 CDP（v1.8，1440×900）：设置页「数据体检」检查返回 `ok`，界面显示 `数据库完好 · 234 应用 / 2218 天 / 5424 时段 / 352 网站 / 3912 浏览 · 4.6 MB`，与只读 API 一致（检查耗时 3 ms）；点击「压缩」后提示 `已压缩数据库，节省 120 KB`，数据库文件 4,947,968 → 4,825,088 B，压缩前后应用/天/时段/网站/浏览计数一致，`quick_check`/`integrity_check` 均为 `ok`，采集与扩展连接持续正常。
- 诊断保存：界面按钮存在；通过 `write_text_file` 将 `diagnostics_text` 写入临时文件成功（30,464 字符）；系统保存对话框由现有 Tauri dialog 插件处理（与分类导出同一插件调用）。
- 备份目录入口：用临时备份目录配置验证设置页出现「备份到」行以及「打开」「更改…」按钮，验证后已恢复原配置（SHA-256 `9b905577641d404a547548e25d79a908235f228a35d4ec22fcca62ea4e9c20ae`）。
- 截图 `docs/screenshot-v1.8.png`（1440×900，160,486 B，SHA-256 `165e35173b481bee5d722ae86659825609d5a9d81fc7e62b2637ec62c46269fd`）已人工核对，显示数据体检结果、压缩数据库行与“节省 120 KB”提示。
- 安装与发布验证见 `docs/DEVLOG.md`；产物 SHA-256 以 Release 发布页与 `.sha256` 校验文件为准。

### 已知限制

- 数据体检使用 `quick_check(1)` 做快速结构与页一致性检查，不逐行校验所有索引内容；压缩期间数据库写入会短暂等待。
- 保存诊断信息的系统保存对话框在自动化中只验证了按钮与底层写入 IPC，未脚本化操作系统原生对话框；备份目录的「打开」同样依赖系统默认文件管理器。

## v1.7 — 2026-12-24

概览屏幕时间图改用原生 SVG：简洁首屏不再下载和解析 ECharts 运行时，图表的折线、面积、对比虚线与交互保持；数据库、采集器、扩展协议与安装方式不变，不加入专注会话/番茄钟，不删除既有功能。

### 新增与变更

- `app/src/components/overview/ScreenChart.vue` 完全重写为原生 SVG：保留小时 24 点与日/周/月/自定义时间范围；应用面积与折线、网站面积/折线、上一周期虚线、周末底纹、日均刻度、稀疏时间轴标签、空值断线、空记录占位、悬浮竖线与 `ChartCallout` 提示卡、选中圆点、小时代表应用图标条均保留；点击图表仍按小时打开 `HourPopover` 或按天跳转；移除图表的 ECharts 动画与 `Chart.vue` 依赖，补充 `role="img"` 与 `aria-label`。
- `app/src/pages/Overview.vue` 的概览依赖路径不再包含 `Chart.vue`；简洁视图 0 个 canvas，完整模式的 `MonthBars` 月度柱图、设置页与图表库仍按需使用 ECharts，切换完整模式后才加载 `Chart` 与 `echarts-extras` 分块。
- 版本更新为 `VERSION` `v1.7`、`Cargo.toml` workspace `1.7.0`、`app/package.json` 与 `app/package-lock.json` `1.7.0`、`app/src-tauri/tauri.conf.json` `1.7.0`、扩展清单 `1.7`。
- 文档：新增 `docs/plan-v1.7.md` 与 `docs/screenshot-v1.7.png`（1440×900 简洁概览）；README、本日志、`docs/DEVLOG.md` 与设计记录同步；`scripts/package.ps1` 收录 v1.7 计划文档。

### 验证摘要

- `npm run build`（`vue-tsc --noEmit && vite build`）：通过，1164 modules，1.47s。
- `cargo test --workspace`：408 tai-core + 1 C# 兼容测试，共 409 passed，0 failed，7 ignored；`node --test extension/tests/service-worker.test.mjs`：3 passed，0 failed。
- CDP 实机验证（真实数据，1440×900）：简洁模式 4 张卡、0 个 canvas、11 个 JS 文件共 664,962 字节（v1.6 基线 1,170,343 字节，减少 43.2%），不加载 `Chart-*`/`echarts-extras`；悬浮出现 `ChartCallout` 提示，点击打开小时弹层；完整模式 8 张卡、1 个 canvas、18 个 JS 文件共 1,398,884 字节，才加载 `Chart` 与扩展块；切回简洁恢复 4 张卡、0 个 canvas；7 天与 30 天范围悬浮提示正常；无运行时异常与控制台错误。
- 运行时日志确认 `KOKATai 1.7.0 starting`、既有 4.7 MB SQLite 无新增表/列、tracker 启动、WebSocket 仅监听 `127.0.0.1:8908`、扩展 `ego` 重连；`PRAGMA integrity_check=ok`，表计数 AppModels 234 / DailyLogModels 2218 / HoursLogModels 5410 / WebSiteModels 352 / WebUrlModels 2647 / WebBrowseLogModels 3907。
- 截图 `docs/screenshot-v1.7.png`（1440×900，104,682 B，SHA-256 `cd59cfb29087d0fdbf2a5ed676243b134729dd06aba33a53d48bc10557637d68`）已人工核对，图标、中文与图表正常。
- 安装与发布验证见 `docs/DEVLOG.md`；产物 SHA-256 以 Release 发布页与 `.sha256` 校验文件为准。

### 已知限制

- 原生 SVG 支持鼠标/触控悬浮与点击，不提供键盘逐点导航；小时图表在窄窗口下仍沿用既有规则收起应用图标条。
- 完整模式的月度柱图、设置页雷达图与图表库仍使用 ECharts（按需加载，不进入简洁概览首屏）。
- 性能数据来自本机 WebView2 CDP 采样，不覆盖所有硬件或冷启动；应用未做代码签名，扩展仍需手动加载（Chrome / Edge / Brave）。

## v1.6 — 2026-12-24

标准 Windows 一键安装包与扩展分发：NSIS 安装程序、安装/卸载钩子、内置 Chromium 扩展与安装说明、设置页直达入口；保持采集、数据库结构、统计功能与 v1.5 概览/性能实现不变，不加入专注会话/番茄钟。

### 新增与变更

- 新增 Tauri NSIS 安装流程：`app/src-tauri/nsis/installer.nsi` 将默认程序目录固定到 `%LOCALAPPDATA%\Programs\KOKATai`（当前用户安装，无需管理员）；`app/src-tauri/nsis/hooks.nsh` 在安装/卸载前调用 `kokatai.exe --quit` 优雅退出，首次安装且不存在 `AppConfig.json` 时写入 `{"General":{"IsStartatboot":true}}` 并登记开机启动项；升级不覆盖已有配置。
- 安装包通过 `bundle.resources` 内置 `extension/chrome/` 与 `扩展安装说明.md`；卸载时清理程序文件、开始菜单快捷方式、启动项以及旧版 ZIP 安装遗留到程序目录的文档/截图，默认保留 `%LOCALAPPDATA%\KOKATai` 历史数据，仅在勾选删除应用数据时删除真实数据目录。
- 后端 `app/src-tauri/src/commands.rs`：`AppInfo` 增加 `extensionDir`、`extensionGuide`，由可执行文件所在目录探测随包资源；新增 `open_file` 命令，用 Notepad 打开说明文档，避免 `.md` 默认关联到 Obsidian 等编辑器导致意外跳转；`app/src-tauri/src/lib.rs` 注册命令。前端 `app/src/lib/api.ts` 同步类型与 `openFile`。
- 设置页「网站统计」：移除不存在的 Firefox 链接，文案明确为 Chromium 浏览器（Chrome / Edge / Brave）；新增「扩展安装说明」入口，提供「查看说明」「打开扩展目录」「下载扩展包」三个按钮（`app/src/pages/Settings.vue`），对应中英文文案 `set.ext.*` 与更新后的 `set.web.*`。
- `scripts/package.ps1` 改为调用 `npm run tauri -- build --bundles nsis`，一次产出并校验三个发布产物：`KOKATai-v1.6-windows-x64-setup.exe`（NSIS 一键安装包）、`KOKATai-v1.6-windows-x64.zip`（便携/手动安装包，含安装脚本、文档、扩展和扩展说明）、`KOKATai-extension-v1.6.zip`（独立扩展包），各自生成 `.sha256`；脚本改为 ASCII 安全写法以兼容 Windows PowerShell 5.1。`scripts/install.ps1` 同步复制扩展说明。
- 版本更新为 `VERSION` `v1.6`、`Cargo.toml` workspace `1.6.0`、`app/package.json` 与 `app/package-lock.json` `1.6.0`、`app/src-tauri/tauri.conf.json` `1.6.0`、扩展清单 `1.6`。
- 文档：新增 `docs/plan-v1.6.md`、`扩展安装说明.md`；README 更新一键安装、扩展入口、卸载、开发与文档索引；截图更新为 `docs/screenshot-v1.6.png`（1440×900，设置页网站统计与扩展入口）。

### 验证摘要

- `npm run build`（`vue-tsc --noEmit && vite build`）：通过，1164 modules，1.55s；`cargo check -p kokatai-app` 通过；`cargo test --workspace`：409 passed（408 tai-core + 1 C# 兼容），0 failed，7 ignored；`node --test extension\tests\service-worker.test.mjs`：3 passed，0 failed。
- NSIS 构建：`npm run tauri -- build --bundles nsis` 通过，release 2m 33s；setup `c49e2e8cabacc5403b54878ea1beeb99794e94a1681c7e896a69e26de973592d`（5,553,965 B）。便携 zip 与扩展 zip 的最终 SHA-256 见 Release 发布页与 `.sha256` 校验文件。
- CDP 实机验证（真实数据，1440×900）：设置页显示 Chromium 文案与三个扩展按钮；`info.version=1.6.0`，`extensionDir` 与 `extensionGuide` 存在，扩展清单 1.6，网站服务运行，无控制台错误；实际点击「查看说明」成功用 Notepad 打开 `扩展安装说明.md`。
- 安装验证：全新环境（临时移走真实数据目录）静默安装后创建 `%LOCALAPPDATA%\Programs\KOKATai\kokatai.exe`、`extension\chrome\manifest.json`（1.6）、`扩展安装说明.md`、种子配置 `{"General":{"IsStartatboot":true}}` 与启动项；新数据库可创建并正常采集。恢复真实数据后再次安装，`AppConfig.json` 哈希与数据保持一致。
- 卸载验证：运行中应用通过卸载钩子优雅退出；卸载后程序目录完全移除（含旧版 ZIP 遗留的 README/CHANGELOG/docs），启动项删除，数据目录与配置保留（卸载前后 `AppConfig.json` SHA-256 一致）；使用 `/DELETEAPPDATA` 参数时，占位数据目录与启动项一并移除；`PRAGMA integrity_check=ok`，表计数 AppModels 234 / DailyLogModels 2217 / HoursLogModels 5405 / WebSiteModels 352 / WebUrlModels 2647 / WebBrowseLogModels 3907。
- 最终重装并启动：日志 `KOKATai 1.6.0 starting`、既有 4.7 MB 数据库无新表/列、`tracker started`、`websocket server listening on 127.0.0.1:8908`；仅回环监听；浏览器扩展 `ego` 重连；启动项指向安装目录并以 `--selfStart` 启动。`install.ps1` 在临时目录以 PS5.1 执行通过（含扩展说明复制与启动项写入）。

### 已知限制

- 安装包与程序未做代码签名，首次运行可能触发 Windows SmartScreen 提示。
- 浏览器扩展仍需在 Chrome / Edge / Brave 中手动加载（尚未上架扩展商店）；Firefox 不在本版范围。
- WebView2 Runtime 缺失时安装程序通过官方引导程序联网安装。
- NSIS 模板随仓库锁定为 Tauri 2.13.1 版本，后续升级 Tauri 需要对比模板差异。
- NSIS 安装后的 `kokatai.exe` 与便携 zip 内的 exe 哈希不同（打包流程产生的字节差异），版号同为 1.6.0，均已实测可运行；发布清单以安装包/zip 的 SHA-256 为准。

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
