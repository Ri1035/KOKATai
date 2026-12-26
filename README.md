<p align="center">
  <img src="app/src-tauri/icons/icon.png" width="112" height="112" alt="KOKATai 图标">
</p>

<h1 align="center">KOKATai</h1>

<p align="center">
  <strong>本地优先的 Windows 时间统计工具</strong><br>
  自动记录前台应用与浏览器网站，把时间花在哪了讲清楚。
</p>

<p align="center">
  <a href="https://github.com/Ri1035/KOKATai/releases/latest"><img src="https://img.shields.io/github/v/release/Ri1035/KOKATai?label=release" alt="最新 Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-orange" alt="Rust + Tauri 2">
</p>

<p align="center">
  <a href="#下载">下载</a> · <a href="#功能">功能</a> · <a href="#数据与隐私">数据与隐私</a> · <a href="#开发">开发</a> · <a href="#文档">文档</a> · <a href="#版本演进">版本演进</a>
</p>

<p align="center">
  <img src="docs/screenshot-v2.1.png" alt="KOKATai v2.1 概览完整视图" width="880">
</p>

<p align="center"><sub>v2.1 概览完整视图：全局时间联动、原生 SVG 渐变屏幕时间图、分类构成与多浏览器扩展监测</sub></p>

## 它是什么

KOKATai 是一个不需要账号、默认不上传数据的桌面时间统计工具。启动后它安静记录前台应用与浏览器当前标签页；关闭窗口后仍可留在系统托盘。需要复盘时，打开概览就能看到今天的时间构成、近 7 天变化和长期趋势。

- **自动记录**：无需手动计时，系统前台窗口切换即自动归类。
- **网站用时**：本地 Chromium 扩展把当前标签页上报到 `ws://127.0.0.1:8908/TaiWebSentry`。
- **单个进程**：采集、SQLite 存储、托盘、界面和本地 WebSocket 服务都在一个 `kokatai.exe` 中。
- **本地数据**：数据库、日志和图标缓存位于 `%LOCALAPPDATA%\KOKATai`。

## 功能

| 模块 | 亮点 |
| --- | --- |
| **概览** | 默认「简洁」视图只展示屏幕时间、洞察、应用排行与分类 4 张核心卡片（原生 SVG 屏幕时间图，0 canvas）；视图开关集成于顶部栏，切换到「完整」可展开全部 8 张卡片。全页与跨页共享单一时间源，支持单日 24 小时视图与「昨天 / 今天」一键切换。 |
| **明细** | 应用与网站历史、单个应用或网站详情、按窗口标题查看，切页自动保持当前时间范围。 |
| **分类** | 应用/网站分类、归类规则、分类导入导出，并提供中英文常用分类一键预览套用（不覆盖已有归类）。 |
| **数据管理** | 按需数据体检、SQLite 压缩、诊断信息保存到文件、备份目录入口。 |
| **设置** | 采集与自启、语言、外观、忽略名单、提醒、自动备份与恢复、旧版导入、任务栏计时/桌面统计、扩展安装说明与目录入口。 |
| **浏览器扩展** | 随程序附带 Chromium Manifest V3 扩展（Chrome / Edge / Brave）；设置 › 网站统计实时展示「扩展已安装在 xx」、连接状态与版本号，断线最多缓存 500 条待补发记录。 |
| **数据迁移** | 支持从旧版 Tai（1.x）或 KOKATai 历史版本导入，导入前自动备份。 |

## 下载

<p align="center">
  <a href="https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-v2.1-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Windows-Setup-2ea44f?style=for-the-badge&logo=windows11&logoColor=white" alt="下载 Windows 安装包"></a>
  <a href="https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-v2.1-windows-x64.zip"><img src="https://img.shields.io/badge/ZIP-Portable-0969da?style=for-the-badge&logo=windows&logoColor=white" alt="下载便携版"></a>
  <a href="https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-extension-v2.1.zip"><img src="https://img.shields.io/badge/Chrome-Extension-4285f4?style=for-the-badge&logo=googlechrome&logoColor=white" alt="下载浏览器扩展"></a>
</p>

> 需要 Windows 10/11 x64 与 WebView2 Runtime。Windows 11 和较新的 Edge 通常已自带；缺失时安装程序会使用官方引导程序联网安装。

### 一键安装（推荐）

从 [Releases](https://github.com/Ri1035/KOKATai/releases/latest) 下载 `KOKATai-v2.1-windows-x64-setup.exe` 并双击运行：

1. 安装程序按当前用户安装到 `%LOCALAPPDATA%\Programs\KOKATai`，不需要管理员权限；开始菜单会出现 KOKATai。
2. 升级时会先让正在运行的 KOKATai 优雅退出，再替换程序文件；历史数据位于 `%LOCALAPPDATA%\KOKATai`，不会被覆盖。
3. 安装程序附带 `extension\chrome` 与 `扩展安装说明.md`。启动后进入 `设置 → 网站统计`，点击「查看说明」或「打开扩展目录」，按步骤在 Chrome / Edge / Brave 中加载扩展。
4. 新安装默认注册当前用户的开机启动（可在设置中关闭）；已有配置保持不变。

发布附件同时提供 `.sha256` 校验文件；下载后可在 PowerShell 中用 `Get-FileHash -Algorithm SHA256 <文件名>` 核对。

<details>
<summary><strong>手动安装（ZIP / 便携）与扩展单独下载</strong></summary>

如果不方便运行安装程序，可下载 `KOKATai-v2.1-windows-x64.zip` 解压，直接运行 `kokatai.exe`；或使用压缩包中的脚本注册到 `%LOCALAPPDATA%\Programs\KOKATai`：

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

脚本会请求正在运行的 KOKATai 优雅退出，将程序、扩展和说明复制到 `%LOCALAPPDATA%\Programs\KOKATai`，注册当前用户启动项并启动程序。可选参数 `-InstallDir`、`-NoStartup`、`-NoStart` 仍可使用。历史数据继续位于 `%LOCALAPPDATA%\KOKATai`。

也可以只下载 `KOKATai-extension-v2.1.zip`，解压后在浏览器的扩展管理页开启开发者模式，选择「加载已解压的扩展程序」，指向解压后的 `chrome` 文件夹。单独下载扩展时，程序仍需安装或运行在本机，并开启网站统计。

</details>

### 优雅退出与升级

```powershell
kokatai.exe --quit
```

已运行的实例会保存窗口位置、停止采集并正常退出（等同于托盘菜单「退出」）。没有实例运行时，命令直接退出，不会启动界面或留下运行标记。

## 数据与隐私

| 项目 | 说明 |
| --- | --- |
| 数据目录 | `%LOCALAPPDATA%\KOKATai`（`Data\data.db`、`Log\`、图标缓存） |
| 采集内容 | 前台应用、窗口标题（按设置记录）、浏览器当前标签页 |
| 网站服务 | `ws://127.0.0.1:8908/TaiWebSentry`，只监听回环地址 |
| 上传 | 默认不上传任何数据；不要求注册账号 |
| 更新检查 | 默认关闭；手动检查时只访问本仓库的 GitHub Release 页面，不自动下载安装 |
| 测试模式 | 设置环境变量 `TAI_ROOT` 可指定数据目录；该模式不注册自启，也不启动扩展端口 |

### 从旧版升级

<details>
<summary><strong>版本迁移与旧版 Tai 导入</strong></summary>

| 起点 | 做法 |
| --- | --- |
| KOKATai v1.5–v2.0 | 直接运行 v2.1 安装程序，程序目录、自启项与历史数据沿用；在浏览器扩展管理页重新加载扩展（2.1）。v2.1 不改数据库结构、采集器或通信协议。 |
| KOKATai v1.0–v1.4 | 覆盖安装并启动，沿用 `%LOCALAPPDATA%\KOKATai`；在浏览器扩展页重新加载扩展即可。 |
| 旧版 Tai（1.x，.NET） | 在 `设置 → 数据 → 导入…` 选择旧版目录或备份文件，可合并或替换；导入前自动备份当前数据。 |
| 手工迁移 | 退出 KOKATai，把旧目录的 `Data`、`AppIcons`、`WebFavicons` 复制到 `%LOCALAPPDATA%\KOKATai\` 后再启动。 |

旧版 Tai 与 KOKATai 都使用 `8908` 端口，同一时间只保留一个记录服务；确认新版正常前保留旧目录与备份。更细的版本说明见 [CHANGELOG.md](CHANGELOG.md) 与 [docs/DEVLOG.md](docs/DEVLOG.md)。

</details>

### 卸载

在 Windows「设置 → 应用」中选择 KOKATai 卸载，或运行安装目录中的 `uninstall.exe`。卸载程序默认只删除程序目录、开始菜单快捷方式和启动项，保留 `%LOCALAPPDATA%\KOKATai` 中的历史数据；勾选「删除应用数据」时才会一并删除这些数据。浏览器中的扩展需要在扩展管理页自行移除。手动安装（ZIP）时可删除 `%LOCALAPPDATA%\Programs\KOKATai`，并删除 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `KOKATai` 值。

## 开发

环境要求：Rust 1.85+、Node.js 20+、npm。

```powershell
# 安装依赖并构建前端
cd app
npm ci
npm run build
cd ..

# 单元测试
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

# 只重新打包已有构建产物（例如只改了文档/脚本）
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1 -SkipBuild
```

`package.ps1` 会调用 `npm run tauri -- build --bundles nsis`，首次使用需要联网下载 NSIS 工具链（Tauri 会缓存到 `%LOCALAPPDATA%\tauri`），完成后自动运行 `scripts\verify.ps1 -Artifacts` 校验产物。产物位于 `dist\`：

- `KOKATai-v2.1-windows-x64-setup.exe`：Windows 安装包
- `KOKATai-v2.1-windows-x64.zip`：便携/手动安装包
- `KOKATai-extension-v2.1.zip`：独立扩展包
- 以上文件各自的 `.sha256` 校验文件

<details>
<summary><strong>目录结构</strong></summary>

```text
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

</details>

版本使用 `v主版本.次版本`（例如 `v2.1`），内部构建号使用 `2.1.0`；每次发布同步更新 `VERSION`、Cargo、npm、Tauri 与扩展清单。

## 版本演进

<details>
<summary><strong>从 v1.3 到 v2.1：主要演进记录</strong></summary>

| 版本 | 重点 |
| --- | --- |
| v1.3 | 新猫形图标；竞品调研与概览简化方案；README 与开发文档体系化。 |
| v1.4 | 概览默认「简洁」4 卡、「完整」8 卡；收起卡片不挂载，减少首屏工作量。 |
| v1.5 | 拆分 ECharts 模块；完整模式专属图表按需加载。 |
| v1.6 | NSIS 一键安装器；内置 Chromium 扩展与安装说明；设置页提供扩展入口。 |
| v1.7 | 屏幕时间图改为原生 SVG：简洁首屏 0 个 canvas，不加载 Chart 分块，初始 JS 从 1,170,343 B 降到 664,962 B（−43.2%）。 |
| v1.8 | 设置 › 数据加入按需数据体检、SQLite 压缩、诊断保存与备份目录入口。 |
| v1.9 | 1.x 功能冻结收官：数据体检/压缩/诊断保存的即时反馈；新增 `verify.ps1` 与 `perf-cdp.mjs`，复测首屏性能并收口分发校验。 |
| v2.0 | 全局单一时间源与跨页联动、修复选 1 天空白与新增「昨天」快捷选择、一键套用常用分类预设、6 项界面/口径修复、Rust 性能配置与 WebView2 两级后台内存治理（托盘静默常驻 6.4 MB，较 v1.9 下降 98.8%）。 |
| v2.1 | 多浏览器扩展三层监测（设置 › 网站统计直观展示「扩展已安装在 xx」、在线状态与版本号），以及亮/暗双主题卡片层次与原生 SVG 渐变等 5 项轻量视觉抛光（零新增依赖、内存零回退）。 |

性能与内存口径：本机 WebView2 CDP 冷启动 3 次中位数；v2.1 简洁首屏 CDP 可用时间 625 ms、宿主工作集 37.2 MB、4 张卡片 / 0 canvas；开机 `--selfStart` 或关闭窗口在托盘空闲 3 分钟后仅保留纯 Rust 核心（6.1 MB 工作集 / 4.1 MB 私有内存）。详细记录与限制见 [docs/plan-v2.1.md](docs/plan-v2.1.md) 与 [docs/plan-v2.0.md](docs/plan-v2.0.md)。

</details>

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
| [docs/plan-v2.0.md](docs/plan-v2.0.md) | v2.0 全局时间联动、常用分类预设、Bug 修复与 Rust/WebView2 内存治理计划及验收 |
| [docs/plan-v2.1.md](docs/plan-v2.1.md) | v2.1 多浏览器扩展三层监测与轻量 UI/图表美化计划及验收 |
| [扩展安装说明.md](扩展安装说明.md) | 浏览器扩展安装、更新、多浏览器、排查与卸载步骤 |
| [KOKATai-重写方案.md](KOKATai-重写方案.md) | 重写范围、架构与验收记录 |

## 已知限制

- 安装包与程序未做代码签名，首次运行可能触发 Windows SmartScreen 提示。
- 浏览器扩展需要按说明在 Chrome / Edge / Brave 中手动加载（尚未上架扩展商店）；KOKATai 未运行时，扩展只会缓存待补发记录，不会直接入库。
- 旧版数据中可能存在旧安装目录的网站图标绝对路径，迁移后部分图标可能缺失，不影响时长统计。
- 统计规则、闲置判定与历史数据口径沿用 Tai 核心；旧版 Tai 留下的历史总量差异保留在旧库中。
- 简洁/完整视图选择保存在本机 WebView 存储中，不写入 SQLite，也不会随数据备份或导入迁移。
- 简洁视图的屏幕时间图使用原生 SVG，简洁首屏不加载 ECharts：v2.1 实测首屏 JS 673,167 B（13 个文件）、0 个 canvas、4 张卡片，CDP 可用时间 625 ms；完整模式的月度图、设置页和图表库仍使用 ECharts，并在切换或进入相应页面时按需加载。原生 SVG 支持鼠标/触控悬浮与点击，不提供键盘逐点导航。窗口在托盘空闲满 3 分钟后会自动销毁隐藏中的 WebView2 窗口以释放内存，下次点击托盘需约 0.5–0.7 秒重建界面。性能数据来自本机 WebView2 实测，未覆盖所有硬件与冷启动场景。
- 数据体检使用 SQLite `quick_check(1)` 做快速检查，不逐行校验所有索引；压缩数据库会在后台持有写锁执行 `VACUUM`，采集写入会短暂等待，正在进行的备份/导入结束后再执行。v1.9 的体检时间/耗时、压缩前后大小与诊断保存路径是页面会话内反馈，刷新或重启后不显示（数据与文件本身已写入）；保存后的长路径省略与窄窗布局用合成路径验证，系统保存对话框的选择过程未做人工交互测试。

## 许可与上游

- 本项目：[MIT](LICENSE)。
- 上游项目：[Tai](https://github.com/woijfwefw/Tai)，MIT，Copyright (c) 2022 Plan shit。
- 核心固定自 Tai 2.5.0（commit `70a6505`）；主要本地化适配集中在 `app/`、`crates/tai-core/` 的品牌、数据目录、更新源与自定义协议打包配置。
- 图标为 KOKATai 自有素材，应用图标、favicon、界面 Logo 与扩展图标使用同一套母版生成。
