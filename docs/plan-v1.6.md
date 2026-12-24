# KOKATai v1.6 迭代计划：一键安装包与扩展分发

## 状态

已完成（2026-12-24）：v1.6 已完成实现、构建、全新/升级/卸载验证、文档与打包。

## 目标

1. 把 v1.5 已有的“复制压缩包 + 运行 install.ps1”升级为标准 Windows 一键安装程序，普通用户双击即可安装、启动；程序目录固定在 `%LOCALAPPDATA%\Programs\KOKATai`，用户数据继续使用 `%LOCALAPPDATA%\KOKATai`，升级和共存都不丢历史数据。
2. 安装包内置浏览器扩展和中文安装说明，并在程序「设置 → 网站统计」提供直达说明、扩展目录和独立扩展包下载的入口；Chrome / Edge / Brave 的安装路径保持一致，去掉不存在的 Firefox 链接。
3. 保持现有功能和数据格式不变（不新增专注会话/番茄钟，不删除已有统计能力），性能回退不超过 v1.5 基线。

## 范围

- 新增：Tauri NSIS 自定义模板（只调整默认安装目录）、NSIS 安装/卸载钩子、打包资源（`extension/chrome`、`扩展安装说明.md`）、独立扩展 zip、设置页扩展帮助入口、后端 `AppInfo` 扩展路径字段和 `open_file` 命令、安装脚本升级。
- 修改：版本号到 `v1.6` / `1.6.0` / 扩展 `1.6`，打包脚本、README、CHANGELOG、DEVLOG、设计记录。
- 不改：SQLite 表结构、采集器、网站统计协议、v1.4 概览布局、v1.5 性能优化实现。

## 方案取舍

- **A（采用）**：在 Tauri 现有 `nsis` 目标上使用 `nsis.template` 修改安装目录，`installerHooks` 做第一安装配置种子与清理，`bundle.resources` 携带扩展与说明。优点是复用官方安装器（开始菜单、托盘启动、卸载项、升级检测）；模板随仓库锁定，后续 Tauri 升级需 diff 检查。
- **B（不采用）**：只用 PowerShell `install.ps1` 继续分发。无需 NSIS 工具链，但普通用户需要解压和绕过执行策略，且开始菜单/卸载入口不完整。
- **C（不采用）**：第三方安装器（Inno Setup 等）。多一套构建依赖，签名和升级路径割裂。
- 撤销条件：如果 NSIS 模板/钩子导致无法编译、静默覆盖用户目录或升级丢数据，回退到 v1.5 的 ZIP + install.ps1，仅发布 v1.6 的扩展独立包与说明入口。

## 实施步骤

- [x] 确认 NSIS 模板、Tauri CLI 与资源复制路径。
- [x] 完成 Tauri 配置、安装钩子、扩展说明、后端 `AppInfo` / `open_file`、前端设置入口与中英文文案。
- [x] 更新版本号、打包脚本（NSIS setup、独立扩展 zip、便携 zip 三产物）和 install.ps1。
- [x] 运行前端构建、`cargo check`、`cargo test --workspace`、扩展 Node 测试。
- [x] 运行 v1.6 应用，使用真实数据目录验证 UI、设置页扩展入口、WS 仅绑定 127.0.0.1:8908、数据库完整性与版本号。
- [x] 构建 NSIS 安装包并执行：全新目录安装（默认启动）、配置播种、程序资源存在、升级安装保留数据、默认卸载保留数据、带删除数据选项（`/DELETEAPPDATA`）卸载清理。
- [x] 截取 v1.6 截图，更新 README / CHANGELOG / DEVLOG / 本计划状态与设计记录。
- [x] 重新打包并记录 setup/扩展 zip/便携 zip 的 SHA256，提交、打标签 `v1.6`、推送并创建 GitHub Release。

## 验证方式

- `npm run build`：Vue TypeScript 类型检查 + Vite 构建通过。
- `cargo check -p kokatai-app`、`cargo test --workspace`：0 失败。
- `node --test extension\tests\service-worker.test.mjs`：3 个测试通过。
- 打包：`scripts\package.ps1` 生成 `dist\KOKATai-v1.6-windows-x64-setup.exe`、`dist\KOKATai-v1.6-windows-x64.zip`、`dist\KOKATai-extension-v1.6.zip` 及各自 `.sha256`。
- 安装验证（Windows PowerShell 5.1）：静默/交互执行 setup；检查 `$LOCALAPPDATA\Programs\KOKATai\kokatai.exe`、`extension\chrome\manifest.json`（1.6）、`扩展安装说明.md`；升级前后 `%LOCALAPPDATA%\KOKATai\Data\data.db` 的 `PRAGMA integrity_check` 和行数一致；卸载后数据默认保留。
- 运行时验证：日志出现 `KOKATai 1.6.0 starting`、数据库已存在且无新表、`websocket server listening on 127.0.0.1:8908`；`Get-NetTCPConnection` 无 0.0.0.0 监听；设置页按钮可见且能打开说明/目录。

## 不卡死计数

- 连续 3 次尝试仍无法解决的阻塞点（例如 Tauri NSIS 资源复制路径与预期不一致），记录具体错误并改用方案 B/C 的可回退实现，不在同一错误上循环。
- 单次安装/卸载验证失败只允许重试 1 次；失败后保留日志并检查注册表/目录残留，再决定回退。

## 已知限制

- Tauri 安装器未做代码签名，首次运行可能触发 Windows SmartScreen 提示；本版不伪造签名。
- 浏览器扩展仍需在 Chrome / Edge / Brave 中手动“加载已解压的扩展程序”（开发者模式），安装包负责提供文件、说明和设置入口；Firefox 不在本版范围。
- 安装包内 WebView2 引导程序在缺失时按官方 `downloadBootstrapper` 模式联网安装。
