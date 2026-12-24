# KOKATai

本地优先的 Windows 电脑用量统计工具：记录前台应用与浏览器网站的使用时长，提供总览、趋势、分类、提醒与导入导出。

![KOKATai 主界面](docs/screenshot-v1.2.png)

KOKATai 基于开源项目 [Tai](https://github.com/woijfwefw/Tai) 2.5.0（MIT）的 Rust 核心与桌面端实现，完成界面、品牌、数据目录、更新源与安装方式的本地化适配，并保留上游许可声明。

## 当前版本

- 版本见根目录 `VERSION`，当前为 `v1.2`；扩展版本为 `1.2`。
- 单个 `kokatai.exe` 同时包含采集、存储、托盘、图表界面与本地 WebSocket 服务。
- `extension/chrome`：Chrome / Edge 网页用时扩展（Manifest V3，申请 `tabs`、`storage`、`alarms` 权限；待补发记录只保存在浏览器本地）。

## 功能

- 概览：今日屏幕时间、应用/网站排行、时段热力、应用趋势、月度对比。
- 明细：应用与网站历史、单个应用或网站详情、按窗口标题查看。
- 分类：应用/网站分类、归类规则、导入导出分类。
- 设置：采集与自启、语言、外观、忽略名单、提醒、备份与恢复、旧版导入、实时显示（任务栏计时/桌面统计）。
- 关闭主窗口后继续在托盘运行；托盘菜单可暂停记录、显示实时组件或退出。

## 安装与运行

### 推荐：PowerShell 安装

解压发布压缩包后，在解压目录打开 PowerShell：

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

脚本会：

1. 先请求正在运行的 `kokatai.exe` 优雅退出（v1.2+ 支持 `--quit`），超时再强制结束；同时清理 v1.0 的后台服务 `kokataid.exe`；
2. 将程序、文档与扩展复制到 `%LOCALAPPDATA%\Programs\KOKATai`；
3. 注册当前用户启动项：`"<安装目录>\kokatai.exe" --selfStart`；
4. 启动 KOKATai。自启动时只显示托盘，手动启动时会显示主窗口。

参数：`-InstallDir <目录>` 自定义安装目录；`-NoStartup` 不注册自启；`-NoStart` 安装后不立即启动。重复运行脚本用于升级，历史数据保存在 `%LOCALAPPDATA%\KOKATai`，不会被覆盖。

### 便携运行

1. 直接运行 `kokatai.exe`。
2. 打开 `chrome://extensions` 或 `edge://extensions`，开启开发者模式，选择“加载已解压的扩展程序”，指向 `extension/chrome`。从 v1.1 升级扩展时，在扩展卡片上点击“重新加载”。
3. 数据默认保存在 `%LOCALAPPDATA%\KOKATai`。

需要 Windows 10/11 x64 与 WebView2 Runtime（Windows 11 与新版 Edge 通常已自带）。

### 优雅退出与升级

运行 `kokatai.exe --quit` 会让已运行的实例保存窗口位置、停止采集并正常退出（等价于托盘“退出”）。没有实例运行时，该命令直接退出，不会启动界面或留下运行标记。安装与打包脚本会先尝试这种方式，再处理遗留进程。

### 从旧版 Tai / KOKATai v1.0 迁移

- **KOKATai v1.1 → v1.2**：覆盖安装并启动，沿用同一个数据目录，历史记录与设置保留；重新加载浏览器扩展以启用队列持久化与断线重连。
- **KOKATai v1.0 → v1.2**：直接覆盖安装并启动，沿用同一个数据目录，历史记录与设置保留。
- **旧版 Tai（1.x，.NET）**：在设置页“数据 → 导入…”中选择旧版目录或备份文件，可选择“合并”或“替换”；导入前自动备份当前数据，并可一并处理旧版自启项。
- 也可以手工复制旧数据目录中的 `Data`、`AppIcons`、`WebFavicons` 到 `%LOCALAPPDATA%\KOKATai\`，再启动 KOKATai。
- 旧版 Tai 与扩展都使用 `8908` 端口，同一时间只保留一个记录服务；确认新版正常前保留旧目录与备份。

### 卸载

在设置页退出 KOKATai，删除 `%LOCALAPPDATA%\Programs\KOKATai`，并在 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 中删除 `KOKATai` 值。历史数据位于 `%LOCALAPPDATA%\KOKATai`，是否删除自行决定。

## 数据与网络

- 应用用时由 Tai 核心的前台窗口跟踪器记录；窗口标题在首次启动提示后按设置记录，不记录标题的应用可在设置中配置。
- 网站用时由扩展上报到 `ws://127.0.0.1:8908/TaiWebSentry`，服务只监听回环地址。断线期间最多保留 500 条待补发记录在浏览器 `chrome.storage.local` 中，重连后按顺序补发；service worker 被回收后由 `chrome.alarms` 唤醒重连。
- 数据与日志保存在 `%LOCALAPPDATA%\KOKATai`（`Data\data.db`、`Log\`、图标缓存）；默认不上传任何数据。
- 开发/测试可用环境变量 `TAI_ROOT` 指定数据目录；该模式不注册系统自启，也不启动扩展端口。
- 更新检查默认关闭；手动点击“检查更新”或开启后，只访问本仓库的 GitHub Release 页面，不自动下载安装。

## 已知限制

- 发布包为未签名的便携目录 + PowerShell 安装脚本，首次运行可能触发 Windows SmartScreen 提示。
- 网站统计依赖手动加载的扩展；未运行 KOKATai 时网站记录不会入库。
- 旧版数据中可能存在旧安装目录的网站图标绝对路径，迁移后部分图标可能缺失，不影响时长统计。
- 统计规则、闲置判定与历史数据口径沿用 Tai 核心；旧版 Tai 留下的历史总量差异保留在旧库中。

## 开发

需要 Rust 1.85+、Node.js 20+ 与 npm。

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
```

打包：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

产物位于 `target\release\kokatai.exe` 或 `dist\KOKATai-v1.2-windows-x64.zip`。版本与日志记录规则见 `CHANGELOG.md`、`docs/DEVLOG.md`。

## 许可与上游

- 本项目：MIT，见 `LICENSE`。
- 上游项目：[Tai](https://github.com/woijfwefw/Tai)，MIT，Copyright (c) 2022 Plan shit；核心固定自 Tai 2.5.0（commit 70a6505）。
- 上游来源：`reference/tai-master` 保存完整上游源码，主要适配集中在 `app/`、`crates/tai-core/` 的品牌、数据目录、更新源与自定义协议打包配置。
