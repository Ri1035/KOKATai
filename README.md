<p align="center">
  <img src="app/src-tauri/icons/icon.png" width="108" height="108" alt="KOKATai 图标">
</p>

<h1 align="center">KOKATai</h1>

<p align="center">
  <strong>本地优先的 Windows 自动时间统计工具</strong><br>
  Rust 驱动 · 单文件低占用 · 零账号零上传 · 把屏幕上的每一分钟讲清楚
</p>

<p align="center">
  <a href="https://kokatai.pages.dev"><img src="https://img.shields.io/badge/Website-kokatai.pages.dev-ea580c?style=flat-square" alt="官方网站"></a>
  <a href="https://github.com/Ri1035/KOKATai/releases/latest"><img src="https://img.shields.io/github/v/release/Ri1035/KOKATai?label=release&style=flat-square" alt="最新 Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-2563eb?style=flat-square" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?style=flat-square" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-18181b?style=flat-square&logo=rust&logoColor=white" alt="Rust + Tauri 2">
</p>

<p align="center">
  <a href="https://kokatai.pages.dev">宣传页</a> · <a href="#下载">下载安装</a> · <a href="#核心特性">核心特性</a> · <a href="#性能与内存">性能与内存</a> · <a href="#数据与隐私">数据与隐私</a> · <a href="#开发与构建">开发</a> · <a href="#文档索引">文档</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshot-v2.2-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-v2.2.png">
    <img src="docs/screenshot-v2.2.png" alt="KOKATai v2.2 概览视图" width="880">
  </picture>
</p>

<p align="center"><sub>v2.2 概览视图（自动跟随浅色 / 深色模式展示）：默认浅色主题、精简 5 大分类、全局周期联动与原生 SVG 屏幕时间图</sub></p>

> [!TIP]
> **完全本地运行**：所有统计数据、窗口标题与浏览器访问记录仅存储在 `%LOCALAPPDATA%\KOKATai\Data\data.db`，默认零网络上报、无需注册账号。

---

## 核心特性

| 模块 | 亮点说明 |
| --- | --- |
| **三时模型与离屏构成** | 窗口开启即累计入「**总时间**」（`活跃时间 + 静止时间 = 总时间`），主界面默认直接展示总时间；点击概览屏幕总时长弹出居中**时间构成**视图，一眼看清活跃 / 静止占比及 **锁屏 / 休眠 / 关机** 三类离屏时长。支持 `5 / 15 / 30 / 60 分钟` 静止阈值快捷档（默认 30 分钟）与「媒体与全屏保持活跃」开关。 |
| **5 类智能规则库** | 精简为 5 大应用分类（开发与 AI · 办公与创作 · 浏览与沟通 · 影音娱乐 · 系统与工具）与 5 大网站分类，全面采用 `*.domain.com` 子域通配并支持应用描述（Description）兜底匹配，覆盖 350+ 常见国内外软件与站点。 |
| **全页联动概览** | 默认「简洁」4 张核心卡片（原生 SVG 屏幕时间图，0 canvas），顶部栏一键切换「完整」8 卡；全局单一时间源跨页同步，支持单日 24 小时视图与「昨天 / 今天」一键直达。 |
| **分类与设置重构** | 分类页移除占地未分类卡片，全高展示分类账本并优化窄窗排版（消除右侧按钮裁切）；设置页改为**点击切换独立子页**（保留跨页实时搜索），新增专属「**未分类**」批量整理与智能重排页；全部提示统一为顶部居中圆角胶囊。 |
| **多浏览器扩展监测** | 随程序附带 Chromium Manifest V3 扩展（Chrome / Edge / Brave 等）；设置 › 网站统计通过三层检测实时展示「扩展已安装在 xx」、在线状态与版本号，断线本地缓存最多 500 条补发记录。 |
| **极致后台省电省内存** | Rust 核心用 `Condvar` 条件等待替代高频轮询，静止 / 锁屏 / 暂停自动退避至 3 秒低频采样；托盘空闲 3 分钟自动释放 WebView2 子进程，后台静默常驻仅 **~6.8 MB 工作集 / ~4.0 MB 私有内存**。 |

---

## 下载

<p align="center">
  <a href="https://github.com/Ri1035/KOKATai/releases/download/v2.2/KOKATai-v2.2-windows-x64-setup.exe"><img src="https://img.shields.io/badge/Windows_Setup-v2.2-2ea44f?style=for-the-badge&logo=windows11&logoColor=white" alt="下载 Windows 安装包"></a>
  <a href="https://github.com/Ri1035/KOKATai/releases/download/v2.2/KOKATai-v2.2-windows-x64.zip"><img src="https://img.shields.io/badge/Portable_ZIP-v2.2-0969da?style=for-the-badge&logo=windows&logoColor=white" alt="下载便携版"></a>
  <a href="https://github.com/Ri1035/KOKATai/releases/download/v2.2/KOKATai-extension-v2.2.zip"><img src="https://img.shields.io/badge/Chrome_Extension-v2.2-4285f4?style=for-the-badge&logo=googlechrome&logoColor=white" alt="下载浏览器扩展"></a>
</p>

> [!NOTE]
> 运行环境：Windows 10 / 11 x64 与 WebView2 Runtime（Windows 11 及新版 Edge 通常已自带；缺失时安装器会自动引导安装）。所有发布附件均附带 `.sha256` 校验文件，可用 `Get-FileHash -Algorithm SHA256 <文件名>` 核验。

### 一键安装（推荐）

从 [GitHub Releases](https://github.com/Ri1035/KOKATai/releases/latest) 或 [Gitee 发行版](https://gitee.com/Ri1035/KOKATai/releases) 下载 `KOKATai-v2.2-windows-x64-setup.exe` 并双击运行：

1. 安装到当前用户目录 `%LOCALAPPDATA%\Programs\KOKATai`，无需管理员权限。
2. 覆盖升级会自动优雅退出运行中的旧实例（`kokatai.exe --quit`），**完整保留** `%LOCALAPPDATA%\KOKATai` 中的全部历史记录。
3. 内置 `extension\chrome` 与 `扩展安装说明.md`；启动后前往 `设置 › 网站统计` 一键打开目录并加载扩展即可统计网页用时。

<details>
<summary><strong>便携 ZIP 手动安装、独立扩展与命令行优雅退出</strong></summary>

#### 便携 / 脚本安装
下载 `KOKATai-v2.2-windows-x64.zip` 解压即可直接运行 `kokatai.exe`，或执行压缩包内的脚本完成注册与开机自启配置：

```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

可选参数：`-InstallDir`、`-NoStartup`、`-NoStart`。

#### 单独安装浏览器扩展
下载 `KOKATai-extension-v2.2.zip` 解压后，在 Chrome / Edge / Brave 扩展管理页开启「开发者模式」，选择「加载已解压的扩展程序」并指向 `chrome` 目录。

#### 命令行优雅退出
```powershell
kokatai.exe --quit
```
向正在运行的实例发送安全退出信号（即使窗口已释放、仅在托盘静默运行），保存窗口位置、落盘缓冲并正常退出。

</details>

---

## 性能与内存

KOKATai 将全部采集、存储与本地通信沉入单进程 Rust 核心，并在 v2.0–v2.2 持续治理后台内存与 CPU 唤醒频率：

| 指标 | v1.9（旧基线） | v2.1 | **v2.2（当前）** |
| --- | --- | --- | --- |
| 后台托盘静默常驻（`--selfStart` / 空闲释放后） | ~530 MB（多进程） | 6.1 MB WS / 4.1 MB Priv | **6.8 MB WS / 4.0 MB Priv（单进程）** |
| 后台采样 CPU 唤醒频率（静止 / 锁屏 / 暂停） | 10 次/秒（100ms 轮询） | 10 次/秒 | **0.33 次/秒（−97%，`Condvar` + 3s 退避）** |
| 暂停 / 退出响应延迟 | ≤ 100 ms | ≤ 100 ms | **< 1 ms（事件即时唤醒）** |
| 完整模式 8 卡冷启动 CDP 中位数（3 次） | — | — | **631 ms**（宿主工作集 38.2 MiB） |
| 简洁模式默认首屏 | 0 canvas · 4 卡 | 625 ms · 0 canvas · 4 卡 | **保持 0 canvas · 4 卡 · 零新增依赖** |

<details>
<summary><strong>本地架构与三时采集管线（Mermaid）</strong></summary>

```mermaid
flowchart LR
  subgraph OS["Windows 本地信号（纯 Rust）"]
    FG["前台窗口 / 标题"]
    IN["键鼠 & 手柄空闲"]
    MD["音频峰值 & 全屏"]
    SY["锁屏 / 休眠 / 开机时钟"]
  end

  subgraph EXT["Chromium MV3 扩展"]
    TAB["当前标签页时长<br/>(断线缓存 ≤ 500 条)"]
  end

  subgraph CORE["kokatai.exe · tai-core（单进程）"]
    TR["Tracker 循环<br/>Condvar 等待 + 1s/3s 自适应退避"]
    SM["三时状态机<br/>活跃 + 静止 = 总时间"]
    WS["WebSocket<br/>127.0.0.1:8908"]
    CL["5 类智能规则引擎<br/>进程 / 路径 / 描述 / *.域名"]
    DB[("SQLite WAL<br/>%LOCALAPPDATA%\\KOKATai")]
  end

  subgraph UI["按需 WebView2 界面（空闲 3 分钟自动释放）"]
    VUE["Vue 3 + 原生 SVG + ECharts<br/>概览 · 时间构成弹窗 · 明细 · 分类 · 单页设置"]
  end

  FG & IN & MD & SY --> TR --> SM --> CL --> DB
  TAB --> WS --> CL
  DB <--> VUE
```

</details>

---

## 数据与隐私

| 项目 | 说明 |
| --- | --- |
| 数据目录 | `%LOCALAPPDATA%\KOKATai`（`Data\data.db`、`Data\AppConfig.json`、`Log\`、图标缓存） |
| 采集范围 | 前台应用、窗口标题（可随时关闭或按应用忽略）、浏览器当前标签页 |
| 网站服务 | `ws://127.0.0.1:8908/TaiWebSentry`，仅绑定本机回环地址，外部不可访问 |
| 网络行为 | 默认**零上传、无遥测、无账号**；更新检查默认关闭，仅手动触发时查询本仓库 Release |
| 沙箱隔离 | 设置环境变量 `TAI_ROOT` 可完全隔离数据目录，且自动跳过系统自启与 8908 端口占用 |

<details>
<summary><strong>从旧版升级（v1.x / v2.0 / v2.1 / 原版 Tai）与卸载说明</strong></summary>

| 起点 | 升级做法 |
| --- | --- |
| **KOKATai v2.0 – v2.1** | 直接运行 `KOKATai-v2.2-windows-x64-setup.exe` 覆盖安装，历史数据 100% 保留；首次启动自动执行一次性 5 类模板整合与智能补全；在浏览器扩展管理页重新加载 `2.2` 扩展即可。 |
| **KOKATai v1.0 – v1.9** | 覆盖安装并启动，沿用 `%LOCALAPPDATA%\KOKATai`；扩展页重新加载新版扩展。 |
| **旧版 Tai（1.x .NET）** | 进入 `设置 › 数据 › 导入…` 选择旧版目录或备份文件合并/替换，导入前自动创建安全备份。 |

**卸载**：通过 Windows「设置 › 应用」卸载，或运行安装目录下的 `uninstall.exe`。默认仅移除程序、快捷方式与自启项，**保留** `%LOCALAPPDATA%\KOKATai` 历史数据（仅勾选「删除应用数据」时才一并清理）。

</details>

---

## 开发与构建

环境要求：Rust 1.85+、Node.js 20+、npm。

<details>
<summary><strong>常用开发、测试、基准与打包命令</strong></summary>

```powershell
# 安装前端依赖并构建
cd app; npm ci; npm run build; cd ..

# 运行全套校验（版本一致性、2191 条中英词条平衡、前端构建、420 项 Rust 单元测试与扩展测试）
powershell -ExecutionPolicy Bypass -File .\scripts\verify.ps1

# 打包发布（构建 NSIS 安装包、便携 ZIP、独立扩展 ZIP、生成 .sha256 并自动校验产物）
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1

# 仅重新打包已有构建输出（改动文档或脚本时）
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1 -SkipBuild

# 首屏冷启动性能基线（先退出运行中的 KOKATai）
node scripts\perf-cdp.mjs --runs 3 --json "$env:TEMP\kokatai-perf.json"
```

#### 目录结构
```text
app/                    Vue 3 + TypeScript + Tauri 2 桌面端
  src/                  页面、图表组件、设置与中英文语言包
  src-tauri/            Tauri 壳、IPC 命令、托盘、WebView2 生命周期与 NSIS 模板
crates/tai-core/        Win32 采集器、三时状态机、SQLite 层、智能分类与本地 WebSocket
extension/chrome/       Chromium Manifest V3 浏览器扩展
scripts/                校验（verify.ps1）、打包（package.ps1）、安装与 CDP 性能基准
docs/                   方案文档、开发日志与亮/暗脱敏截图
```

</details>

---

## 版本演进与文档索引

<details>
<summary><strong>从 v1.3 到 v2.2 的主要演进记录</strong></summary>

| 版本 | 核心里程碑 |
| --- | --- |
| **v2.2** | 三时模型（活跃 + 静止 = 总时间）与时间构成弹窗、锁屏/休眠/关机离屏记录、`5/15/30/60m` 静止快捷档与媒体/全屏保活、`Condvar` + 3s 退避低唤醒采集、5 类智能规则库与一次性迁移、分类页重构与窄窗防裁切、单页点击式设置页 + 专属未分类页 + 默认浅色主题、顶部居中圆角胶囊提示、全链路两位版本号 `v2.2`。 |
| **v2.1** | 多浏览器扩展三层监测（展示「扩展已安装在 xx」、在线状态与版本）、亮/暗卡片层次与原生 SVG 渐变等 5 项轻量抛光。 |
| **v2.0** | 全局单一时间源与跨页联动、修复选 1 天空白与新增「昨天」、一键套用常用分类预设、WebView2 两级内存治理（后台托盘降至 ~6 MB）。 |
| **v1.7 – v1.9** | 原生 SVG 屏幕时间图（0 canvas，初始 JS −43.2%）、数据体检与 SQLite 压缩、`verify.ps1` 与 `perf-cdp.mjs` 交付校验。 |
| **v1.3 – v1.6** | 全新猫形视觉、简洁 4 卡 / 完整 8 卡切换、ECharts 按需拆包、NSIS 一键安装器与内置扩展。 |

</details>

<details>
<summary><strong>项目文档索引</strong></summary>

| 文档 | 内容说明 |
| --- | --- |
| [CHANGELOG.md](CHANGELOG.md) | 各版本完整变更记录与验证摘要 |
| [docs/DEVLOG.md](docs/DEVLOG.md) | 实现细节、基准测试与发布验证日志 |
| [docs/plan-v2.2.md](docs/plan-v2.2.md) | v2.2 三时模型、性能调优、5 类规则库与 UI 重构方案 |
| [docs/plan-v2.1.md](docs/plan-v2.1.md) | v2.1 多浏览器扩展监测与轻量视觉美化方案 |
| [docs/plan-v2.0.md](docs/plan-v2.0.md) | v2.0 全局联动与 WebView2 后台内存治理方案 |
| [扩展安装说明.md](扩展安装说明.md) | 浏览器扩展安装、更新、多浏览器与排查步骤 |
| [KOKATai-重写方案.md](KOKATai-重写方案.md) | Rust + Tauri 2 重写范围、架构与验收记录 |

</details>

<details>
<summary><strong>已知限制与说明</strong></summary>

- 程序与安装包尚未进行商业代码签名，首次运行可能出现 Windows SmartScreen 提示。
- 浏览器扩展目前需通过开发者模式加载已解压目录；KOKATai 未运行时扩展仅本地缓存待补发记录。
- 静止时间及锁屏 / 休眠 / 关机三类离屏时长自 **v2.2** 起记录，不影响任何历史总时长数据；手动右键退出程序且未重启电脑的间隔不会误计入关机时长。
- 窗口在托盘空闲满 3 分钟后会自动销毁隐藏中的 WebView2 窗口以释放内存，下次点击托盘需约 0.5–0.7 秒重建界面。

</details>

---

## 许可与致谢

- 本项目遵循 [MIT License](LICENSE)。
- 底层数据格式兼容并致谢上游项目 [Tai](https://github.com/woijfwefw/Tai)（MIT，Copyright (c) 2022 Plan shit）。
- 图标与品牌素材由 KOKATai 独立绘制；版本规则采用两位版本号（如 `v2.2`），内部构建工具链元数据对应 `2.2.0`。
