# KOKATai v2.1 迭代计划：多浏览器扩展三层监测与轻量 UI/图表美化

## 状态

已完成（2026-12-26）：在 v2.0 完成全局时间联动、常用分类一键套用与低内存托盘治理的基础上，v2.1 完整落地两个方向并通过审查修复：(1) **多浏览器扩展安装与连接状态三层监测**（「扩展已安装在 xx」——实时连接 + `ExtensionBrowsers.json` 历史记忆 + 按需 Chromium `Preferences` / `Secure Preferences` 扫描，兼容解包扩展版本号识别并过滤非浏览器协议客户端）；(2) **5 项克制的 UI 与图表视觉美化**（亮/暗双主题画布与卡片层差、屏幕时间原生 SVG 垂直渐隐与图标基线、应用走势默认层级与悬停聚焦、分类分段圆角条与网站树图排版收口、显式平滑微动效；0 新增依赖、内存零回退）。

## 目标

1. **多浏览器扩展监测（「拓展已安装在 xx」）**：
   - 实时在线层：`WebServer` 保存每个活跃连接对应的浏览器进程名（通过现有 `browser_at` Windows TCP 归属识别），向前端暴露实时在线浏览器列表与连接数。
   - 历史已装记忆层：每次扩展首次/重新连上 `127.0.0.1:8908` 时，写入轻量 `%LOCALAPPDATA%\KOKATai\Data\ExtensionBrowsers.json`（不改 SQLite 表结构），记录进程名与最近活跃时间，覆盖 `ego (lite)` 等非标准路径浏览器离线后的准确识别。
   - 本地按需扫描层：打开「设置 › 网站统计」或点击刷新时，Rust 后台线程扫描本机常见 Chromium 浏览器的 `Preferences` / `Secure Preferences`（识别已启用 KOKATai/Tai 扩展与版本号），结合系统已注册浏览器列表识别「本机已安装但未检测到扩展」的 Chromium 浏览器，并从历史应用表解析友好名称。
   - 界面展示：在「设置 › 网站统计」展示清晰的浏览器扩展状态列表（🟢 已连接 / ⚪ 已安装未运行 / 🟡 本机已装未检测到扩展），侧栏摘要显示实时已连浏览器数量。
2. **5 项轻量 UI 与图表视觉美化（不增复杂、不涨内存）**：
   - **画布与卡片层差**：微调浅色/深色背景与卡片微阴影对比，让 Bento 卡片边界更立体、层次更清晰。
   - **「屏幕时间」原生 SVG 主图通透度**：面积填充升级为原生 SVG `<linearGradient>` 柔和垂直渐隐，折线圆角端点，网格线更轻，底部每小时代表应用条补齐细基线。
   - **「应用走势 · 近 8 周」(`AppBump`) 视觉降噪**：默认 Top 3 饱满、其余柔和，悬停某条折线或右侧图例时清晰聚焦、其余淡出至 20%。
   - **「分类条」与「网站树图」精细度**：分类对比条增柔和圆角与清晰间距；网站树图优化小格留白、圆角与悬停微描边。
   - **数字对齐与显式微动效**：确保 KPI/时长统一 `tabular-nums`，所有过渡使用显式属性与平滑缓动并尊重 `prefers-reduced-motion`。
3. **审查修复与双端发布**：
   - 完整开发验收后执行一次全面代码/界面/内存审查修复，本机卸载重装验证，最后将 `v2.1` 代码、标签与 6 项 Release 产物同步推送至 GitHub 与 Gitee。

## 范围

- Rust 核心与桌面壳：
  - 新增 `crates/tai-core/src/browser_ext.rs`（含单元测试）
  - 修改 `crates/tai-core/src/lib.rs`、`crates/tai-core/src/webserver.rs`
  - 修改 `app/src-tauri/src/commands.rs`、`app/src-tauri/src/lib.rs`
- 前端：
  - 修改 `app/src/lib/api.ts`、`app/src/pages/Settings.vue`
  - 修改 `app/src/style.css`、`app/src/components/TopBar.vue`
  - 修改 `app/src/components/overview/ScreenChart.vue`、`app/src/components/overview/AppBump.vue`、`app/src/components/overview/CategoryStrip.vue`、`app/src/components/charts/TreemapChart.vue`
  - 同步 `app/locales/zh-CN.json`、`app/locales/en.json`
- 版本、打包与文档：
  - `VERSION`（`v2.1`）、`Cargo.toml`、`app/package.json`、`app/package-lock.json`、`app/src-tauri/tauri.conf.json`、`extension/chrome/manifest.json`
  - `scripts/package.ps1`（收录 `docs/plan-v2.1.md`）
  - `README.md`、`CHANGELOG.md`、`docs/DEVLOG.md`、`docs/plan-v2.1.md`、`docs/screenshot-v2.1.png`、`KOKATai-重写方案.md`
- 不修改：SQLite 表结构、浏览器扩展 WebSocket 通信协议、NSIS 安装/卸载钩子、后台采集核心逻辑。

## 基线（v2.0 实测，2026-12-26）

| 指标 | v2.0 基线 |
| --- | --- |
| 托盘静默 / `--selfStart` 进程树 | 6.4 MB 工作集 / 4.3 MB 私有（1 进程） |
| 窗口关闭进托盘 6 秒后 | 宿主 2.2 MB；进程树 347.3 MB 工作集 / 333.0 MB 私有 |
| 简洁模式冷启动 CDP 可用时间（3 次中位数） | 655 ms |
| 简洁模式宿主工作集（3 次中位数） | 39,055,360 B（37.2 MB） |
| 简洁模式首屏 JS / CSS | 671,467 B（13 文件）/ 91,448 B |
| 简洁模式 DOM / JS 堆 / 卡片 / canvas | 409 / 12,521,509 B / 4 / 0 |
| Rust / 扩展测试 | 413 passed / 3 passed |

## 实施步骤

- [x] 编写 `docs/plan-v2.1.md` 并记录 v2.0 性能与内存基线。
- [x] Rust 侧实现 `browser_ext.rs` 三层浏览器扩展监测、`webserver.rs` 实时连接记录与 `commands.rs` IPC 暴露，补充单元测试。
- [x] 前端接入设置页多浏览器扩展状态展示与侧栏连接摘要，同步中英文文案。
- [x] 落地 5 项轻量 UI 与图表视觉美化（亮/暗双主题兼顾，0 新增依赖）。
- [x] 全套校验、Release 构建、沙箱 CDP 交互/亮暗双主题截图与三态内存回归实测。
- [x] 执行全面审查修复并复验，更新文档、打包校验、本机卸载重装验证。
- [x] 将 `v2.1` 代码、标签与 6 项 Release 资产双端推送至 GitHub 与 Gitee。

## 执行结果

### 1. 构建、测试与审查修复

- `scripts/verify.ps1`：`ALL CHECKS PASSED`；版本 `v2.1 / 2.1.0 / extension 2.1` 一致；locale `2161` 个逻辑键（zh `2161` / en `2366`），占位符括号平衡；`vue-tsc --noEmit && vite build` 通过（1166 modules，1.79s）；`cargo test --workspace` 416 passed（415 `tai-core` 含新增 3 项 `browser_ext` 单元测试 + 1 C# 兼容测试），0 failed，7 ignored；扩展 Node 测试 3 passed，0 failed。
- **审查修复项**（复测全部通过）：
  1. 过滤 Windows `StartMenuInternet` 中的非浏览器桌面应用（如实测检出的 `Doubao`、`ima.copilot`），仅对已知 Chromium 浏览器展示「未检测到扩展」提示（任何连上 `8908` 端口的浏览器仍会无条件展示）。
  2. 补齐 Chromium 解包扩展（`location == 4`）的 `service_worker_registration_info.version` 读取，实测正确检出本机 Edge 当前加载的扩展版本号 `v1.9`。
  3. 设置页「未检测到扩展」改用克制的空心灰点与柔和次级文案，并补充 `window.focus` 自动刷新，切换浏览器加载扩展后回到设置页即自动更新状态。
- 端到端沙箱 CDP（1440×900，亮/暗双主题 + 设置 › 网站统计）：全部断言通过、`errors=[]`；截图 `docs/screenshot-v2.1.png`（1440×900，222,100 B，SHA-256 `57a4db2af48ad135ce58ca434a7ccf726e35847929dc2f0e0852153eb53e55f1`）、暗色概览截图与设置页截图均已人工核对。

### 2. 性能与内存回归对比（v2.0 vs v2.1）

| 指标 | v2.0 基线 | v2.1 实测 | 变化 |
| --- | --- | --- | --- |
| 托盘静默 / `--selfStart` 进程树 | 6.4 MB 工作集 / 4.3 MB 私有（1 进程） | **6.1 MB 工作集 / 4.1 MB 私有（1 进程）** | 持平略降（零回退） |
| 窗口关闭进托盘 6 秒后 | 宿主 2.2 MB；进程树 347.3 MB WS / 333.0 MB Priv | **宿主 2.2 MB；进程树 346.2 MB WS / 266.8 MB Priv** | 零回退 |
| 简洁模式冷启动 CDP 可用时间（3 次中位数） | 655 ms | **625 ms**（625 / 647 / 595 ms） | −30 ms |
| 简洁模式宿主工作集（3 次中位数） | 39,055,360 B（37.2 MB） | **39,043,072 B（37.2 MB）** | −12 KB（零增长） |
| 简洁模式首屏 JS / CSS | 671,467 B / 91,448 B | 673,167 B / 91,944 B | +1.7 KB / +496 B |
| 简洁模式 DOM / JS 堆 / 卡片 / canvas | 409 / 12,521,509 B / 4 / 0 | 395 / 12,519,688 B / 4 / 0 | 0 canvas 保持 |

### 3. 产物与本机重装验证

- `target/release/kokatai.exe`（22,719,488 B，SHA-256 `fdce1c3c80650a2b44c4c99122fda1033e2bcaee4d3852745ed5d3151fff80a8`）；`dist/KOKATai-v2.1-windows-x64-setup.exe`（7,089,439 B，SHA-256 `a56facdbb9926cd156f526c0f23ba708a9ee03f3b05e378c8c9fbcb3e0020ddd`）；便携 ZIP 与扩展 ZIP 最终校验值以 `dist/*.sha256` 为准。
- 本机卸载重装与双端发布记录见 `docs/DEVLOG.md`。

## 已知限制

- 使用自定义 `--user-data-dir` 或非标准用户目录的第三方 Chromium 浏览器（如便携版或 `ego (lite)`）在**首次成功连接过 `127.0.0.1:8908` 之前**无法通过标准磁盘路径静态扫描发现；首次连上后即写入 `Data/ExtensionBrowsers.json`，之后即使浏览器关闭也能准确显示「已安装 · 未运行」与上次连接时间。
- 磁盘扫描只检查每个 Chromium 用户目录下的 `Default` 与前 16 个 `Profile *` 目录，单文件超过 12 MiB 跳过，以保证极低内存与响应速度。
- 其余限制沿用 v2.0（托盘 3 分钟空闲回收后点击托盘需约 0.5–0.7 s 重建窗口；程序未代码签名；扩展需手动加载）。
