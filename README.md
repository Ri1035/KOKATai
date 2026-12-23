# KOKATai

查看这台 Windows 电脑上每个应用和网站用了多久。数据只保存在本机。

![KOKATai 主界面](docs/screenshot-v1.0.png)

KOKATai 的应用/网站采集核心基于开源项目 [Tai](https://github.com/woijfwefw/Tai)（MIT）的 Rust 版本，桌面界面与查询部分为独立实现，并保留原项目许可声明。

## 当前版本

- 版本见根目录 `VERSION` 文件，当前为 `v1.0`。
- 组成：
  - `kokataid.exe`：后台采集服务，基于 Tai 核心库；
  - `kokatai.exe`：轻量桌面界面（egui），读取本地 SQLite 统计数据；
  - `extension/chrome`：Chrome / Edge 网页用时采集扩展（Manifest V3）。

## 安装与运行

### 推荐：使用安装脚本

解压发布压缩包后，在该目录打开 PowerShell：

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

脚本会：

1. 关闭正在运行的 KOKATai 进程（用于覆盖更新）；
2. 将程序复制到 `%LOCALAPPDATA%\Programs\KOKATai`；
3. 注册当前用户登录自启：只启动后台服务 `kokataid.exe`，不弹出窗口；
4. 立即启动后台服务。

参数：`-NoStartup` 不注册自启，`-NoStart` 不立即启动后台。重复运行脚本即可更新程序；历史数据位于 `%LOCALAPPDATA%\KOKATai`，不会被覆盖。

打开 `kokatai.exe` 查看统计。若后台服务未运行，界面会在同目录寻找并自动启动 `kokataid.exe`。

### 便携运行

1. 直接运行 `kokatai.exe`，或先运行 `kokataid.exe` 独立采集；
2. Chrome / Edge 安装扩展：打开扩展管理页，启用开发者模式，选择“加载已解压的扩展程序”，指向 `extension/chrome`；
3. 数据默认保存在 `%LOCALAPPDATA%\KOKATai`。可用 `--data <目录>` 或环境变量 `KOKATAI_DATA` 指定其他目录（界面与后台服务均支持）。

### 从旧版 Tai 迁移数据

旧版 Tai 与 KOKATai 使用同一个浏览器扩展端口（`127.0.0.1:8908`），同一时间只能运行一个后台服务。

1. 退出旧版 Tai 和 KOKATai，取消旧版 Tai 的开机启动项或计划任务；
2. 备份旧版数据目录；
3. 将旧版目录中的 `Data`、`AppIcons`、`WebFavicons` 复制到 `%LOCALAPPDATA%\KOKATai\`（如使用便携数据目录，则复制到该目录）；
4. 启动 `kokatai.exe`。首次打开旧库时核心会自动补充新表与索引，原有记录保留。

迁移只读取/复制旧数据，不会改动旧目录。确认新版本正常前保留旧版备份与旧版程序。

### 卸载

关闭 `kokatai.exe` 和 `kokataid.exe`，删除 `%LOCALAPPDATA%\Programs\KOKATai`，并在注册表 `HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` 中删除 `KOKATai` 值。是否删除 `%LOCALAPPDATA%\KOKATai` 内的历史数据由你决定。

## 数据与安全

- 应用用时来自 Tai 核心的窗口跟踪器；
- 网站用时来自浏览器扩展，经本机回环 WebSocket（`127.0.0.1:8908/TaiWebSentry`）发给后台服务；
- 桌面界面只读查询 `Data/data.db`，后台服务停止时仍可查看已有数据；
- 后台服务只监听回环地址，不接收外部网络连接；数据、日志均保存在本机，无云端上传。

已知限制与统计口径见 `CHANGELOG.md` 与 Tai 核心的原始行为。界面当前只提供应用/网站排行与近 7 天趋势，分类、导出等功能尚未接入界面。

## 开发

需要 Rust 1.85 或更新版本。

```powershell
cargo test
cargo build --release
```

产物在 `target\release\`：`kokataid.exe`、`kokatai.exe`。打包发布：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

## 许可

MIT。上游版权：Copyright (c) 2022 Plan shit。详见 `LICENSE`。
