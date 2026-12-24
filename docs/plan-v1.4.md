# KOKATai v1.4 迭代计划

## 状态

已完成（2026-12-24）：实现、测试、CDP 实机验证、打包安装与发布验证均已通过。

## 目标

- 在不删除现有功能的前提下，降低概览页首屏信息密度：默认只展示屏幕时间、洞察、应用排行、分类 4 张核心卡片。
- 保留全部 8 张卡片与交互：通过清晰的“简洁 / 完整”切换回到 v1.3 的完整 3×3 概览，不删组件、不删数据能力。
- 性能优先：简洁模式下隐藏的图表、卡片不挂载，不运行对应的图表实例、ResizeObserver 与图标取色；切到完整模式时再按需挂载与补齐颜色。
- 本轮不做可选的专注会话 / 番茄钟；不新增计时器、目标或干扰功能。
- 保持数据目录、SQLite 结构、WebSocket 协议、浏览器扩展协议与旧版导入能力兼容，不引入新的运行时依赖。

## 范围

### In scope

- `app/src/pages/Overview.vue`：增加 `简单 / 完整` 视图状态、工具栏切换、按模式挂载卡片、按模式挂载与取色。
- `app/locales/zh-CN.json`、`app/locales/en.json`：新增视图切换文案。
- 版本同步：`VERSION`、`Cargo.toml`、`app/package.json`、`app/package-lock.json`、`app/src-tauri/tauri.conf.json`、`extension/chrome/manifest.json`。
- 文档：README、CHANGELOG、DEVLOG、概览方案状态、本计划。
- 自验证：前端类型检查与构建、Rust 测试、实机截图、发布包与安装脚本验证。

### Out of scope

- 专注会话 / 番茄钟、目标、提醒新增功能。
- 重写 `tai-core` 数据层、数据库迁移或 WebSocket 协议。
- 把概览卡片物理拆到新路由页面（本轮采用最小可回滚的“简洁 / 完整”视图切换；明细页与分类页的 drill-down 保持可用）。
- 新增第三方依赖。

## 方案与关键决策

- **默认简洁视图**：`grid-template-areas` 只包含 A 屏幕时间、I 洞察、D 应用排行、B 分类；两行等分。
- **完整视图**：保持 v1.3 的 3×3 网格与所有 8 张卡片、原有动效与交互；宽窄窗口的 `narrow / base / wide` 布局保持不变。
- **不删除功能**：时段热力、网站树图、应用行使、近 8 周走势、近 12 月柱图仍在完整视图中；`v-if` 只控制是否挂载，不修改组件内部的数据、事件与右键菜单。
- **视图记忆**：选择写入 `localStorage` 的 `kokatai:overview:view`，读取失败时回退为简单；不写入数据库、不增加配置项。
- **性能取舍**：简单模式不挂载 `HeatCard`、`TreemapChart`、`AppBump`、`MonthBars`、`AppLanes` 等较重组件；`resolveIcons` 在简单模式下跳过趋势与网站图标取色，切到完整模式后再补齐并触发一次重绘。完整模式行为保持不变。
- **洞察密度**：简单模式给 `InsightBlock` 传入 `maxRows=6`，最多显示 6 条，行高上限 40px；完整模式仍按高度显示 5–10 条。实测 1440×900 下简单视图约 407 个 DOM 节点，完整约 891 个（同一时刻对比，非内存基准）。
- **回滚条件**：若实机出现卡片布局溢出、切换后图表不刷新或控制台错误，优先修复；无法在验证轮内稳定则回退到 v1.3 布局（保留本计划与记录，不发布破损版本）。

## 步骤

- [x] 阅读概览页、`BCard`、`ShrinkStack`、`AppRank`、`CategoryStrip`、`InsightBlock` 的现有实现与布局约束。
- [x] 增加视图状态与持久化，默认简单、可切换完整。
- [x] 实现简单两行布局；完整模式保持 v1.3 3×3 布局与 `rowsStyle` 热力高度逻辑。
- [x] 用 `v-if` 隐藏非核心卡片，简单模式禁用 `ShrinkStack` 的伴随卡片并在完整模式恢复。
- [x] 简单模式跳过趋势/网站图标取色；切换完整模式时按需补齐。
- [x] 补充中英文文案，同步版本到 v1.4。
- [x] 前端类型检查与构建通过。
- [x] 更新 README、CHANGELOG、DEVLOG、方案状态与本计划。
- [x] 实机验证：简单视图截图、完整视图切换与图表正常显示、WebSocket 与数据兼容（CDP：900×600 与 1440×900；4/8 卡片、1/2 canvas、无运行时异常）。
- [x] 打包 zip 与 SHA256，Windows PowerShell 5.1 解压安装验证（exe 哈希一致、Run 项指向安装目录、WS 仅回环、manifest 1.4）。
- [x] 提交、打标签 `v1.4`、推送并创建 GitHub Release。

## 验证方式

- `cd app; npm run build`：`vue-tsc --noEmit` 与 Vite 构建通过。
- `cargo test --workspace`：至少 409 passed、0 failed（以本次输出为准）。
- `node --test extension\tests\service-worker.test.mjs`：3 passed。
- `cargo build --release -p kokatai-app --features custom-protocol`：生成 `target\release\kokatai.exe`。
- 实机启动 `target\release\kokatai.exe --quit` / 启动器：检查日志版本、SQLite 无新增表列、WebSocket 仅 `127.0.0.1:8908`。
- 截图：`docs/screenshot-v1.4.png` 显示简洁 4 卡片；CDP 或界面操作切到完整视图，确认 8 张卡片与图表可见，再切回简洁，确认选择被记住。
- 打包安装：`scripts\package.ps1`，解压后 Windows PowerShell 5.1 运行 `install.ps1`，核对安装 exe 哈希、Run 项、端口、扩展版本与日志。

## 不卡死计数

- 单步失败重试上限 3 次；超过 3 次记录失败签名并换实现路径。
- 构建/打包失败只允许在本次验证轮内修复；不得通过放宽测试断言或跳过版本校验来通过。
- 实机验证若受锁屏、旧进程占用等环境因素影响，记录阻塞并改用等价可验证路径；无法验证的项目明确标记为未验证。
