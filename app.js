// KOKATai v2.1 Sanitized Interactive Workbench & UI Controller
// 100% synthetic generic developer/creator demo data — zero personal logs, URLs, or machine paths.

const PERIOD_DATA = {
  today: {
    label: "今天 · 24 小时视图",
    total: "4h 18m",
    delta: "+12%",
    sub: "比昨天同时 +28m · 其中网页 54m",
    hourlyApp: [0, 0, 0, 0, 0, 0, 0, 0, 12, 42, 54, 48, 22, 34, 46, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    hourlyWeb: [0, 0, 0, 0, 0, 0, 0, 0, 4, 14, 12, 8, 6, 4, 6, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    hourlyPrev: [0, 0, 0, 0, 0, 0, 0, 0, 8, 36, 48, 44, 18, 28, 38, 52, 46, 32, 14, 24, 38, 42, 18, 0],
    insights: [
      { text: "到现在比平时多用了 28 分钟", meta: "平时 3h 50m" },
      { text: "VS Code 集中在 9–12 点", meta: "已用 1h 52m" },
      { text: "常用 3 个应用占 74%", meta: "专注度高于平时" },
      { text: "连续 14 天保持日间规律节奏", meta: "零点后 0m" },
    ],
    cats: [
      { name: "开发", pct: 46, dur: "1h 58m", color: "#3b82f6" },
      { name: "浏览与文档", pct: 24, dur: "1h 02m", color: "#0ea5e9" },
      { name: "设计创作", pct: 15, dur: "39m", color: "#8b5cf6" },
      { name: "沟通协作", pct: 10, dur: "26m", color: "#16a34a" },
      { name: "办公工具", pct: 5, dur: "13m", color: "#ff6a2b" },
    ],
    apps: [
      { name: "VS Code", dur: "1h 52m", pct: 100, color: "#3b82f6", cat: "开发" },
      { name: "Microsoft Edge", dur: "54m", pct: 48, color: "#0ea5e9", cat: "浏览与文档" },
      { name: "Figma", dur: "39m", pct: 35, color: "#8b5cf6", cat: "设计创作" },
      { name: "Windows Terminal", dur: "24m", pct: 22, color: "#52525b", cat: "开发" },
      { name: "Notion", dur: "19m", pct: 17, color: "#16a34a", cat: "办公工具" },
      { name: "Spotify", dur: "10m", pct: 9, color: "#22c55e", cat: "休闲" },
    ],
    sites: [
      { host: "github.com", dur: "22m", share: "41%", cat: "代码托管" },
      { host: "docs.rs", dur: "11m", share: "20%", cat: "技术文档" },
      { host: "figma.com", dur: "9m", share: "17%", cat: "设计" },
      { host: "developer.mozilla.org", dur: "7m", share: "13%", cat: "技术文档" },
      { host: "notion.so", dur: "5m", share: "9%", cat: "知识库" },
    ],
  },
  yesterday: {
    label: "昨天 · 24 小时视图",
    total: "7h 24m",
    delta: "+16%",
    sub: "比前天 +1h 02m · 其中网页 1h 46m",
    hourlyApp: [0, 0, 0, 0, 0, 0, 0, 0, 14, 48, 56, 52, 20, 16, 44, 54, 50, 38, 12, 26, 42, 46, 22, 4],
    hourlyWeb: [0, 0, 0, 0, 0, 0, 0, 0, 6, 12, 16, 10, 8, 6, 14, 18, 12, 8, 4, 10, 14, 12, 6, 0],
    hourlyPrev: [0, 0, 0, 0, 0, 0, 0, 0, 10, 34, 42, 40, 16, 22, 36, 44, 42, 34, 18, 22, 32, 38, 16, 0],
    insights: [
      { text: "昨天比平时多用了 1.1 小时", meta: "平时 6h 18m" },
      { text: "上午 9–12 点连续高效编码", meta: "平均 52m / 小时" },
      { text: "常用 3 个应用占 68%", meta: "结构清晰集中" },
      { text: "github.com 与 docs.rs 合计 58m", meta: "占网页 55%" },
    ],
    cats: [
      { name: "开发", pct: 43, dur: "3h 11m", color: "#3b82f6" },
      { name: "浏览与文档", pct: 24, dur: "1h 46m", color: "#0ea5e9" },
      { name: "设计创作", pct: 16, dur: "1h 11m", color: "#8b5cf6" },
      { name: "沟通协作", pct: 11, dur: "49m", color: "#16a34a" },
      { name: "办公工具", pct: 6, dur: "27m", color: "#ff6a2b" },
    ],
    apps: [
      { name: "VS Code", dur: "2h 36m", pct: 100, color: "#3b82f6", cat: "开发" },
      { name: "Microsoft Edge", dur: "1h 46m", pct: 68, color: "#0ea5e9", cat: "浏览与文档" },
      { name: "Figma", dur: "1h 11m", pct: 46, color: "#8b5cf6", cat: "设计创作" },
      { name: "Windows Terminal", dur: "42m", pct: 27, color: "#52525b", cat: "开发" },
      { name: "Notion", dur: "34m", pct: 22, color: "#16a34a", cat: "办公工具" },
      { name: "Blender", dur: "21m", pct: 14, color: "#f97316", cat: "设计创作" },
      { name: "OBS Studio", dur: "14m", pct: 9, color: "#71717a", cat: "办公工具" },
    ],
    sites: [
      { host: "github.com", dur: "38m", share: "36%", cat: "代码托管" },
      { host: "docs.rs", dur: "20m", share: "19%", cat: "技术文档" },
      { host: "figma.com", dur: "18m", share: "17%", cat: "设计" },
      { host: "developer.mozilla.org", dur: "16m", share: "15%", cat: "技术文档" },
      { host: "bilibili.com", dur: "14m", share: "13%", cat: "学习视频" },
    ],
  },
  week: {
    label: "近 7 天 · 日均趋势",
    total: "45h 12m",
    delta: "+8%",
    sub: "日均 6h 27m · 网页累计 10h 40m",
    hourlyApp: [0, 0, 0, 0, 0, 0, 0, 4, 20, 46, 54, 48, 26, 24, 44, 52, 48, 36, 18, 28, 38, 34, 16, 2],
    hourlyWeb: [0, 0, 0, 0, 0, 0, 0, 0, 6, 12, 14, 12, 8, 8, 12, 14, 12, 10, 6, 10, 12, 10, 4, 0],
    hourlyPrev: [0, 0, 0, 0, 0, 0, 0, 2, 16, 40, 46, 42, 22, 24, 38, 46, 44, 34, 18, 24, 32, 30, 14, 0],
    insights: [
      { text: "本周日均 6h 27m，较上周稳步提升", meta: "上周 5h 58m" },
      { text: "周三专注时长达到本周峰值", meta: "单日 8h 12m" },
      { text: "开发类占比上升至 44%", meta: "累计 19h 54m" },
      { text: "已覆盖 2 个浏览器同步网页记录", meta: "Edge + Chrome" },
    ],
    cats: [
      { name: "开发", pct: 44, dur: "19h 54m", color: "#3b82f6" },
      { name: "浏览与文档", pct: 23, dur: "10h 24m", color: "#0ea5e9" },
      { name: "设计创作", pct: 17, dur: "7h 41m", color: "#8b5cf6" },
      { name: "沟通协作", pct: 10, dur: "4h 31m", color: "#16a34a" },
      { name: "办公工具", pct: 6, dur: "2h 42m", color: "#ff6a2b" },
    ],
    apps: [
      { name: "VS Code", dur: "15h 42m", pct: 100, color: "#3b82f6", cat: "开发" },
      { name: "Microsoft Edge", dur: "10h 40m", pct: 68, color: "#0ea5e9", cat: "浏览与文档" },
      { name: "Figma", dur: "7h 12m", pct: 46, color: "#8b5cf6", cat: "设计创作" },
      { name: "Windows Terminal", dur: "4h 12m", pct: 27, color: "#52525b", cat: "开发" },
      { name: "Notion", dur: "3h 36m", pct: 23, color: "#16a34a", cat: "办公工具" },
      { name: "Blender", dur: "2h 18m", pct: 15, color: "#f97316", cat: "设计创作" },
      { name: "OBS Studio", dur: "1h 32m", pct: 10, color: "#71717a", cat: "办公工具" },
    ],
    sites: [
      { host: "github.com", dur: "3h 48m", share: "36%", cat: "代码托管" },
      { host: "docs.rs", dur: "2h 06m", share: "20%", cat: "技术文档" },
      { host: "figma.com", dur: "1h 54m", share: "18%", cat: "设计" },
      { host: "developer.mozilla.org", dur: "1h 32m", share: "14%", cat: "技术文档" },
      { host: "stackoverflow.com", dur: "1h 20m", share: "12%", cat: "问答社区" },
    ],
  },
};

const HEATMAP_WEEK = [
  { day: "周一", sum: "6h 18m", hrs: [0,0,0,0,0,0,0,0,1,3,4,4,2,1,3,4,3,2,1,2,3,2,1,0] },
  { day: "周二", sum: "5h 42m", hrs: [0,0,0,0,0,0,0,0,1,4,4,3,1,2,3,3,3,2,0,1,2,2,0,0] },
  { day: "周三", sum: "8h 12m", hrs: [0,0,0,0,0,0,0,0,2,4,4,4,2,3,4,4,4,3,2,3,4,3,2,0] },
  { day: "周四", sum: "6h 05m", hrs: [0,0,0,0,0,0,0,0,1,3,4,3,2,2,3,4,3,2,1,2,2,2,1,0] },
  { day: "周五", sum: "7h 24m", hrs: [0,0,0,0,0,0,0,0,2,4,4,4,2,1,4,4,4,3,1,2,3,4,2,0] },
];

const BUMP_SERIES = [
  { name: "VS Code", color: "#3b82f6", ranks: [1, 1, 2, 1, 1, 1] },
  { name: "Edge", color: "#0ea5e9", ranks: [2, 2, 1, 2, 2, 2] },
  { name: "Figma", color: "#8b5cf6", ranks: [4, 3, 3, 3, 3, 3] },
  { name: "Terminal", color: "#16a34a", ranks: [3, 4, 4, 5, 4, 4] },
  { name: "Notion", color: "#f97316", ranks: [5, 5, 5, 4, 5, 5] },
];

const MONTH_HOURS = [4.2, 4.6, 5.1, 4.8, 5.4, 5.9, 5.2, 5.7, 6.1, 5.8, 6.0, 6.4];

const PACKAGES = {
  setup: {
    name: "KOKATai-v2.1-windows-x64-setup.exe",
    desc: "当前用户目录一键安装，无需管理员权限；内置 Chrome / Edge / Brave 扩展文件夹与图文安装说明，覆盖升级自动保留历史数据。",
    ghUrl: "https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-v2.1-windows-x64-setup.exe",
    shaUrl: "https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-v2.1-windows-x64-setup.exe.sha256",
    cmd: "Get-FileHash -Algorithm SHA256 .\\KOKATai-v2.1-windows-x64-setup.exe",
  },
  portable: {
    name: "KOKATai-v2.1-windows-x64.zip",
    desc: "绿色免安装压缩包，解压后双击 kokatai.exe 即可运行，亦附带 install.ps1 脚本用于一键注册至用户程序目录。",
    ghUrl: "https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-v2.1-windows-x64.zip",
    shaUrl: "https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-v2.1-windows-x64.zip.sha256",
    cmd: "Get-FileHash -Algorithm SHA256 .\\KOKATai-v2.1-windows-x64.zip",
  },
  extension: {
    name: "KOKATai-extension-v2.1.zip",
    desc: "Chromium Manifest V3 浏览器扩展独立包，解压后在 Edge / Chrome / Brave 扩展页开启开发者模式加载即可与本机 8908 端口同步。",
    ghUrl: "https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-extension-v2.1.zip",
    shaUrl: "https://github.com/Ri1035/KOKATai/releases/download/v2.1/KOKATai-extension-v2.1.zip.sha256",
    cmd: "Get-FileHash -Algorithm SHA256 .\\KOKATai-extension-v2.1.zip",
  },
};

const state = {
  period: "yesterday",
  density: "full",
  tab: "overview",
  classified: true,
  detailSub: "apps",
};

// Build SVG polyline/area path for 24h screen-time chart
function buildCurveSvg(data) {
  const W = 460;
  const H = 148;
  const padL = 26;
  const padR = 10;
  const padT = 12;
  const padB = 22;
  const pw = W - padL - padR;
  const ph = H - padT - padB;
  const xOf = (i) => padL + (i / 23) * pw;
  const yOf = (m) => padT + ph - (Math.min(60, m) / 60) * ph;

  const line = (arr) => arr.map((v, i) => `${i === 0 ? "M" : "L"}${xOf(i).toFixed(1)},${yOf(v).toFixed(1)}`).join(" ");
  const area = (arr) => `${line(arr)} L${xOf(23).toFixed(1)},${(padT + ph).toFixed(1)} L${xOf(0).toFixed(1)},${(padT + ph).toFixed(1)} Z`;

  const hoverZones = data.hourlyApp
    .map((m, i) => {
      const w = data.hourlyWeb[i];
      const cx = xOf(i).toFixed(1);
      const colW = (pw / 23).toFixed(1);
      return `<rect class="sc-hover" data-hr="${i}" data-app="${m}" data-web="${w}" x="${(Number(cx) - Number(colW) / 2).toFixed(1)}" y="${padT}" width="${colW}" height="${ph}" fill="transparent" />`;
    })
    .join("");

  return `
    <div class="chart-box">
      <div class="chart-tooltip" id="sc-tip"></div>
      <svg class="chart-svg" viewBox="0 0 ${W} ${H}" aria-label="24 小时屏幕时间曲线">
        <defs>
          <linearGradient id="scAppGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="var(--accent)" stop-opacity="0.28"/>
            <stop offset="100%" stop-color="var(--accent)" stop-opacity="0.01"/>
          </linearGradient>
          <linearGradient id="scWebGrad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="var(--navy)" stop-opacity="0.22"/>
            <stop offset="100%" stop-color="var(--navy)" stop-opacity="0.01"/>
          </linearGradient>
        </defs>
        <line x1="${padL}" y1="${yOf(60)}" x2="${W - padR}" y2="${yOf(60)}" stroke="var(--border)" stroke-dasharray="3 4"/>
        <line x1="${padL}" y1="${yOf(30)}" x2="${W - padR}" y2="${yOf(30)}" stroke="var(--border)" stroke-dasharray="3 4"/>
        <line x1="${padL}" y1="${yOf(0)}" x2="${W - padR}" y2="${yOf(0)}" stroke="var(--border)"/>
        <text x="0" y="${yOf(60) + 4}" fill="var(--subtle)" font-size="10">60m</text>
        <text x="0" y="${yOf(30) + 4}" fill="var(--subtle)" font-size="10">30m</text>
        <text x="8" y="${yOf(0) + 4}" fill="var(--subtle)" font-size="10">0</text>
        <text x="${xOf(0)}" y="${H - 4}" fill="var(--subtle)" font-size="10">0</text>
        <text x="${xOf(6) - 4}" y="${H - 4}" fill="var(--subtle)" font-size="10">6</text>
        <text x="${xOf(12) - 6}" y="${H - 4}" fill="var(--subtle)" font-size="10">12</text>
        <text x="${xOf(18) - 6}" y="${H - 4}" fill="var(--subtle)" font-size="10">18</text>
        <path d="${line(data.hourlyPrev)}" fill="none" stroke="var(--border-strong)" stroke-width="1.3" stroke-dasharray="3 3" stroke-linecap="round"/>
        <path d="${area(data.hourlyApp)}" fill="url(#scAppGrad)"/>
        <path d="${line(data.hourlyApp)}" fill="none" stroke="var(--accent)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
        <path d="${area(data.hourlyWeb)}" fill="url(#scWebGrad)"/>
        <path d="${line(data.hourlyWeb)}" fill="none" stroke="var(--navy)" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>
        <line id="sc-guide" x1="0" y1="${padT}" x2="0" y2="${padT + ph}" stroke="var(--accent)" stroke-width="1" stroke-dasharray="2 2" opacity="0"/>
        ${hoverZones}
      </svg>
    </div>
  `;
}

function buildBumpSvg() {
  const W = 440;
  const H = 148;
  const padL = 22;
  const padR = 86;
  const padT = 14;
  const padB = 22;
  const pw = W - padL - padR;
  const ph = H - padT - padB;
  const weeks = ["W1", "W2", "W3", "W4", "W5", "W6"];
  const xOf = (i) => padL + (i / 5) * pw;
  const yOf = (r) => padT + ((r - 1) / 4) * ph;

  const lanes = BUMP_SERIES.map((s, idx) => {
    const d = s.ranks.map((r, i) => `${i === 0 ? "M" : "L"}${xOf(i).toFixed(1)},${yOf(r).toFixed(1)}`).join(" ");
    const restOp = idx < 3 ? 1 : 0.65;
    const pts = s.ranks
      .map((r, i) => `<circle cx="${xOf(i).toFixed(1)}" cy="${yOf(r).toFixed(1)}" r="${i === 5 ? 4 : 2.8}" fill="${s.color}"/>`)
      .join("");
    const endY = yOf(s.ranks[5]) + 4;
    return `
      <g class="bump-lane" data-lane="${idx}" data-rest="${restOp}" style="opacity:${restOp}">
        <path d="${d}" fill="none" stroke="${s.color}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
        ${pts}
        <text x="${W - padR + 10}" y="${endY}" fill="var(--ink)" font-size="11" font-weight="600">${s.name}</text>
      </g>
    `;
  }).join("");

  const axis = weeks
    .map((w, i) => `<text x="${xOf(i) - 8}" y="${H - 4}" fill="var(--subtle)" font-size="10">${w}</text>`)
    .join("");

  return `<svg class="chart-svg" id="wb-bump-svg" viewBox="0 0 ${W} ${H}" aria-label="近 8 周应用排名走势">${axis}${lanes}</svg>`;
}

function renderOverview(data) {
  const isSimple = state.density === "simple";
  const cats = state.classified
    ? data.cats
    : [{ name: "未分类", pct: 100, dur: data.total, color: "var(--border-strong)" }];

  const catSegs = cats.map((c) => `<div class="cat-seg" style="width:${c.pct}%;background:${c.color}"></div>`).join("");
  const catLegend = cats
    .map(
      (c) => `
      <div class="cat-leg-row">
        <span class="cat-leg-left"><i class="cat-dot" style="background:${c.color}"></i>${c.name}</span>
        <span>${c.dur} · ${c.pct}%</span>
      </div>`
    )
    .join("");

  const heatRows = HEATMAP_WEEK.map((row) => {
    const cells = row.hrs
      .map((lvl, h) => {
        const op = lvl === 0 ? 0 : [0, 0.22, 0.45, 0.72, 1][lvl];
        const bg = lvl === 0 ? "var(--bg)" : `color-mix(in srgb, var(--accent) ${Math.round(op * 100)}%, var(--surface))`;
        return `<span class="heat-cell" style="background:${bg}" title="${row.day} ${h}:00–${h + 1}:00"></span>`;
      })
      .join("");
    return `<div class="heat-row"><span class="heat-day">${row.day}</span>${cells}<span class="heat-sum">${row.sum}</span></div>`;
  }).join("");

  const [s0, s1, s2, s3, s4] = data.sites;
  const mBars = MONTH_HOURS.map(
    (h, idx) => `
      <div class="mbar-col">
        <div class="mbar-fill ${idx === 11 ? "is-now" : ""}" style="height:${Math.round((h / 7) * 100)}%" title="${idx + 1}月日均 ${h}h"></div>
        <span class="mbar-lbl">${idx + 1}</span>
      </div>`
  ).join("");

  return `
    <div class="wb-grid ${isSimple ? "is-simple" : ""}">
      <article class="wb-card">
        <div class="wb-card-head">
          <div>
            <span class="wb-card-title">屏幕时间</span>
            <span class="wb-big-total" style="margin-left:10px">${data.total}</span>
            <span class="wb-delta">${data.delta}</span>
          </div>
          <span class="wb-card-sub">${data.label}</span>
        </div>
        ${buildCurveSvg(data)}
        <div class="wb-card-sub">${data.sub}</div>
      </article>

      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">洞察</span>
          <span class="wb-card-sub">和你平时比</span>
        </div>
        <div class="ins-list">
          ${data.insights.map((it) => `<div class="ins-row"><strong>${it.text}</strong><span>${it.meta}</span></div>`).join("")}
        </div>
      </article>

      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">分类</span>
          <span class="wb-card-sub">${state.classified ? "已归类 96%" : "未分类 100%"}</span>
        </div>
        <div class="cat-strip">${catSegs}</div>
        <div class="cat-legend">${catLegend}</div>
        <button type="button" class="cat-starter-btn" id="toggle-starter-btn">
          ${state.classified ? "预览未分类状态" : "一键套用常用分类"}
        </button>
      </article>

      ${
        isSimple
          ? `
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">应用排行</span>
          <span class="wb-card-sub">按使用时长</span>
        </div>
        <div class="rank-list">
          ${data.apps
            .slice(0, 5)
            .map(
              (a) => `
            <div class="rank-row">
              <span class="rank-name">${a.name}</span>
              <div class="rank-track"><div class="rank-fill" style="width:${a.pct}%;background:${a.color}"></div></div>
              <span class="rank-val">${a.dur}</span>
            </div>`
            )
            .join("")}
        </div>
      </article>`
          : `
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">时段热力</span>
          <span class="wb-card-sub">每天 × 24 小时</span>
        </div>
        <div class="heat-grid">${heatRows}</div>
      </article>

      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">网站分布</span>
          <span class="wb-card-sub">面积 = 浏览时长</span>
        </div>
        <div class="treemap">
          <div class="tm-cell tm-main">
            <strong>${s0.host}</strong>
            <span>${s0.dur} · ${s0.share}</span>
          </div>
          <div class="tm-side">
            <div class="tm-cell"><strong>${s1.host}</strong><span>${s1.dur}</span></div>
            <div class="tm-cell"><strong>${s2.host}</strong><span>${s2.dur}</span></div>
            <div class="tm-cell"><strong>${s3.host}</strong><span>${s3.dur}</span></div>
            <div class="tm-cell"><strong>${s4.host}</strong><span>${s4.dur}</span></div>
          </div>
        </div>
      </article>

      <article class="wb-card wb-card-rank">
        <div class="wb-card-head">
          <span class="wb-card-title">应用排行</span>
          <span class="wb-card-sub">共 ${data.apps.length} 个示例应用</span>
        </div>
        <div class="rank-list">
          ${data.apps
            .map(
              (a) => `
            <div class="rank-row">
              <span class="rank-name">${a.name}</span>
              <div class="rank-track"><div class="rank-fill" style="width:${a.pct}%;background:${a.color}"></div></div>
              <span class="rank-val">${a.dur}</span>
            </div>`
            )
            .join("")}
        </div>
      </article>

      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">应用走势 · 近 8 周</span>
          <span class="wb-card-sub">悬停任意线条高亮</span>
        </div>
        ${buildBumpSvg()}
      </article>

      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">近 12 月</span>
          <span class="wb-card-sub">本月日均 6.4h</span>
        </div>
        <div class="month-bars">${mBars}</div>
      </article>`
      }
    </div>
  `;
}

function renderDetails(data) {
  const isApps = state.detailSub === "apps";
  const rows = isApps
    ? data.apps.map((a) => `<div class="detail-row"><strong>${a.name}</strong><span>${a.cat}</span><span class="detail-dur">${a.dur}</span></div>`).join("")
    : data.sites.map((s) => `<div class="detail-row"><strong>${s.host}</strong><span>${s.cat}</span><span class="detail-dur">${s.dur}</span></div>`).join("");

  return `
    <div class="wb-subgrid">
      <article class="wb-card">
        <div class="wb-card-head">
          <div class="seg-group" id="wb-detail-sub" role="tablist">
            <button type="button" class="seg-btn ${isApps ? "active" : ""}" data-dsub="apps">应用明细</button>
            <button type="button" class="seg-btn ${!isApps ? "active" : ""}" data-dsub="sites">网站明细</button>
          </div>
          <span class="wb-card-sub">${data.label}</span>
        </div>
        <div class="detail-table">${rows}</div>
      </article>
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">时段活跃节奏</span>
          <span class="wb-card-sub">与顶栏日期自动保持一致</span>
        </div>
        ${buildCurveSvg(data)}
        <div class="wb-card-sub">在桌面端点击任意应用或网站，可继续钻取单日小时分布与按窗口标题统计。</div>
      </article>
    </div>
  `;
}

function renderCategories(data) {
  const presets = [
    { name: "开发", rules: "code.exe, devenv*, wt.exe, cargo*, git*", pct: 43, color: "#3b82f6" },
    { name: "浏览与文档", rules: "msedge.exe, chrome.exe, github.com, docs.rs", pct: 24, color: "#0ea5e9" },
    { name: "设计创作", rules: "figma*, blender*, photoshop*, illustrator*", pct: 16, color: "#8b5cf6" },
    { name: "沟通协作", rules: "slack*, teams*, discord*, thunderbird*", pct: 11, color: "#16a34a" },
    { name: "办公工具", rules: "notion*, obsidian*, winword*, excel*", pct: 6, color: "#ff6a2b" },
  ];
  return `
    <div class="wb-subgrid">
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">预设分类与通配规则</span>
          <span class="wb-card-sub">7 应用 + 6 网站 · 200 条规则</span>
        </div>
        <div class="detail-table">
          ${presets
            .map(
              (p) => `
            <div class="detail-row">
              <strong><i class="cat-dot" style="display:inline-block;margin-right:8px;background:${p.color}"></i>${p.name}</strong>
              <span><code>${p.rules}</code></span>
              <span class="detail-dur">${p.pct}%</span>
            </div>`
            )
            .join("")}
        </div>
      </article>
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">当前周期归类占比</span>
          <span class="wb-card-sub">${data.total}</span>
        </div>
        <div class="cat-strip">${data.cats.map((c) => `<div class="cat-seg" style="width:${c.pct}%;background:${c.color}"></div>`).join("")}</div>
        <div class="cat-legend">
          ${data.cats.map((c) => `<div class="cat-leg-row"><span class="cat-leg-left"><i class="cat-dot" style="background:${c.color}"></i>${c.name}</span><span>${c.dur}</span></div>`).join("")}
        </div>
      </article>
    </div>
  `;
}

function renderExtensions() {
  return `
    <div class="wb-subgrid">
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">设置 › 网站统计 · 浏览器扩展状态</span>
          <span class="wb-card-sub">ws://127.0.0.1:8908</span>
        </div>
        <div class="wb-card-sub">扩展已安装在 Microsoft Edge、Google Chrome（支持同时监测多款 Chromium 浏览器）</div>
        <div class="detail-table">
          <div class="detail-row"><strong>Microsoft Edge</strong><span style="color:var(--green)">已安装 · 运行中</span><span class="detail-dur">v2.1</span></div>
          <div class="detail-row"><strong>Google Chrome</strong><span style="color:var(--green)">已安装 · 运行中</span><span class="detail-dur">v2.1</span></div>
          <div class="detail-row"><strong>Brave</strong><span>未检测到扩展</span><span class="detail-dur">MV3</span></div>
        </div>
      </article>
      <article class="wb-card">
        <div class="wb-card-head">
          <span class="wb-card-title">三层检测与断线保护</span>
          <span class="wb-card-sub">零数据库迁移</span>
        </div>
        <div class="ins-list">
          <div class="ins-row"><strong>实时 WebSocket 会话监测</strong><span>自动展示在线数</span></div>
          <div class="ins-row"><strong>持久化已连浏览器记忆</strong><span>关闭浏览器仍记住状态</span></div>
          <div class="ins-row"><strong>按需读取扩展清单版本</strong><span>精准识别解包扩展</span></div>
          <div class="ins-row"><strong>扩展端 500 条离线队列</strong><span>重启后自动补发</span></div>
        </div>
      </article>
    </div>
  `;
}

function renderWorkbench() {
  const body = document.getElementById("wb-body");
  const data = PERIOD_DATA[state.period];
  if (!body || !data) return;

  if (state.tab === "overview") body.innerHTML = renderOverview(data);
  else if (state.tab === "details") body.innerHTML = renderDetails(data);
  else if (state.tab === "categories") body.innerHTML = renderCategories(data);
  else body.innerHTML = renderExtensions();

  // Wire interactive Screen Time hover tooltip
  const tip = body.querySelector("#sc-tip");
  const guide = body.querySelector("#sc-guide");
  body.querySelectorAll(".sc-hover").forEach((rect) => {
    rect.addEventListener("mouseenter", () => {
      if (!tip || !guide) return;
      const hr = rect.getAttribute("data-hr");
      const appM = rect.getAttribute("data-app");
      const webM = rect.getAttribute("data-web");
      const x = Number(rect.getAttribute("x")) + Number(rect.getAttribute("width")) / 2;
      guide.setAttribute("x1", String(x));
      guide.setAttribute("x2", String(x));
      guide.setAttribute("opacity", "0.8");
      tip.textContent = `${hr}:00–${Number(hr) + 1}:00 · 总计 ${appM}m (网页 ${webM}m)`;
      tip.classList.add("visible");
    });
  });
  const svgBox = body.querySelector(".chart-box");
  if (svgBox && tip && guide) {
    svgBox.addEventListener("mouseleave", () => {
      tip.classList.remove("visible");
      guide.setAttribute("opacity", "0");
    });
  }

  // Wire interactive Bump Chart lane focus
  const bumpSvg = body.querySelector("#wb-bump-svg");
  if (bumpSvg) {
    const lanes = Array.from(bumpSvg.querySelectorAll(".bump-lane"));
    lanes.forEach((lane) => {
      lane.addEventListener("mouseenter", () => {
        const active = lane.getAttribute("data-lane");
        lanes.forEach((other) => {
          const isMe = other.getAttribute("data-lane") === active;
          other.style.opacity = isMe ? "1" : "0.18";
          const path = other.querySelector("path");
          if (path) path.setAttribute("stroke-width", isMe ? "2.8" : "1.8");
        });
      });
    });
    bumpSvg.addEventListener("mouseleave", () => {
      lanes.forEach((other) => {
        other.style.opacity = other.getAttribute("data-rest") || "1";
        const path = other.querySelector("path");
        if (path) path.setAttribute("stroke-width", "2");
      });
    });
  }

  // Wire starter categories toggle inside Overview
  const starterBtn = body.querySelector("#toggle-starter-btn");
  if (starterBtn) {
    starterBtn.addEventListener("click", () => {
      state.classified = !state.classified;
      renderWorkbench();
    });
  }

  // Wire Details sub-tab
  const dSub = body.querySelector("#wb-detail-sub");
  if (dSub) {
    dSub.addEventListener("click", (e) => {
      const btn = e.target.closest("button[data-dsub]");
      if (!btn) return;
      state.detailSub = btn.getAttribute("data-dsub");
      renderWorkbench();
    });
  }
}

// Theme toggle (syncs page + workbench seamlessly)
function toggleTheme() {
  const root = document.documentElement;
  const isDark = root.getAttribute("data-theme") === "dark";
  root.setAttribute("data-theme", isDark ? "light" : "dark");
}

function wireControls() {
  const header = document.getElementById("site-header");
  window.addEventListener(
    "scroll",
    () => {
      header?.classList.toggle("scrolled", window.scrollY > 12);
    },
    { passive: true }
  );

  document.getElementById("theme-toggle")?.addEventListener("click", toggleTheme);
  document.getElementById("wb-theme-btn")?.addEventListener("click", toggleTheme);

  const wireSeg = (id, attr, onSelect) => {
    const root = document.getElementById(id);
    if (!root) return;
    root.addEventListener("click", (e) => {
      const btn = e.target.closest(`button[${attr}]`);
      if (!btn) return;
      root.querySelectorAll("button").forEach((b) => {
        const active = b === btn;
        b.classList.toggle("active", active);
        b.setAttribute("aria-selected", String(active));
      });
      onSelect(btn.getAttribute(attr));
    });
  };

  wireSeg("wb-period", "data-period", (val) => {
    state.period = val;
    renderWorkbench();
  });

  wireSeg("wb-density", "data-density", (val) => {
    state.density = val;
    state.tab = "overview";
    document.querySelectorAll("#wb-tabs button").forEach((b) => {
      const ok = b.getAttribute("data-tab") === "overview";
      b.classList.toggle("active", ok);
      b.setAttribute("aria-selected", String(ok));
    });
    renderWorkbench();
  });

  wireSeg("wb-tabs", "data-tab", (val) => {
    state.tab = val;
    renderWorkbench();
  });

  wireSeg("dl-tabs", "data-pkg", (pkgKey) => {
    const p = PACKAGES[pkgKey];
    if (!p) return;
    document.getElementById("dl-name").textContent = p.name;
    document.getElementById("dl-desc").textContent = p.desc;
    document.getElementById("dl-primary").setAttribute("href", p.ghUrl);
    document.getElementById("dl-sha-link").setAttribute("href", p.shaUrl);
    document.getElementById("dl-cmd").textContent = p.cmd;
  });

  const copyBtn = document.getElementById("copy-cmd-btn");
  copyBtn?.addEventListener("click", async () => {
    const cmd = document.getElementById("dl-cmd")?.textContent || "";
    try {
      await navigator.clipboard.writeText(cmd);
      copyBtn.textContent = "已复制";
      setTimeout(() => (copyBtn.textContent = "复制校验命令"), 1600);
    } catch {
      copyBtn.textContent = "请手动复制";
    }
  });
}

wireControls();
renderWorkbench();
