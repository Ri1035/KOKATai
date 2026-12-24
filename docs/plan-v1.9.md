# KOKATai v1.9 迭代计划：1.x 收官与交付收口

## 状态

已完成（2026-12-25）：v1.9 是 1.x 的功能冻结收官版本。只做发布/验证流程收口、性能基线复测、设置 › 数据区细节打磨与文档一致性；不新增功能模块、不改数据库 schema/采集协议、不做专注会话/番茄钟。代码、测试、真实数据验证、安装升级与默认卸载保留数据验证均已完成；最终提交、标签与 GitHub Release 见发布页。

## 目标

1. **数据区反馈更完整**：设置 › 数据中的体检结果显示检查时间和耗时；压缩完成后显示压缩前 → 压缩后与节省空间；诊断信息保存后直接显示文件路径（长路径在窄窗中省略，悬停可看完整路径）。
2. **发布与验证收口**：把版本一致性、前端构建、Rust/扩展测试、产物 SHA-256 与 ZIP 内容检查整理为可复用脚本；打包完成后自动跑产物校验，减少手工逐项核对。
3. **性能基线复测**：用可复用 CDP 脚本对 v1.8 与 v1.9 做同样口径的首屏测量（CDP 可用时间、首屏 JS/CSS 字节、DOM 节点、JS 堆、工作集、卡片数与 canvas 数），确认 v1.9 无回退。
4. **收官交付**：版本 v1.9 / 1.9.0 / 扩展 1.9，补齐 README、CHANGELOG、DEVLOG、设计记录、计划文档与截图；完成测试、真实数据验证、安装升级验证，提交推送并发布 GitHub Release。
5. **保持现有功能**：概览简洁/完整、应用/网站明细、分类、规则、提醒、备份、导入导出、数据体检/压缩、扩展与安装器全部保留；不加入专注会话/番茄钟，不上架应用商店。

## 范围

- 修改：`app/src/pages/Settings.vue`、`app/locales/zh-CN.json`、`app/locales/en.json`。
- 新增：`scripts/verify.ps1`（版本/构建/测试/产物校验）、`scripts/perf-cdp.mjs`（可复用性能基线）、v1.9 截图与文档。
- 修改：`scripts/package.ps1`（打包后调用产物校验、文档清单加入 v1.9）、版本文件、README/CHANGELOG/DEVLOG/设计记录。
- 不修改：`crates/` 核心逻辑、数据库 schema、Tauri IPC 协议、扩展协议、安装器目录与 NSIS 脚手架（无必要改动）。

## 方案取舍

- **A（采用）**：设置页本地状态扩展，不改后端。`DataHealth.checkedAt/elapsedMs` 与 `CompactResult.beforeBytes/afterBytes/savedBytes` 已由 v1.8 IPC 提供；诊断保存后把实际路径保存在页面状态并在行内展示。优点：零额外 IPC/磁盘状态，风险低；代价：刷新页面后这些会话内反馈消失（数据本身不变）。
- **B（不采用）**：把体检/压缩结果持久化到配置或数据库。会增加 schema/配置兼容面和写入风险，不符合收官版本最小改动原则。
- **C（不采用）**：引入新的测试/性能框架或依赖。现有 Node 24 + PowerShell + WebView2 CDP 足够覆盖，避免增加安装体积和维护面。
- 撤销条件：若脚本在旧版 PowerShell 5.1 或现有打包流程中无法可靠运行，先修脚本或退回手工校验命令，不阻塞发布；验收以实际命令输出和产物校验为准。

## 基线（2026-12-24，v1.8 安装版，3 次冷启动）

| 指标 | v1.8 中位数 |
| --- | --- |
| CDP 可用时间 | 790 ms |
| 首屏 JS | 666,060 B（11 个文件） |
| 首屏 CSS | 91,250 B |
| DOM 节点 | 462 |
| JS 堆 | 13,698,162 B |
| 工作集 | 40,067,072 B |
| 可见卡片 / canvas | 4 / 0 |

口径：`scripts/perf-cdp.mjs` 以 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223` 启动 exe，等待概览 `.ov` 出现后停 2.2 s 采样；JS/CSS 字节按 `app/dist/assets` 文件大小汇总。

## 实施步骤

- [x] 在 `Settings.vue` 增加体检时间/耗时、压缩结果、诊断保存路径状态与样式；补齐 zh-CN/en 文案。
- [x] 新增 `scripts/verify.ps1`：版本、locale 键一致性、构建、Rust/扩展测试；`-Artifacts` 校验安装包/便携包/扩展包的 SHA-256、ZIP 内容与版本。
- [x] 新增 `scripts/perf-cdp.mjs`；让 `scripts/package.ps1` 打包后调用产物校验并收录 `docs/plan-v1.9.md`。
- [x] 构建前端并运行完整测试；用目标 release 构建做设置页 CDP 验证（1440×900 与约 900×700 窄窗、长诊断路径）与真实数据体检/压缩验证。
- [x] 用 `scripts/perf-cdp.mjs` 对 v1.9 目标 exe 做 3 次首屏测量并与 v1.8 基线比较；截取并核对 `docs/screenshot-v1.9.png`。
- [x] 版本升级 v1.9，更新 README、CHANGELOG、DEVLOG、设计记录与计划状态（文档先定稿，再做最终打包）。
- [x] 完整执行 `scripts/package.ps1`；运行 `verify.ps1 -Artifacts`；静默安装升级 v1.8 → v1.9，验证版本、数据、扩展与运行状态。
- [x] 提交、打标签 `v1.9`、推送 main/tag，创建 GitHub Release v1.9 并上传 setup、便携 ZIP、扩展 ZIP 及 `.sha256`；核对远端文件哈希。

## 执行结果

- 版本：`v1.9` / Cargo、npm、Tauri `1.9.0` / 扩展 `1.9`。
- 自动化：`scripts\verify.ps1` 通过（locale 2142 个逻辑键；前端 1164 modules；cargo 411 passed、7 ignored；扩展 Node 3 passed）；`-Artifacts` 校验通过（setup、便携 ZIP、扩展 ZIP 及 `.sha256`）。
- 设置页反馈（CDP，真实数据）：体检 `数据库完好 · … · 4.7 MB` 与 `检查于 00:25 · 3 ms`；压缩 `已压缩：4.7 MB → 4.6 MB，节省 28 KB`（4,878,336 → 4,849,664 B）；诊断保存写入 `%LOCALAPPDATA%\KOKATai\KOKATai-diagnostics-2026-12-25.txt`（31,281 B）并显示实际路径；21 项检查通过、无运行时/控制台错误；长路径与 900×680 窄窗截图已核对。
- 性能（3 次冷启动中位数）：CDP 可用时间 790 → 718 ms；首屏 JS 666,060 → 666,233 B（+0.03%）；CSS 91,250 → 91,250 B；DOM 462 → 388；JS 堆 13,698,162 → 12,259,599 B；工作集 40,067,072 → 42,426,368 B；卡片/canvas 4/0 保持不变。
- 截图：`docs\screenshot-v1.9.png`（1440×900，159,677 B，SHA-256 `6fb250575a954e1d7ac2cbdd64002d8a2e7a595ebc0c5a3817384316d0d44ba1`）。
- 安装与卸载：setup 静默安装升级 v1.8 → v1.9 退出码 0；安装版 CDP 检查通过；默认卸载后程序目录与 Run 值移除，数据（4,870,144 B）与配置完整（`AppConfig.json` 哈希不变、`integrity_check=ok`）；重新静默安装并启动（PID 23976），版本 1.9.0、扩展 1.9、WebSocket 仅 `127.0.0.1:8908`。
- 产物：`target\release\kokatai.exe` 17,067,008 B，SHA-256 `330f50e434e624ed3fdd55a025904d41ac691bb07d4a03a26950d0ed1ddac4aa`；`dist\KOKATai-v1.9-windows-x64-setup.exe` 5,565,238 B，SHA-256 `0e66a81431e90ec7b0aa6fecc694a95738b812966fa601a9cc3227ac9cfa1f2b`；便携 ZIP 与扩展 ZIP 哈希以 `dist\*.sha256` 与 Release 资产为准（便携 ZIP 含文档，文档定稿后重新打包哈希更新）。
- 发布：提交、标签 `v1.9`、`main` 推送与 GitHub Release 资产上传在最终重打包后完成，产物 SHA-256 以发布页与 `.sha256` 校验文件为准。

## 验证方式

- `scripts/verify.ps1`：版本字段一致、locale 键一致、`npm run build` 通过、`cargo test --workspace` 与扩展 Node 测试通过。
- `scripts/verify.ps1 -Artifacts`：三个产物存在、`.sha256` 内容匹配、便携 ZIP 包含 exe/文档/扩展/截图/指南、扩展 ZIP 清单版本正确、exe 产品版本为 1.9.0。
- CDP：数据区按钮与反馈文本存在；体检显示 `检查于 HH:mm · N ms`；压缩结果显示前后大小与节省空间；保存路径行出现且窄窗无横向溢出（系统保存对话框本身不自动化）；无 console/runtime error。
- 性能：v1.9 首屏 JS/CSS 不高于 v1.8 基线（允许说明性 ≥0 的小差异，目标不增加）；卡片 4、canvas 0 保持。
- 安装：静默安装 /S 升级成功，安装目录 exe 版本 1.9.0、扩展 manifest 1.9、历史数据完整、服务只监听 `127.0.0.1:8908`。

## 不卡死计数

- UI/脚本失败最多修 3 次，先读错误输出再改；同类失败不盲试。
- 发布构建或安装失败最多重试 1 次；定位到具体文件/命令后修复。
- 便携 ZIP 含文档，文档修改后哈希会变；包内文档不写入会自变的便携 ZIP 哈希，最终哈希以 `.sha256` 与 Release 为准。

## 已知限制

- 体检时间、压缩结果与诊断保存路径是页面会话内反馈，重启应用后不显示；前两者由用户主动点击产生，重启后重新检查即可。
- 原生保存对话框和资源管理器打开不纳入自动 CDP 点击测试；其 IPC 路径与 v1.8 已验证能力一致，保存后的路径展示通过真实 `write_text_file` 调用和 UI 状态验证。
- 性能测量依赖本机 WebView2/CDP，仅代表本机冷启动环境；v1.9 不改变采集器、数据层或安装器。
- 安装包仍未代码签名；保持开源娱乐分发，不发布应用商店。

## 发布后复审（2026-12-25）

- 复审 README、`data_health.rs`、`scripts/verify.ps1`、`scripts/perf-cdp.mjs` 与本机安装版，未发现应用或安装器缺陷。
- 修正 README 关于安装包内容的错误描述并重排；`perf-cdp.mjs` 增加 `--runs` / `--port` 范围校验。
- 复审后 `scripts\verify.ps1` 全部通过（411 + 1 C# 测试、3 扩展测试）；本机安装版为 v1.9.0，SHA-256 `fac550ceb1144e316ae6db6d36dcfdb1820655f5ea5a1dd8e3821ef02de4026d`，数据与服务状态正常。
- 应用代码与安装器未变；重新打包便携 ZIP（含更新后的文档）与扩展 ZIP，并更新 GitHub Release 中对应 ZIP、校验文件与说明；setup 保持原哈希。
