# KOKATai v1.7 迭代计划：概览图表轻量化与体验打磨

## 状态

已完成（2026-12-24）：ScreenChart 已改为原生 SVG，简洁模式 0 个 canvas、初始 JS 664,962 B（较 v1.6 的 1,170,343 B 减少 43.2%）；构建、测试、CDP 交互/性能复测、截图、文档、打包安装与 v1.7 发布均已完成。

## 目标

1. 性能优先：把概览首屏唯一依赖的 ECharts「屏幕时间」图改为原生 SVG，避免简单/默认概览加载约 510 KB 的 Chart 运行时分块，缩短首屏脚本下载、解析与执行时间；完整模式及其它页面的 ECharts 图表保持可用。
2. UI 体验保持并打磨：折线、面积、虚线对比、周末底纹、日均刻度、悬浮提示卡与竖线、每小时代表应用图标条都保留；原生 SVG 让线条和文字更清晰，交互保持点击看小时/按天跳转。
3. 不做专注会话/番茄钟；不删除现有功能；SQLite 表结构、采集器、WebSocket 协议、设置页和 v1.6 安装器不变，历史数据完全兼容。

## 范围

- 修改：`app/src/components/overview/ScreenChart.vue`、版本号到 `v1.7` / `1.7.0` / 扩展 `1.7`。
- 新增：`docs/plan-v1.7.md`、v1.7 截图与文档记录。
- 不改：`crates/tai-core` 数据与采集逻辑、数据库 schema、网页统计扩展协议、概览「简洁/完整」布局（v1.4）、v1.5 按需加载与 v1.6 安装/扩展分发实现。

## 方案取舍

- **A（采用）**：ScreenChart 改用原生 SVG（复用现有 `ChartCallout`、`AppIcon`、`durAxis`、`sparseInterval` 等工具），完全移除 Overview 对该图表的 ECharts 依赖。优点：首屏不再拉取 `Chart` 分块；渲染由浏览器直接完成，线条/矢量文字清晰；代码可控、无新增依赖。代价：需自行维护坐标换算、空值断线、悬浮/点击和样式细节；已用真实截图与 CDP 核对。
- **B（不采用）**：只对 `echarts/core` 做更细的按需加载或换 Canvas 参数。仍会加载数百 KB 的 ECharts/ZRender 核心，无法解决首屏主因。
- **C（不采用）**：延迟加载 ScreenChart 或只用骨架占位。v1.5 实测会把图表可见时间推迟（约 127ms → 181ms），且首屏仍有大分块。
- 撤销条件：如果原生 SVG 在真实 WebView2 上出现布局/交互错误、主题不跟随或数据展示与 ECharts 版本明显不一致，先修复至通过；无法在 3 次内解决则回退 ScreenChart 到 v1.6 的实现，仅保留版本与文档改动，不发布有回归的图表。

## 实施步骤

- [x] 记录 v1.6 基线：简单概览 4 张卡 / 1 个 canvas / 初始 JS 约 1,170 KB（含 Chart 约 510 KB）；完整概览 8 张卡 / 2 个 canvas / 初始 JS 约 1,391 KB。
- [x] 用原生 SVG 重写 ScreenChart：小时 24 点、日/周/多日折线，空值断线、网页面积、前周期虚线、周末底纹、日均 y 轴刻度、x 轴稀疏标签、悬浮提示卡/规则/选中圆点、小时图标条与点击事件。
- [x] 移除 Overview 中对 Chart 分块的加载路径，确认简单/完整模式切换与主题/尺寸变化正常。
- [x] 更新 VERSION、Cargo workspace、app 包与 lock、Tauri 配置、扩展 manifest 到 v1.7。
- [x] 构建 release，运行真实数据目录验证 UI/交互/无控制台错误；复测首屏 JS 体积、可见图表耗时、DOM 节点与内存（与 v1.6 对比）。
- [x] 截取 `docs/screenshot-v1.7.png`，更新 README / CHANGELOG / DEVLOG / 本计划状态与设计记录。
- [x] 运行前端构建、`cargo test --workspace`、扩展 Node 测试。
- [x] 打包并验证安装：`scripts\package.ps1` 生成 setup、便携 zip、扩展 zip 及 `.sha256`；静默升级安装并确认版本、数据完整、WS 仅 127.0.0.1:8908。
- [x] 提交、打标签 `v1.7`、推送并创建 GitHub Release（无应用商店上架，只做开源发布）。

## 验证方式

- `npm run build`：Vue TypeScript 检查 + Vite 构建通过，产物中简单概览初始加载不再包含 `Chart-*.js`。
- `cargo test --workspace`：0 失败（历史基线 409 passed / 7 ignored）。
- `node --test extension\tests\service-worker.test.mjs`：3 个测试通过。
- CDP 验证：简单模式 4 张卡 / 0 个 canvas（ECharts 不再初始化）、完整模式 8 张卡 / 1 个 canvas、简单 ↔ 完整切换正常、无 console error；首屏 JS 传输体积较 v1.6 基线下降（1,170,343 B → 664,962 B，−43.2%）。
- 真实数据：启动日志 `KOKATai 1.7.0 starting`，DB 已存在无 schema 变化，`PRAGMA integrity_check=ok`，WebSocket 只监听 `127.0.0.1:8908`。
- 安装验证：setup 静默安装成功、安装目录版本 1.7.0、扩展 manifest 1.7、卸载保留数据默认行为不变。
- 发布校验：zip/setup 的 SHA-256 与 GitHub Release 资产一致。

## 不卡死计数

- 首屏优化若在原生 SVG 上出现不可解回归，最多修复 3 次；仍失败则按撤销条件回退到 v1.6 图表实现并保留版本/文档安全改动，不在同一错误上循环。
- 构建/安装验证失败只允许重试 1 次；失败后保留日志、定位到具体命令或文件再修复，避免反复盲跑。
- 打包产物哈希若因只改文档而重打包变化，以最终 `.sha256` 为准，不把会自变的便携 zip 哈希写进包内文档。

## 已知限制

- ECharts 仍会用于完整模式的月度图、设置页和图表库等入口（按需加载，不进入简单概览首屏）；本次不替换这些页面。
- 原生 SVG 交互以鼠标悬浮/点击和触控点击为主，不新增键盘逐点导航；小时图表在窄窗口下图标条仍按既有规则收起。
- 安装器未做代码签名，仍是当前开源分发方式的已知限制。
