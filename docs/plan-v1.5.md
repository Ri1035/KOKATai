# KOKATai v1.5 迭代计划

## 状态

已完成（2026-12-24）：首屏与按需加载改造、CDP 实机验证、测试、截图、打包安装与 GitHub 发布均已完成。

## 目标

- 在 v1.4 简单/完整概览的基础上做性能优化：减少简单视图首屏必须下载和解析的 JavaScript，让概览外壳先渲染，再按需挂载图表与完整模式专属卡片。
- 保留 v1.4 的全部功能、简单/完整视图切换、交互、数据目录、SQLite 结构、WebSocket/浏览器扩展协议与旧版导入能力；不新增专注会话/番茄钟等功能。
- 用可复现的数据记录优化前后差异，并完成测试、截图、打包、Windows 安装验证与 GitHub 发布。

## 基线（v1.4）

测量环境：2026-12-24，Windows 11 x64，已安装 v1.4（`%LOCALAPPDATA%\Programs\KOKATai\kokatai.exe`），真实数据目录 `%LOCALAPPDATA%\KOKATai`；启动时设置 `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223`。工作集/堆为进程或页面单次采样，非严格基准。

- `app/dist/assets` 关键产物：`RadarChart-BJRiwGzR.js` 702,671 B（ECharts 共享包）、`index-tYxbpEzA.js` 508,368 B、`Overview-BLCHbVtw.js` 141,767 B、index CSS 65,941 B、Overview CSS 26,705 B。
- 3 次冷启动（`%TEMP%\kokatai-baseline-1..3.json`）：CDP target 就绪 874 / 549 / 657 ms（中位数 657 ms）；KOKATai 工作集 40.7–41.0 MB。
- 页面稳定 2.5 s 后（`%TEMP%\kokatai-perf.mjs`）：已加载 JS 1407 KB / 10 个文件，CSS 121 KB；DOM 节点 391；canvas 1；可见卡片 4；JS 堆 12.7 MB；无运行时错误。
- 3 次页面 reload 的首屏里程碑（`%TEMP%\kokatai-milestones-baseline.json`）：概览外壳/首张卡片约 78–87 ms，屏幕时间 canvas 约 122–134 ms（缓存命中下的修改后对照，不作为冷启动绝对值）。

## 范围

### In scope

- `app/src/components/Chart.vue`：拆分 ECharts 注册；仅首屏屏幕时间折线图所需的基础模块保持同步，其他图表类型与组件通过 `app/src/lib/echarts-extras.ts` 按需加载。
- `app/src/pages/Overview.vue`：`ScreenChart` 保持静态依赖，让折线图所需模块与概览 chunk 并行加载，避免“概览 → ScreenChart → Chart”的异步瀑布；完整模式专属的 `HeatCard`、`AppBump`、`MonthBars`、`TreemapChart`、`AppLanes` 改为异步组件；`REST_ID`、`lanesNeed` 提取为独立小块（`components/charts/rest.ts`、`components/overview/laneLayout.ts`）。
- 版本同步到 v1.5：`VERSION`、`Cargo.toml`、`app/package.json`、`app/package-lock.json`、`app/src-tauri/tauri.conf.json`、`extension/chrome/manifest.json`。
- 文档：`docs/plan-v1.5.md`、README、CHANGELOG、`docs/DEVLOG.md`、`KOKATai-重写方案.md` 状态；截图 `docs/screenshot-v1.5.png`。
- 自验证：前端类型检查/构建、工作区测试、扩展 Node 测试、CDP 资源与交互验证、截图、打包/安装验证。

### Out of scope

- 专注会话/番茄钟、目标、提醒、AI 功能；任何需要改变数据库结构或协议的功能。
- 重写概览的布局、删减卡片、改变视觉设计或交互语义。
- 新增运行时依赖或升级 Vue/Tauri/ECharts 主版本。

## 方案与关键决策

- **按需注册 ECharts**：`Chart.vue` 的基础注册包含 `LineChart`、`GridComponent`、`MarkAreaComponent`、`AriaComponent`、`LabelLayout`、`CanvasRenderer`；异步块 `lib/echarts-extras.ts` 注册 `BarChart`、`PieChart`、`ScatterChart`、`HeatmapChart`、`RadarChart`、`CustomChart`、`TooltipComponent`、`LegendComponent`、`RadarComponent`、`CalendarComponent`、`VisualMapComponent`、`MarkLineComponent`、`MarkPointComponent`。
- **自动判定**：`Chart.vue` 检查 option 的 series 类型、markLine/markPoint、radar/calendar/visualMap、legend/tooltip；需要额外模块时先加载异步块，再初始化（或重建）实例。所有现有图表走同一 `Chart.vue`，避免维护两套包装逻辑。
- **异步边界**：`ScreenChart` 虽然只用于概览，但它是默认简洁视图的主图；若改成异步组件会引入额外的模块 waterfall，首屏 canvas 进入时间反而变慢（初版实测中位数约 181 ms，对比基线约 127 ms）。因此最终保留静态依赖，由概览 chunk 与折线图基础块并行加载；完整模式专属卡片与树图只在切换到完整模式时挂载和请求 chunk。`viewMode`、`localStorage` 键与模板结构保持不变。
- **不改数据与协议**：不修改 Rust `tai-core`、`src-tauri`、数据库 schema、WebSocket 地址/消息格式或浏览器扩展逻辑；扩展只做版本号同步。
- **构建产物变化（v1.5 前端构建）**：`Chart-*.js` 511.34 KB、`echarts-extras-*.js` 185.33 KB、`Overview-*.js` 约 112 KB（内含 `ScreenChart`）、`HeatCard-*.js` 23.58 KB、`TreemapChart-*.js` 6.73 KB、`AppLanes-*.js` 3.02 KB、`AppBump-*.js` 4.00 KB、`MonthBars-*.js` 1.46 KB；完整模式专属的 ECharts 扩展块不在简洁视图加载。实际首屏加载集合以 CDP 结果为准，构建体积不等同运行时网络/解析收益。
- **失败与回滚**：异步块加载失败会记录控制台错误并保留正常占位/无图表状态，不影响其他卡片和记录功能。若简单视图出现空白、布局溢出、图表报错或完整模式切换异常，先修复；无法在本轮稳定则回退到 v1.4（`2cdb109`）并保留记录，不发布破损版本。

## 步骤

- [x] 记录 v1.4 前端构建体积、运行时资源、DOM/内存与 reload 里程碑基线。
- [x] 拆分 ECharts 基础/扩展注册并实现 `Chart.vue` 按需加载；前端构建通过。
- [x] 保留 `ScreenChart` 为静态依赖；将完整模式专属卡片/树图/应用行改为异步组件，拆分 `REST_ID` / `lanesNeed` 小工具。
- [x] 构建 release 并在真实数据上验证：简单视图 4 卡片/1 canvas、完整视图 8 卡片/2 canvas、切换与 localStorage 记忆、无控制台异常。
- [x] 采集优化后的 CDP 资源/里程碑数据，复核工作集与数据库完整性。
- [x] 截图 `docs/screenshot-v1.5.png`，更新 README/CHANGELOG/DEVLOG/方案状态并同步版本。
- [x] 运行 `cargo test --workspace` 与扩展 Node 测试。
- [x] 打包 zip + SHA256，Windows PowerShell 5.1 解压安装验证，检查哈希、Run 项、loopback、manifest、数据兼容。
- [x] 提交、打标签 `v1.5`、推送并创建 GitHub Release（zip + sha256）。

## 结果（2026-12-24）

| 指标（简单视图，缓存命中 reload） | v1.4 基线 | v1.5 最终 | 变化 |
| --- | ---: | ---: | --- |
| 已加载 JS（初始） | 1,440,751 B / 10 文件 | 1,170,343 B / 11 文件 | −270,408 B（−18.8%） |
| 已加载 CSS（初始） | 123,898 B | 91,087 B | −32,811 B（−26.5%） |
| DOM 节点（初始） | 391 | 382 | −9 |
| 可见卡片 / canvas | 4 / 1 | 4 / 1 | 不变 |
| 完整模式 | 8 卡片（未单独测全量字节） | 8 卡片 / 2 canvas，16 JS 共 1,391,463 B | 扩展模块按需加载 |
| 启动后工作集 | 40.7–41.0 MB（3 次） | 40.6 MB（1 次） | 单次采样，不作严格结论 |
| reload 外壳/首卡中位数 | 79.3 ms | 74.1 ms | −5.2 ms |
| reload 屏幕时间 canvas 中位数 | 127.4 ms | 116.3 ms | −11.1 ms；首轮 162.3 ms 保留 |

- 初版将 `ScreenChart` 改为异步组件时，reload 的 canvas 中位数为 180.7 ms，比基线慢约 42%；改为静态依赖让概览块与 `Chart` 基础块并行加载后降为 116.3 ms。异步拆分只保留给完整模式专属组件。
- 测试与构建：`npm run build` 通过（1164 modules，1.33 s）；`cargo test --workspace` 409 passed / 0 failed / 7 ignored；扩展 Node 测试 3 passed；release 构建 2m31s。
- 可执行文件：`target\release\kokatai.exe` 17,006,592 字节，SHA-256 `8ae9bbfc00fb05c43b3c26966824caa96c68f6a0df7c5c622b71a7f8e8716fcf`。
- 截图：`docs/screenshot-v1.5.png`（1440×900，112,967 字节），简单视图 4 张卡片；CDP 无运行时异常/控制台错误。
- 打包安装：Windows PowerShell 5.1 下 `scripts\package.ps1` 与解压后的 `install.ps1` 均退出 0；安装后的 exe 哈希与产物一致；Run 项指向 `%LOCALAPPDATA%\Programs\KOKATai\kokatai.exe --selfStart`；仅监听 `127.0.0.1:8908`；扩展版本 1.5 并成功重连；既有 4.7 MB 数据库无新增表/列，`PRAGMA integrity_check=ok`。
- 发布：`v1.5` 标签与 GitHub Release 资产（zip + `.sha256`）已上传并校验；发布包哈希以 Release 页与 `.sha256` 文件为准。

## 验证方式

- `cd app; npm run build`：`vue-tsc --noEmit` 与 Vite 构建通过。
- `cargo test --workspace`：全部通过（以本次输出为准）；`node --test extension\tests\service-worker.test.mjs`：3 passed。
- `cargo build --release -p kokatai-app --features custom-protocol`：生成可运行 `target\release\kokatai.exe`。
- CDP 实机验证脚本：启动真实数据，确认简单模式 `viewMode=simple`、`.ov > *` 为 4、`canvas` 为 1；点击切换到完整模式后 `.ov > *` 为 8、canvas 为 2、`HeatCard`/`TreemapChart` 可见；切回简单模式并刷新后仍为 simple；记录资源大小、DOM/堆/工作集和首张卡片/屏幕时间图表时间。
- 截图 `docs/screenshot-v1.5.png` 需显示简单视图且新图标正常。
- `scripts\package.ps1` 打包；解压后 Windows PowerShell 5.1 运行 `install.ps1`；核对安装 exe 哈希、Run 项、`127.0.0.1:8908`、manifest 版本、日志无错误与 SQLite `integrity_check=ok`。

## 不卡死计数

- 单步失败重试上限 3 次；超过 3 次记录失败签名并换实现路径。
- 构建/打包失败只在本次验证轮内修复；不得通过放宽断言或跳过版本校验通过。
- 实机验证如受锁屏、旧进程占用影响，记录阻塞并采用等价可验证路径；无法验证的项目明确标记为未验证。
