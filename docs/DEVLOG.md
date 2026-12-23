# 开发与验证记录

记录每个版本的关键实现、验证命令与结果，方便回溯。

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
