# 开发与验证记录

记录每个版本的关键实现、验证命令与结果，方便回溯。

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
