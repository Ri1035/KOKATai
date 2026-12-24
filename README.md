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

![KOKATai 主界面](docs/screenshot-v1.5.png)

## 它是什么

KOKATai 是一个不依赖账号、默认不上传数据的桌面时间统计工具。打开后它安静地记录前台应用和浏览器网站，关掉窗口后继续留在系统托盘；需要复盘时，再看今天的构成、近 7 天变化和长期趋势。

- **自动记录**：无需手动按计时器，应用切换由系统前台窗口跟踪。
- **网站用时**：通过本地扩展把当前标签页上报到回环地址 `ws://127.0.0.1:8908/TaiWebSentry`。
- **一个进程**：采集、SQLite 存储、托盘、界面和本地 WebSocket 服务都在单个 `kokatai.exe` 中。
- **本地数据**：数据库、日志和图标缓存位于 `%LOCALAPPDATA%\KOKATai`。

## 功能特性

| 模块 | 能做什么 |
| --- | --- |
| 概览 | 默认“简洁”视图只展示屏幕时间、洞察、应用排行与分类 4 张核心卡片；点击上方“完整”可恢复全部 8 张卡片（含时段热力、网站树图、近 8 周走势与近 12 月对比），所有交互与数据保留 |
| 明细 | 应用与网站历史、单个应用或网站详情、按窗口标题查看 |
| 分类 | 应用/网站分类、归类规则、分类导入导出 |
| 设置 | 采集与自启、语言、外观、忽略名单、提醒、备份与恢复、旧版导入、任务栏计时/桌面统计 |
| 浏览器扩展 | Chrome / Edge Manifest V3；断线时最多缓存 500 条待补发记录，重连后按顺序发送 |
| 数据迁移 | 支持从旧版 Tai（1.x）或 KOKATai 历史版本导入，导入前自动备份 |

> v1.4 起概览默认简洁；简洁模式下不挂载被收起的图表组件，切到完整模式时按需加载。设计取舍见 [docs/overview-plan-v1.3.md](docs/overview-plan-v1.3.md)，实施与验收见 [docs/plan-v1.4.md](docs/plan-v1.4.md)。v1.5 进一步拆分 ECharts 模块：简单模式首屏加载的 JS 从约 1,408 KiB 降到约 1,143 KiB（约 -19%），完整模式专属图表与 ECharts 扩展模块只在切换后加载；测量口径与结果见 [docs/plan-v1.5.md](docs/plan-v1.5.md)。

## 快速开始

### 安装版（推荐）

解压发布压缩包后，在解压目录打开 PowerShell：

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

脚本会请求正在运行的 KOKATai 优雅退出，将程序和文档复制到 `%LOCALAPPDATA%\Programs\KOKATai`，注册当前用户启动项并启动程序。历史数据位于 `%LOCALAPPDATA%\KOKATai`，升级不会覆盖。

可选参数：

```powershell
# 自定义安装目录
powershell -ExecutionPolicy Bypass -File .\install.ps1 -InstallDir "D:\Apps\KOKATai"

# 不注册开机自启 / 安装后不启动
powershell -ExecutionPolicy Bypass -File .\install.ps1 -NoStartup -NoStart
```

需要 Windows 10/11 x64 与 WebView2 Runtime（Windows 11 和较新的 Edge 通常已自带）。

### 便携运行

1. 运行 `kokatai.exe`。
2. 打开 `chrome://extensions` 或 `edge://extensions`，开启开发者模式，选择“加载已解压的扩展程序”，指向 `extension/chrome`。
3. 从旧版本升级扩展时，在扩展卡片上点击“重新加载”。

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

- **KOKATai v1.4 → v1.5**：覆盖安装并启动，沿用同一数据目录；扩展版本同步到 1.5，在扩展页面重新加载即可。本版只改概览资源加载与打包，不改数据库结构或通信协议。
- **KOKATai v1.3 → v1.4**：覆盖安装并启动，沿用同一数据目录；扩展版本同步到 1.4，重新加载即可。概览默认进入简洁视图，选择会记在本机。
- **KOKATai v1.2 → v1.3**：覆盖安装并启动，沿用同一数据目录；重新加载浏览器扩展以应用新图标和修复。
- **KOKATai v1.0 / v1.1 → 最新版**：直接覆盖安装，历史记录与设置保留。
- **旧版 Tai（1.x，.NET）**：在设置页“数据 → 导入…”选择旧版目录或备份文件，可合并或替换；导入前自动备份当前数据。
- 也可以手工把旧数据目录中的 `Data`、`AppIcons`、`WebFavicons` 复制到 `%LOCALAPPDATA%\KOKATai\` 后再启动。
- 旧版 Tai 与新版都使用 `8908` 端口，同一时间只保留一个记录服务；确认新版正常前保留旧目录与备份。

### 卸载

在托盘菜单退出 KOKATai，删除 `%LOCALAPPDATA%\Programs\KOKATai`，并在 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 中删除 `KOKATai` 值。历史数据目录是否删除由你决定。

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

# 独立 Release 构建（custom-protocol 会把前端资源嵌入 exe）
cargo build --release -p kokatai-app --features custom-protocol

# 打包 zip + SHA256
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

产物位于 `target\release\kokatai.exe` 或 `dist\KOKATai-v1.5-windows-x64.zip`。

### 目录结构

```
app/                    Vue 3 + Tauri 2 桌面端
  src/                  前端页面与组件
  src-tauri/            Tauri 壳、命令、托盘与资源
crates/tai-core/        采集、SQLite 数据层、分类与 WebSocket 服务
extension/chrome/       Chrome / Edge 扩展
scripts/                打包与安装脚本
docs/                   开发日志、截图与方案文档
reference/              上游源码（不参与发布包）
```

版本使用 `v主版本.次版本`（例如 `v1.5`），内部构建号使用 `1.5.0`；每次发布同步更新 `VERSION`、Cargo、npm、Tauri 与扩展清单。变更记录见 [CHANGELOG.md](CHANGELOG.md)，开发记录见 [docs/DEVLOG.md](docs/DEVLOG.md)。

## 文档

| 文档 | 内容 |
| --- | --- |
| [CHANGELOG.md](CHANGELOG.md) | 每个版本的变更与已知问题 |
| [docs/DEVLOG.md](docs/DEVLOG.md) | 实现、测试、构建与发布记录 |
| [docs/research-v1.3.md](docs/research-v1.3.md) | 自动时间追踪产品竞品调研 |
| [docs/overview-plan-v1.3.md](docs/overview-plan-v1.3.md) | 概览页简化方案（v1.4 已落地简洁/完整切换的最小实现） |
| [docs/plan-v1.4.md](docs/plan-v1.4.md) | v1.4 概览简洁视图的迭代计划、取舍与验证方式 |
| [docs/plan-v1.5.md](docs/plan-v1.5.md) | v1.5 首屏资源优化、测量基线、实现与验收记录 |
| [KOKATai-重写方案.md](KOKATai-重写方案.md) | 重写范围、架构与验收记录 |

## 已知限制

- 发布包为未签名的便携目录 + PowerShell 安装脚本，首次运行可能触发 Windows SmartScreen 提示。
- 网站统计依赖手动加载的扩展；KOKATai 未运行时，扩展只会缓存待补发记录，不会直接入库。
- 旧版数据中可能存在旧安装目录的网站图标绝对路径，迁移后部分图标可能缺失，不影响时长统计。
- 统计规则、闲置判定与历史数据口径沿用 Tai 核心；旧版 Tai 留下的历史总量差异保留在旧库中。
- 简洁/完整视图选择保存在本机 WebView 存储中，不写入 SQLite，也不会随数据备份或导入迁移。
- 简洁视图的屏幕时间折线图仍使用 ECharts 基础运行块（约 511 KB），首屏 JS 的其余体积主要是该块与应用入口；完整模式专属图表模块按需加载。性能数据来自本机 WebView2 的 CDP 采样，未覆盖所有硬件与冷启动场景。

## 许可与上游

- 本项目：[MIT](LICENSE)。
- 上游项目：[Tai](https://github.com/woijfwefw/Tai)，MIT，Copyright (c) 2022 Plan shit。
- 核心固定自 Tai 2.5.0（commit `70a6505`）；主要本地化适配集中在 `app/`、`crates/tai-core/` 的品牌、数据目录、更新源与自定义协议打包配置。
- 图标为 KOKATai 自有素材，应用图标、favicon、界面 Logo 与扩展图标使用同一套母版生成。
