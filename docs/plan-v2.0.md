# KOKATai v2.0 迭代计划：时间联动重构、体验收口与 Rust/WebView2 内存优化

## 状态

已完成（2026-12-26）：基于实测反馈与深度代码审计，v2.0 完整落地 4 个核心方向：(1) 全局单一时间源与全页/跨页联动、单日图表渲染修复与「昨天」快捷选择；(2) 分类冷启动一键套用常用预设与规则；(3) 概览图表裁切、洞察口径统一、设置页死项清理等 6 项实锤 Bug/UX 修复；(4) Rust 优先的性能与内存治理（`opt-level = 3`、SQLite 缓存与备忘释放、WebView2 后台低内存/挂起与托盘空闲自动回收、前端冗余查询削减与缓存释放）。保持数据库 schema 兼容与本地优先原则，不新增运行依赖，不引入专注会话/番茄钟。

## 目标

1. **全局单一时间源与全页/跨页联动（方案 A）**：
   - 建立全局共享时间选择状态（`period` / `anchor` / `end`），顶部导航在「概览 / 明细 / 分类」之间切换时保留当前时间范围，不再重置。
   - 概览页「屏幕时间」卡片右上角快捷切换（今天 / 昨天 / 近7天 / 近30天 / 自定义）直接驱动全局周期，修改任意时间时概览全部卡片同步更新，消除同屏数据打架。
   - 「时段热力」卡片不再被 `localStorage` 永久锁死：跟随全局周期更新，在卡片内切换周期也同步联动整页。
2. **修复选 1 天空白 Bug，补齐「昨天」快捷入口与明确确认交互**：
   - 修复单日选择在「屏幕时间」走按天折线（`n = 1`）导致 SVG 仅输出 `M` 指令、整图空白的问题；单日自动走 24 小时视图，且 `ScreenChart.vue` 底层补齐孤立单点渲染兜底。
   - `RangePicker` 预设栏顶部新增「今天」「昨天」；选择起点后底部显示明确「确定」按钮与引导文案（保留点击第二日直接应用区间的快捷操作）。
   - 顶部 `PeriodNav`（`size="sm"`）补齐「昨天」与「今天」（非今日时显示）快捷按钮，单月日历弹窗底部亦提供「昨天」「今天」直达入口。
3. **分类冷启动体验升级**：
   - Rust 核心 `crates/tai-core/src/cat_io.rs` 新增内置中英文常用分类预设包（应用 7 类、网站 6 类，含通配符规则），支持 `dry_run` 预览与一键套用；绝不覆盖已有分类、规则与已归类记录，不写入虚拟未用应用。
   - 概览「分类」卡片（0 分类空态）与分类页提供「一键套用常用分类」入口，点击预览将新建的分类/规则与即时归类的现有应用/网站数量，确认后一键生效。
4. **修复 6 项实锤界面与功能 Bug**：
   - `AppBump.vue`（应用走势 · 近 8 周）：修复右侧图例上推防重叠时无顶部边界钳制导致第一名被裁切的问题。
   - `insights.ts`（洞察）：实时今日「今天到现在」统一从 `00:00` 起算，消除与屏幕时间/分类/应用排行同屏时长矛盾。
   - `Overview.vue`：「简洁 / 完整」视图开关收进顶部栏标题区，释放 34px 纵向空间给卡片网格。
   - `PeriodNav.vue`：顶栏历史日期状态补齐一键回今天入口。
   - `Settings.vue` & `main.ts`：清理新版概览已废弃的两个无用配置 UI 行（保留配置字段读写以兼容旧版），修复启动页选「网站」却跳到应用列表的问题。
   - `AppRank.vue`：优化窄列下名称与进度条列宽比例，减少应用名过度截断。
5. **性能与内存占用优化（硬盘体积可适当放宽）**：
   - Rust Release Profile 改为 `opt-level = 3`（优先运行性能而非极致体积压缩）。
   - SQLite `cache_size` 调优为 8 MiB + `temp_store = MEMORY`，退出时执行 `PRAGMA optimize`；`Db::release_memory()` 除 `PRAGMA shrink_memory` 外同步清空 Rust 侧 4 份查询内存备忘。
   - 隐藏到托盘时立即将 WebView2 切换为低内存目标（`ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW)`）并尝试挂起（`ICoreWebView2_3::TrySuspend`），同时裁剪主进程工作集（`SetProcessWorkingSetSize`）；后台托盘空闲满 3 分钟（以及 `--selfStart` 开机静默进托盘）自动回收/延迟创建 WebView2 窗口，仅保留纯 Rust 核心常驻（目标托盘长驻总内存降至 ~15–25 MB，相比实测长驻 547 MB 下降 >90%）；点击托盘图标时自动按需重建窗口。
   - 前端：概览简洁模式跳过 18 路 `pageVisits` 与网站时段矩阵查询；概览后台 `state.tick` 实时刷新节流（至少间隔 15s）；隐藏到托盘 15s 后释放前端历史缓存；`iconColor.ts` 复用单个 32×32 canvas。

## 范围

- Rust 核心与桌面壳：
  - `Cargo.toml`
  - `crates/tai-core/src/db.rs`、`crates/tai-core/src/cat_io.rs`
  - `app/src-tauri/tauri.conf.json`、`app/src-tauri/src/lib.rs`、`app/src-tauri/src/page.rs`、`app/src-tauri/src/commands.rs`
- 前端：
  - 新增 `app/src/lib/periodStore.ts`、`app/src/lib/starterCategories.ts`
  - 修改 `app/src/main.ts`、`app/src/lib/api.ts`、`app/src/lib/store.ts`、`app/src/lib/iconColor.ts`
  - 修改 `app/src/components/TopBar.vue`、`app/src/components/PeriodNav.vue`、`app/src/components/RangePicker.vue`
  - 修改 `app/src/pages/Overview.vue`、`app/src/pages/Apps.vue`、`app/src/pages/Categories.vue`、`app/src/pages/Settings.vue`
  - 修改 `app/src/components/overview/ScreenChart.vue`、`app/src/components/overview/HeatCard.vue`、`app/src/components/overview/AppBump.vue`、`app/src/components/overview/AppRank.vue`、`app/src/components/overview/CategoryStrip.vue`、`app/src/components/overview/insights.ts`、`app/src/components/overview/load.ts`、`app/src/components/categories/CatLedger.vue`
  - 同步 `app/locales/zh-CN.json`、`app/locales/en.json`
- 版本、脚本与文档：
  - `VERSION`（`v2.0`）、`Cargo.toml`、`app/package.json`、`app/package-lock.json`、`app/src-tauri/tauri.conf.json`、`extension/chrome/manifest.json`
  - `scripts/package.ps1`（收录 `docs/plan-v2.0.md`）
  - `README.md`、`CHANGELOG.md`、`docs/DEVLOG.md`、`docs/plan-v2.0.md`、`docs/screenshot-v2.0.png`
- 不修改：数据库表结构（保持 C# 1.x 与历史库完全兼容）、采集器与扩展通信协议、NSIS 安装/卸载钩子行为。

## 方案取舍

- **时间联动（采用方案 A）**：采用全局单源 `periodStore.ts` + URL 同步。相比保留卡片独立时间状态，彻底避免同屏数字矛盾，并保证切页体验连贯。
- **WebView2 托盘内存治理（采用两级回收）**：隐藏即刻走低内存目标 + 挂起（瞬时唤醒 < 50 ms），连续隐藏 3 分钟后销毁隐藏窗口（彻底退出 6 个 `msedgewebview2.exe` 进程，下次点击托盘在 ~0.5 s 内重建）。开机 `--selfStart` 时通过 `create: false` 延迟到首次打开窗口再创建 WebView2。在检测到 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`（CDP 调试/性能测量）时自动禁用空闲销毁，避免干扰自动化测试。
- **分类预设（采用 Rust 内置 + `dry_run` 预览 + 用户显式确认）**：复用 `cat_add::Adder` 与 `rules::category_for`，不自动静默修改用户库，也不创建无使用记录的幽灵应用行。

## 基线（2026-12-26，v1.9 本机安装版实测）

| 指标 | v1.9 基线 |
| --- | --- |
| 长期运行进程树总工作集（7 进程，含 WebView2） | 547.0 MB（私有 503.3 MB：host 48.5 / browser 131.0 / gpu 111.0(299 priv) / renderer 180.0） |
| 冷启动 CDP 可用时间（v1.9 3 次中位数） | 718 ms |
| 首屏 JS / CSS（v1.9） | 666,233 B（11 文件）/ 91,250 B |
| 首屏 DOM / JS 堆 / 宿主工作集（v1.9） | 388 / 12,259,599 B / 42,426,368 B |
| 简洁模式可见卡片 / canvas | 4 / 0 |

## 实施步骤

- [x] 编写 `docs/plan-v2.0.md` 并记录 v1.9 性能与内存基线。
- [x] Rust 侧优化：`Cargo.toml` 性能配置、`db.rs` 内存参数与备忘释放、`cat_io.rs` 常用分类预设与单测、`page.rs`/`lib.rs` WebView2 两级内存治理与 `--selfStart` 延迟建窗、`commands.rs` 暴露分类预设命令。
- [x] 前端全局时间源与控件：`periodStore.ts`、`TopBar.vue`、`PeriodNav.vue`、`RangePicker.vue`、`Overview.vue`、`Apps.vue`、`Categories.vue`、`CategoryMembers.vue` 全联动与「昨天」快捷选择、单日渲染修复。
- [x] 前端体验修复：分类一键套用引导、`AppBump.vue` 裁切修复、`insights.ts` 0 点口径统一、`Overview.vue` 视图开关上移、`AppRank.vue` 窄列排版、`Settings.vue` & `main.ts` 死项与启动页修复、前端缓存释放与查询节流、中英文 locale 补齐。
- [x] 校验与实测：`scripts/verify.ps1`、CDP 功能与性能基线实测（含隐藏/托盘内存实测）、截图核对 `docs/screenshot-v2.0.png`。
- [x] 版本升级 `v2.0`，更新文档，运行 `scripts/package.ps1` 并卸载重装验证本机安装版（完整保留 `%LOCALAPPDATA%\KOKATai` 数据）。

## 执行结果

### 1. 构建、单测与端到端 CDP 验收

- `scripts/verify.ps1`：`ALL CHECKS PASSED`；版本 `v2.0 / 2.0.0 / extension 2.0` 一致；locale `2150` 个逻辑键（zh `2150` / en `2355`），占位符括号平衡；`vue-tsc --noEmit && vite build` 通过（1166 modules，1.55s）；`cargo test --workspace` 413 passed（412 `tai-core` 含新增 `starter_categories_dry_run_and_apply_preserves_existing` 与 `release_memory_drops_memos_and_keeps_data` + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- 端到端真实数据副本（5.09 MB 历史库，`TAI_ROOT` 沙箱）CDP 校验全部通过、`errors=[]`：
  - 顶部栏内嵌「简洁 / 完整」开关（`.ov-bar` 移除）与「昨天」快捷按钮；点击「昨天」后全页联动更新并出现「今天」返回按钮。
  - 在「屏幕时间」卡片选择单日 `12/3`：底部实时显示 `12/03 · 1 天（点确定或再选结束日）` 与明确「确定」按钮；确认后顶栏同步为 `12月3日 周四`，主图走 24 小时视图（非空 SVG 折线），切到「明细」与「分类」均保持 `12月3日 周四`。
  - 「应用走势 · 近 8 周」右侧 7 个标签实测 `minRelTop = 7 px`、`minRelBottom = 16 px`，零裁切。
  - 「一键套用常用分类」在真实 0 分类库上先弹出干跑预览（`新增 13 个分类，新增 200 条归类规则，给 73 个应用和 59 个网站归类`），确认后概览分类条立即呈现 6 个彩色分类段（93% 时长归类）。
  - 设置页已移除废弃的概览旧项（`#s-overview` 不存在）。
- 截图 `docs/screenshot-v2.0.png`（1440×900，215,998 B，SHA-256 `c1e51160c7aef6659a62b77e78fa36f64856264257c33ac6f095644503c25941`）已人工核对。

### 2. 性能与内存对比（v1.9 vs v2.0）

| 指标 | v1.9 基线 | v2.0 实测 | 变化 |
| --- | --- | --- | --- |
| 托盘静默/开机自启进程树（`--selfStart` 或空闲 3 分钟回收后） | 547.0 MB 工作集 / 503.3 MB 私有（7 进程） | **6.4 MB 工作集 / 4.3 MB 私有（1 进程）** | **−98.8% 工作集 / −99.1% 私有** |
| 关闭窗口进托盘 6 秒后（WebView2 LOW + TrySuspend + 工作集裁剪） | 无后台降载机制 | 宿主 **37.5 → 2.2 MB（−94.1%）**；进程树 **482.1 → 347.3 MB 工作集（−28.0%）/ 567.7 → 333.0 MB 私有（−41.3%）** | 瞬时释放且保持秒开 |
| 简洁模式冷启动 CDP 可用时间（3 次中位数） | 718 ms | **655 ms**（655 / 608 / 658 ms） | **−63 ms（−8.8%）** |
| 简洁模式宿主 `kokatai.exe` 工作集（3 次中位数） | 42,426,368 B（40.5 MB） | **39,055,360 B（37.2 MB）** | **−3.37 MB（−7.9%）** |
| 简洁模式首屏 JS / CSS | 666,233 B（11 文件）/ 91,250 B | 671,467 B（13 文件）/ 91,448 B | +5.2 KB（+0.79%）/ +198 B |
| 简洁模式 DOM / JS 堆 / 卡片 / canvas | 388 / 12,259,599 B / 4 / 0 | 409 / 12,521,509 B / 4 / 0 | 基本持平（0 canvas 保持） |
| 完整模式冷启动 CDP 可用时间 / 宿主工作集（3 次中位数，8 卡 / 1 canvas） | — | 575 ms / 39,997,440 B（38.1 MB） | — |
| 产物大小（`opt-level = 3` 以体积换速度） | exe 16.28 MiB / setup 5.31 MiB | exe 21.56 MiB / setup 6.73 MiB | 按预期适度放宽 |

### 3. 产物与本机卸载重装验证

- 构建产物：`target/release/kokatai.exe`（22,603,776 B，SHA-256 `0538f744eb46e6c7aaa4117de84d7f9c3834a58aa1fa839b7b6818f672c99ae5`）、`dist/KOKATai-v2.0-windows-x64-setup.exe`（7,061,499 B，SHA-256 `803caa02d500b60c86f2690a4f5a04a6d5a02fc66b58907b6c751bc2c01349bd`）；便携 ZIP 与独立扩展 ZIP 最终校验值以 `dist/*.sha256` 为准。
- 本机卸载重装实测记录见 `docs/DEVLOG.md`（v2.0 章节）。

## 验证方式

- `scripts/verify.ps1` 与 `scripts/verify.ps1 -Artifacts` 全部通过。
- `cargo test --workspace` 含新增 `starter_categories` 与 `release_memory` 单测通过。
- CDP 实测验证：选 1 天（单日）正常渲染 24h 图表且全页联动；「昨天」一键生效；概览 ↔ 明细 ↔ 分类跨页保持时间；`AppBump` 无裁切；洞察与分类时长一致；0 分类引导与预设预览/套用正常；设置页无死项。
- 内存与性能实测：`perf-cdp.mjs --runs 3` 对比 v1.9 基线 + 实测窗口隐藏/托盘回收后总内存树（`kokatai.exe` + `msedgewebview2.exe`）。
- 本机默认卸载 `/S` + 静默重装 `KOKATai-v2.0-windows-x64-setup.exe /S`，核对数据目录完好、版本 2.0.0、WebSocket 仅监听 `127.0.0.1:8908`、扩展正常重连。

## 已知限制

- 后台托盘空闲满 3 分钟后会自动销毁隐藏中的 WebView2 窗口以释放全部浏览器子进程；下次点击托盘图标时会在约 0.5–0.7 秒内按需重建窗口，期间可能短暂看到首页重新加载（历史数据与全局时间选择均不受影响）。
- 检测到 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` 环境变量（CDP 调试或性能测量）或用户关闭托盘图标时，自动禁用 3 分钟空闲销毁，以免打断调试或退出进程。
- 「一键套用常用分类」仅作用于当前已记录且尚未归类的应用与网站，并通过通配符规则覆盖后续新增记录；不会覆写用户已有分类或手工归类结果。
- 性能与内存数据来自本机 Windows 11 + WebView2 实测，不同硬件与使用时长下会有波动；程序与安装包未代码签名，浏览器扩展仍需手动加载。
