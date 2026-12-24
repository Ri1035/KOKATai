<p align="center">
  <img src="app/src-tauri/icons/icon.png" width="112" height="112" alt="KOKATai icon">
</p>

<h1 align="center">KOKATai</h1>

<p align="center">
  <strong>本地优先的 Windows 电脑用量统计工具</strong><br>
  自动记录前台应用与浏览器网站，把时间花在哪了讲清楚。
</p>

<p align="center">
  <a href="https://github.com/Ri1035/KOKATai/releases"><img src="https://img.shields.io/github/v/release/Ri1035/KOKATai?label=release" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6" alt="Platform">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri%202-orange" alt="Rust and Tauri 2">
</p>

![KOKATai 主界面](docs/screenshot-v1.9.png)

## 它是什么

KOKATai 是一个不依赖账号、默认不上传数据的桌面时间统计工具。打开后它安静地记录前台应用和浏览器网站，关掉窗口后继续留在系统托盘；需要复盘时，再看今天的构成、近 7 天变化和长期趋势。

- **自动记录**：无需手动按计时器，应用切换由系统前台窗口跟踪。
- **网站用时**：通过本地扩展把当前标签页上报到回环地址 `ws://127.0.0.1:8908/TaiWebSentry`。
- **一个进程**：采集、SQLite 存储、托盘、界面和本地 WebSocket 服务都在单个 `kokatai.exe` 中。
- **本地数据**：数据库、日志和图标缓存位于 `%LOCALAPPDATA%\KOKATai`。

## 功能特性

| 模块 | 能做什么 |
| --- | --- |
| 概览 | 默认“简洁”视图只展示屏幕时间、洞察、应用排行与分类 4 张核心卡片；屏幕时间图使用原生 SVG，不加载 ECharts；点击上方“完整”可恢复全部 8 张卡片（含时段热力、网站树图、近 8 周走势与近 12 月对比），所有交互与数据保留 |
| 明细 | 应用与网站历史、单个应用或网站详情、按窗口标题查看 |
| 分类 | 应用/网站分类、归类规则、分类导入导出 |
| 设置 | 采集与自启、语言、外观、忽略名单、提醒、备份与恢复、数据体检与压缩、诊断保存、旧版导入、任务栏计时/桌面统计、扩展安装说明与目录入口 |
| 浏览器扩展 | 随程序附带 Chromium Manifest V3 扩展（Chrome / Edge / Brave）；设置页可查看安装说明、打开扩展目录或下载独立扩展包；断线时最多缓存 500 条待补发记录，重连后按顺序发送 |
| 数据迁移 | 支持从旧版 Tai（1.x）或 KOKATai 历史版本导入，导入前自动备份 |

> v1.4 起概览默认简洁；简洁模式下不挂载被收起的图表组件，切到完整模式时按需加载。设计取舍见 [docs/overview-plan-v1.3.md](docs/overview-plan-v1.3.md)，实施与验收见 [docs/plan-v1.4.md](docs/plan-v1.4.md)。v1.5 进一步拆分 ECharts 模块：简单模式首屏加载的 JS 从约 1,408 KiB 降到约 1,143 KiB（约 -19%），完整模式专属图表与 ECharts 扩展模块只在切换后加载；测量口径与结果见 [docs/plan-v1.5.md](docs/plan-v1.5.md)。v1.6 提供标准 Windows 安装包、内置扩展与安装说明，详见 [docs/plan-v1.6.md](docs/plan-v1.6.md)。v1.7 将概览的屏幕时间图改为原生 SVG：简洁首屏 0 个 ECharts canvas、不加载 Chart 分块，初始 JS 从 1,170,343 B 降到 664,962 B（−43.2%），悬停提示、按小时点击与日/周/月视图保持；详见 [docs/plan-v1.7.md](docs/plan-v1.7.md)。v1.8 在设置 › 数据加入按需数据体检、SQLite 压缩、诊断保存与备份目录入口；不改数据库 schema、采集器与扩展协议，详见 [docs/plan-v1.8.md](docs/plan-v1.8.md)。v1.9 是 1.x 的功能冻结收官版：补齐设置 › 数据区的体检时间/耗时、压缩前后大小与诊断保存路径反馈，加入可复用的 `verify.ps1` / `perf-cdp.mjs` 完成验证与性能收口；不新增功能模块、不改数据库/采集/扩展协议，详见 [docs/plan-v1.9.md](docs/plan-v1.9.md)。

## 快速开始

### 一键安装（推荐）

从 [Releases](https://github.com/Ri1035/KOKATai/releases/latest) 下载 `KOKATai-v1.9-windows-x64-setup.exe` 并双击运行：

1. 安装程序按当前用户安装到 `%LOCALAPPDATA%\Programs\KOKATai`，不需要管理员权限；开始菜单会出现 KOKATai。
2. 升级时会先让正在运行的 KOKATai 优雅退出，再替换程序文件；历史数据位于 `%LOCALAPPDATA%\KOKATai`，不会被覆盖。
3. 安装程序附带 `extension\chrome`、`扩展安装说明.md` 和本说明。启动后进入 `设置 → 网站统计`，点击“扩展安装说明”或“打开扩展目录”，按步骤在 Chrome / Edge / Brave 中加载扩展。
4. 新安装默认注册当前用户的开机启动（可在设置中关闭）；已有配置保持不变。

需要 Windows 10/11 x64 与 WebView2 Runtime（Windows 11 和较新的 Edge 通常已自带；缺失时安装程序使用官方引导程序联网安装）。

### 手动安装（ZIP / 便携）

如果不方便运行安装程序，可下载 `KOKATai-v1.9-windows-x64.zip` 解压，直接运行 `kokatai.exe`；或使用压缩包中的脚本注册到 `%LOCALAPPDATA%\Programs\KOKATai`：

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

脚本会请求正在运行的 KOKATai 优雅退出，将程序、扩展和说明复制到 `%LOCALAPPDATA%\Programs\KOKATai`，注册当前用户启动项并启动程序。可选参数 `-InstallDir`、`-NoStartup`、`-NoStart` 仍可使用。历史数据继续位于 `%LOCALAPPDATA%\KOKATai`。

也可以只下载 `KOKATai-extension-v1.9.zip`，解压后在浏览器的扩展管理页开启开发者模式，选择“加载已解压的扩展程序”，指向解压后的 `chrome` 文件夹。单独下载扩展时，程序仍需安装或运行在本机，并开启网站统计。

### 优雅退出与升级

```powershell
kokatai.exe --quit
```

已运行的实例会保存窗口位置、停止采集并正常退出（等同于托盘菜单“退出”）。没有实例运行时，命令直接退出，不会启动界面或留下运行标记。

## 数据与隐私

| 项目 | 说明 |
| --- | --- |
| 数据目录 | `%LOCALAPPDATA%\KOKATai`（`Data\data.db`、`Log\`、图标缓存） |
| 采集内容 | 前台应用、窗口标题（按设置记录）、浏览器当前标签页 |
| 网站服务 | `ws://127.0.0.1:8908/TaiWebSentry`，只监听回环地址 |
| 上传 | 默认不上传任何数据；不要求注册账号 |
| 更新检查 | 默认关闭；手动检查时只访问本仓库的 GitHub Release 页面，不自动下载安装 |
| 测试模式 | 设置环境变量 `TAI_ROOT` 可指定数据目录；该模式不注册自启，也不启动扩展端口 |

### 从旧版迁移

- **KOKATai v1.8 → v1.9**：运行新版安装程序即可，程序目录、自启项和历史数据都会沿用；扩展版本为 1.9，在浏览器扩展管理页点击“重新加载”。本版只补齐设置页数据区的操作反馈并收口验证/打包脚本，不改数据库结构、采集器或通信协议。v1.9 为 1.x 收官版本，之后仅在明确 bug 或新需求时维护。
- **KOKATai v1.7 → v1.8**：运行新版安装程序即可，程序目录、自启项和历史数据都会沿用；扩展版本为 1.8，在浏览器扩展管理页点击“重新加载”。本版只新增设置页的数据体检、数据库压缩、诊断保存与备份目录入口，不改数据库结构或通信协议。
- **KOKATai v1.6 → v1.7**：运行新版安装程序即可，程序目录、自启项和历史数据都会沿用；安装后扩展版本为 1.7，在浏览器扩展管理页点击“重新加载”。本版只改概览屏幕时间图的渲染方式，不改数据库结构或通信协议。
- **KOKATai v1.5 → v1.6**：运行 v1.6 安装程序即可；安装后扩展版本为 1.6，在浏览器扩展管理页点击“重新加载”。本版新增扩展说明/目录入口，不改数据库结构或通信协议。
- **KOKATai v1.4 → v1.5**：覆盖安装并启动，沿用同一数据目录；扩展版本同步到 1.5，在扩展页面重新加载即可。本版只改概览资源加载与打包，不改数据库结构或通信协议。
- **KOKATai v1.3 → v1.4**：覆盖安装并启动，沿用同一数据目录；扩展版本同步到 1.4，重新加载即可。概览默认进入简洁视图，选择会记在本机。
- **KOKATai v1.2 → v1.3**：覆盖安装并启动，沿用同一数据目录；重新加载浏览器扩展以应用新图标和修复。
- **KOKATai v1.0 / v1.1 → 最新版**：直接覆盖安装，历史记录与设置保留。
- **旧版 Tai（1.x，.NET）**：在设置页“数据 → 导入…”选择旧版目录或备份文件，可合并或替换；导入前自动备份当前数据。
- 也可以手工把旧数据目录中的 `Data`、`AppIcons`、`WebFavicons` 复制到 `%LOCALAPPDATA%\KOKATai\` 后再启动。
- 旧版 Tai 与新版都使用 `8908` 端口，同一时间只保留一个记录服务；确认新版正常前保留旧目录与备份。

### 卸载

在 Windows“设置 → 应用”中选择 KOKATai 卸载，或运行安装目录中的 `uninstall.exe`。卸载程序默认只删除程序目录、开始菜单快捷方式和启动项，保留 `%LOCALAPPDATA%\KOKATai` 中的历史数据；勾选“删除应用数据”时才会一并删除这些数据。浏览器中的扩展需要自行在扩展管理页移除。手动安装（ZIP）时可删除 `%LOCALAPPDATA%\Programs\KOKATai`，并删除 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `KOKATai` 值。

## 开发

环境要求：Rust 1.85+、Node.js 20+、npm。

```powershell
# 前端
cd app
npm ci
npm run build
cd ..

# 测试
cargo test --workspace
node --test extension\tests\service-worker.test.mjs

# 全套校验：版本、语言文案、前端构建、Rust 与扩展测试
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1

# 额外校验 dist 下三类产物：SHA-256、ZIP 内容与 exe 版本
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1 -Artifacts

# 首屏性能基线（先退出正在运行的 KOKATai；默认测量 target\release\kokatai.exe）
node scripts\perf-cdp.mjs --runs 3 --json "$env:TEMP\kokatai-perf.json"

# 独立 Release 构建（custom-protocol 会把前端资源嵌入 exe）
cargo build --release -p kokatai-app --features custom-protocol

# 构建前端、NSIS 安装包、便携 ZIP、独立扩展 ZIP 并生成 SHA256
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1

# 只重新打包已有构建产物（例如修改了文档/脚本）
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1 -SkipBuild
```

`package.ps1` 会调用 `npm run tauri -- build --bundles nsis`，首次使用需要联网下载 NSIS 工具链（Tauri 会缓存到 `%LOCALAPPDATA%\tauri`），完成后自动运行 `scripts\verify.ps1 -Artifacts` 校验产物。产物位于 `dist\`：`KOKATai-v1.9-windows-x64-setup.exe`（安装包）、`KOKATai-v1.9-windows-x64.zip`（便携/手动安装包）、`KOKATai-extension-v1.9.zip`（独立扩展包）及各自 `.sha256`。

### 目录结构

```
app/                    Vue 3 + Tauri 2 桌面端
  src/                  前端页面与组件
  src-tauri/            Tauri 壳、命令、托盘与资源
    nsis/               锁定的 NSIS 安装模板与安装钩子
crates/tai-core/        采集、SQLite 数据层、分类与 WebSocket 服务
extension/chrome/       Chrome / Edge / Brave 扩展
扩展安装说明.md          随安装包分发的扩展加载与排查说明
scripts/                打包、安装、校验与性能基线脚本
docs/                   开发日志、截图与方案文档
reference/              上游源码（不参与发布包）
```

版本使用 `v主版本.次版本`（例如 `v1.9`），内部构建号使用 `1.9.0`；每次发布同步更新 `VERSION`、Cargo、npm、Tauri 与扩展清单。v1.9 是 1.x 的功能冻结收官版本，之后只在明确 bug 或新需求时维护。变更记录见 [CHANGELOG.md](CHANGELOG.md)，开发记录见 [docs/DEVLOG.md](docs/DEVLOG.md)。

## 文档

| 文档 | 内容 |
| --- | --- |
| [CHANGELOG.md](CHANGELOG.md) | 每个版本的变更与已知问题 |
| [docs/DEVLOG.md](docs/DEVLOG.md) | 实现、测试、构建与发布记录 |
| [docs/research-v1.3.md](docs/research-v1.3.md) | 自动时间追踪产品竞品调研 |
| [docs/overview-plan-v1.3.md](docs/overview-plan-v1.3.md) | 概览页简化方案（v1.4 已落地简洁/完整切换的最小实现） |
| [docs/plan-v1.4.md](docs/plan-v1.4.md) | v1.4 概览简洁视图的迭代计划、取舍与验证方式 |
| [docs/plan-v1.5.md](docs/plan-v1.5.md) | v1.5 首屏资源优化、测量基线、实现与验收记录 |
| [docs/plan-v1.6.md](docs/plan-v1.6.md) | v1.6 一键安装包、内置扩展与设置入口计划及验收 |
| [docs/plan-v1.7.md](docs/plan-v1.7.md) | v1.7 屏幕时间图原生 SVG 轻量化、测量与验收 |
| [docs/plan-v1.8.md](docs/plan-v1.8.md) | v1.8 数据体检、数据库压缩、诊断保存与备份目录入口计划及验收 |
| [docs/plan-v1.9.md](docs/plan-v1.9.md) | v1.9 1.x 收官：数据区反馈、验证/性能脚本与交付收口计划及验收 |
| [扩展安装说明.md](扩展安装说明.md) | 浏览器扩展安装、更新、多浏览器、排查与卸载步骤 |
| [KOKATai-重写方案.md](KOKATai-重写方案.md) | 重写范围、架构与验收记录 |

## 已知限制

- 安装包与程序未做代码签名，首次运行可能触发 Windows SmartScreen 提示。
- 浏览器扩展需要按说明在 Chrome / Edge / Brave 中手动加载（尚未上架扩展商店）；KOKATai 未运行时，扩展只会缓存待补发记录，不会直接入库。
- 旧版数据中可能存在旧安装目录的网站图标绝对路径，迁移后部分图标可能缺失，不影响时长统计。
- 统计规则、闲置判定与历史数据口径沿用 Tai 核心；旧版 Tai 留下的历史总量差异保留在旧库中。
- 简洁/完整视图选择保存在本机 WebView 存储中，不写入 SQLite，也不会随数据备份或导入迁移。
- 简洁视图的屏幕时间图已使用原生 SVG，简洁首屏不加载 ECharts：v1.9 复测首屏 JS 666,233 B（11 个文件）、0 个 canvas、4 张卡片，与 v1.8 基线（JS 666,060 B、CSS 91,250 B）基本持平；完整模式的月度图、设置页和图表库仍使用 ECharts，并在切换或进入相应页面时按需加载。原生 SVG 支持鼠标/触控悬浮与点击，不提供键盘逐点导航。性能数据来自本机 WebView2 的 CDP 冷启动 3 次中位数，未覆盖所有硬件与冷启动场景。
- 数据体检使用 SQLite `quick_check(1)` 做快速检查，不逐行校验所有索引；压缩数据库会在后台持有写锁执行 `VACUUM`，采集写入会短暂等待，正在进行的备份/导入结束后再执行。v1.9 的体检时间/耗时、压缩前后大小与诊断保存路径是页面会话内反馈，刷新或重启后不显示（数据与文件本身已写入）；保存后的长路径省略与窄窗布局用合成路径验证，系统保存对话框的选择过程未做人工交互测试。

## 许可与上游

- 本项目：[MIT](LICENSE)。
- 上游项目：[Tai](https://github.com/woijfwefw/Tai)，MIT，Copyright (c) 2022 Plan shit。
- 核心固定自 Tai 2.5.0（commit `70a6505`）；主要本地化适配集中在 `app/`、`crates/tai-core/` 的品牌、数据目录、更新源与自定义协议打包配置。
- 图标为 KOKATai 自有素材，应用图标、favicon、界面 Logo 与扩展图标使用同一套母版生成。
