/* KOKATai v2.2 Promo Website: Interactive Kinetic Engine
 * All software names and root domains are sanitized (zero webpage contents, URLs, or personal paths).
 */

(() => {
  const prefersReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  // =========================================================================
  // 1. Theme (Light default, optional Dark toggle persisted locally)
  // =========================================================================
  const rootEl = document.documentElement;
  const savedTheme = localStorage.getItem("kokatai-site-theme");
  if (savedTheme === "dark") rootEl.classList.add("dark");

  const themeBtn = document.getElementById("theme-toggle");
  themeBtn?.addEventListener("click", () => {
    const isDark = rootEl.classList.toggle("dark");
    localStorage.setItem("kokatai-site-theme", isDark ? "dark" : "light");
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute("content", isDark ? "#0b0b0e" : "#f6f6f8");
  });

  // =========================================================================
  // 2. Top-center rounded pill toast (mirrors KOKATai v2.2 Overlay.vue)
  // =========================================================================
  const toastStack = document.getElementById("toast-stack");
  function showToast(message, actionText, onAction) {
    if (!toastStack) return;
    const el = document.createElement("div");
    el.className = "pill-toast";
    const span = document.createElement("span");
    span.textContent = message;
    el.appendChild(span);
    if (actionText && typeof onAction === "function") {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "pill-toast-btn";
      btn.textContent = actionText;
      btn.addEventListener("click", () => {
        onAction();
        dismiss();
      });
      el.appendChild(btn);
    }
    toastStack.appendChild(el);
    while (toastStack.children.length > 2) {
      toastStack.firstElementChild?.remove();
    }
    let gone = false;
    function dismiss() {
      if (gone) return;
      gone = true;
      el.classList.add("is-out");
      setTimeout(() => el.remove(), 200);
    }
    setTimeout(dismiss, 3400);
  }

  // =========================================================================
  // 3. Sliding Segmented Pill Geometry
  // =========================================================================
  function syncSegmented(group) {
    const thumb = group.querySelector(".seg-thumb");
    const active = group.querySelector(".seg-opt.is-active");
    if (!thumb || !active) return;
    const gr = group.getBoundingClientRect();
    const ar = active.getBoundingClientRect();
    if (ar.width <= 0) return;
    thumb.style.width = `${ar.width}px`;
    thumb.style.transform = `translateX(${ar.left - gr.left - 3}px)`;
  }

  function syncAllSegmented() {
    document.querySelectorAll("[data-segmented]").forEach(syncSegmented);
  }

  window.addEventListener("resize", syncAllSegmented, { passive: true });
  document.fonts?.ready.then(syncAllSegmented);
  requestAnimationFrame(syncAllSegmented);

  // =========================================================================
  // 4. Scroll Choreography (Header glass, Reading hairline, 3D Hero Stage settle,
  //    Pointer light wash, Magnetic CTA, Reveal + Telemetry count-up)
  // =========================================================================
  const header = document.getElementById("site-header");
  const scrollBar = document.getElementById("scroll-bar");
  const workbench = document.getElementById("workbench");
  const hero = document.getElementById("hero");
  const navLinks = [...document.querySelectorAll(".nav-links a")];
  const sections = navLinks
    .map((a) => ({ a, sec: document.querySelector(a.getAttribute("href")) }))
    .filter((x) => x.sec);

  function onScroll() {
    const y = window.scrollY;
    header?.classList.toggle("is-scrolled", y > 18);

    const maxScroll = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    if (scrollBar) {
      scrollBar.style.transform = `scaleX(${Math.min(1, Math.max(0, y / maxScroll))})`;
    }

    if (workbench && !prefersReduced) {
      const p = Math.min(1, Math.max(0, y / 420));
      const rx = (1 - p) * 5.2;
      const sc = 0.976 + p * 0.024;
      workbench.style.transform = `rotateX(${rx.toFixed(2)}deg) scale(${sc.toFixed(4)})`;
    }

    const probe = y + 180;
    let current = null;
    for (const s of sections) {
      if (s.sec.offsetTop <= probe) current = s.a;
    }
    navLinks.forEach((a) => a.classList.toggle("is-current", a === current));
  }

  window.addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  if (hero && !prefersReduced) {
    let tx = 50;
    let ty = 22;
    let cx = 50;
    let cy = 22;
    let rafId = 0;
    function stepLight() {
      cx += (tx - cx) * 0.1;
      cy += (ty - cy) * 0.1;
      hero.style.setProperty("--mx", `${cx.toFixed(2)}%`);
      hero.style.setProperty("--my", `${cy.toFixed(2)}%`);
      if (Math.abs(tx - cx) > 0.08 || Math.abs(ty - cy) > 0.08) {
        rafId = requestAnimationFrame(stepLight);
      } else {
        rafId = 0;
      }
    }
    hero.addEventListener("pointermove", (e) => {
      const r = hero.getBoundingClientRect();
      tx = ((e.clientX - r.left) / Math.max(1, r.width)) * 100;
      ty = ((e.clientY - r.top) / Math.max(1, r.height)) * 100;
      if (!rafId) rafId = requestAnimationFrame(stepLight);
    });
  }

  if (!prefersReduced) {
    document.querySelectorAll("[data-magnetic]").forEach((btn) => {
      btn.addEventListener("pointermove", (e) => {
        const r = btn.getBoundingClientRect();
        const dx = (e.clientX - (r.left + r.width / 2)) * 0.14;
        const dy = (e.clientY - (r.top + r.height / 2)) * 0.18;
        btn.style.transform = `translate(${dx.toFixed(1)}px, ${dy.toFixed(1)}px)`;
      });
      btn.addEventListener("pointerleave", () => {
        btn.style.transform = "";
      });
    });
  }

  const revealObs = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (!entry.isIntersecting) return;
        entry.target.classList.add("is-visible");
        if (entry.target.id === "performance") animatePerformance();
        revealObs.unobserve(entry.target);
      });
    },
    { threshold: 0.12 },
  );
  document.querySelectorAll("[data-reveal]").forEach((el) => revealObs.observe(el));

  let perfRan = false;
  function animatePerformance() {
    if (perfRan) return;
    perfRan = true;
    document.querySelectorAll(".pc-bar i[data-w]").forEach((bar) => {
      bar.style.width = bar.dataset.w;
    });
    if (prefersReduced) return;
    document.querySelectorAll("[data-count]").forEach((el) => {
      const target = Number(el.dataset.count);
      const dec = Number(el.dataset.decimals || 0);
      const start = performance.now();
      const dur = 760;
      function tick(now) {
        const t = Math.min(1, (now - start) / dur);
        const eased = 1 - Math.pow(1 - t, 3);
        el.textContent = (target * eased).toFixed(dec);
        if (t < 1) requestAnimationFrame(tick);
      }
      requestAnimationFrame(tick);
    });
  }

  // =========================================================================
  // 5. Hero Interactive Workbench Data & Controller (Real clean software & root domains)
  // =========================================================================
  const WB_DATA = {
    today: {
      label: "今天",
      total: "6h 42m",
      delta: "+14%",
      foot: "比昨日同时多 48 分钟 · 含网页用时 1h 54m",
      appCount: "共 14 个应用",
      axis: ["0 点", "6 点", "12 点", "18 点", "24 点"],
      series: [0, 0, 0, 0, 0, 0, 4, 18, 42, 56, 52, 34, 18, 46, 58, 54, 44, 38, 48, 52, 40, 28, 14, 0],
      prev: [0, 0, 0, 0, 0, 0, 2, 12, 36, 48, 44, 28, 12, 38, 46, 48, 40, 30, 42, 46, 36, 22, 10, 0],
      modal: {
        total: "6h 42m",
        active: "6h 10m",
        still: "32m",
        apct: 92,
        spct: 8,
        offTotal: "10h 18m",
        locked: "42m",
        sleep: "1h 36m",
        off: "8h 00m",
        segs: [370, 32, 42, 96, 480],
      },
      cats: [
        { name: "开发与 AI", dur: "2h 56m", pct: 44, color: "var(--c-dev)" },
        { name: "浏览与沟通", dur: "1h 32m", pct: 23, color: "var(--c-comm)" },
        { name: "影音娱乐", dur: "1h 04m", pct: 16, color: "var(--c-media)" },
        { name: "办公与创作", dur: "44m", pct: 11, color: "var(--c-work)" },
        { name: "系统与工具", dur: "26m", pct: 6, color: "var(--c-sys)" },
      ],
      apps: [
        { name: "Antigravity", dur: "1h 24m", pct: 100, color: "var(--c-dev)" },
        { name: "Microsoft Edge", dur: "1h 08m", pct: 81, color: "var(--c-comm)" },
        { name: "TRAE", dur: "52m", pct: 62, color: "var(--c-dev)" },
        { name: "DeepSeek", dur: "40m", pct: 48, color: "var(--c-dev)" },
        { name: "WPS Office", dur: "34m", pct: 40, color: "var(--c-work)" },
        { name: "Weixin", dur: "24m", pct: 29, color: "var(--c-comm)" },
      ],
      sites: [
        { domain: "github.com", dur: "36m", color: "var(--c-dev)" },
        { domain: "deepseek.com", dur: "28m", color: "var(--c-dev)" },
        { domain: "douyin.com", dur: "22m", color: "var(--c-media)" },
        { domain: "feishu.cn", dur: "18m", color: "var(--c-work)" },
      ],
      insights: [
        "开发与 AI 占今日 <strong>44%</strong>，较平时高出 9 个百分点",
        "<strong>Antigravity</strong> 与 <strong>TRAE</strong> 连续高效协作 2 小时",
        "<strong>Microsoft Edge</strong> 与 <strong>ego (lite)</strong> 双扩展均在线",
      ],
    },
    yesterday: {
      label: "昨天",
      total: "7h 18m",
      delta: "+6%",
      foot: "比前日多 24 分钟 · 含网页用时 2h 12m",
      appCount: "共 16 个应用",
      axis: ["0 点", "6 点", "12 点", "18 点", "24 点"],
      series: [0, 0, 0, 0, 0, 0, 6, 22, 48, 54, 58, 30, 14, 42, 50, 56, 52, 40, 44, 54, 50, 36, 18, 4],
      prev: [0, 0, 0, 0, 0, 0, 4, 18, 40, 46, 48, 28, 16, 36, 44, 48, 44, 34, 38, 46, 44, 32, 16, 2],
      modal: {
        total: "7h 18m",
        active: "6h 36m",
        still: "42m",
        apct: 90,
        spct: 10,
        offTotal: "11h 12m",
        locked: "1h 02m",
        sleep: "2h 10m",
        off: "8h 00m",
        segs: [396, 42, 62, 130, 480],
      },
      cats: [
        { name: "开发与 AI", dur: "2h 44m", pct: 37, color: "var(--c-dev)" },
        { name: "影音娱乐", dur: "1h 52m", pct: 26, color: "var(--c-media)" },
        { name: "浏览与沟通", dur: "1h 22m", pct: 19, color: "var(--c-comm)" },
        { name: "办公与创作", dur: "52m", pct: 12, color: "var(--c-work)" },
        { name: "系统与工具", dur: "28m", pct: 6, color: "var(--c-sys)" },
      ],
      apps: [
        { name: "Microsoft Edge", dur: "1h 18m", pct: 100, color: "var(--c-comm)" },
        { name: "Antigravity", dur: "1h 12m", pct: 92, color: "var(--c-dev)" },
        { name: "绝区零", dur: "1h 04m", pct: 82, color: "var(--c-media)" },
        { name: "剪映专业版", dur: "46m", pct: 59, color: "var(--c-work)" },
        { name: "ego (lite)", dur: "34m", pct: 44, color: "var(--c-comm)" },
        { name: "Doubao", dur: "28m", pct: 36, color: "var(--c-dev)" },
      ],
      sites: [
        { domain: "doubao.com", dur: "42m", color: "var(--c-dev)" },
        { domain: "bilibili.com", dur: "34m", color: "var(--c-media)" },
        { domain: "cloudflare.com", dur: "26m", color: "var(--c-dev)" },
        { domain: "lovart.ai", dur: "20m", color: "var(--c-work)" },
      ],
      insights: [
        "晚间 20 至 22 点影音与创作并行，<strong>绝区零</strong> 保持全屏活跃",
        "<strong>剪映专业版</strong> 与 <strong>lovart.ai</strong> 完成素材整理",
        "昨日全天锁屏 1 小时 2 分，合盖休眠 2 小时 10 分",
      ],
    },
    week: {
      label: "近 7 天",
      total: "46h 15m",
      delta: "+11%",
      foot: "日均 6h 36m · 已自动归类 96% 使用时长",
      appCount: "共 28 个应用",
      axis: ["周一", "周二", "周三", "周四", "周五", "周六", "周日"],
      series: [5.4, 6.8, 6.2, 7.6, 7.1, 6.5, 6.6],
      prev: [5.0, 5.8, 5.9, 6.4, 6.5, 5.9, 6.1],
      modal: {
        total: "46h 15m",
        active: "42h 08m",
        still: "4h 07m",
        apct: 91,
        spct: 9,
        offTotal: "72h 40m",
        locked: "5h 18m",
        sleep: "11h 22m",
        off: "56h 00m",
        segs: [2528, 247, 318, 682, 3360],
      },
      cats: [
        { name: "开发与 AI", dur: "19h 26m", pct: 42, color: "var(--c-dev)" },
        { name: "浏览与沟通", dur: "10h 10m", pct: 22, color: "var(--c-comm)" },
        { name: "影音娱乐", dur: "8h 18m", pct: 18, color: "var(--c-media)" },
        { name: "办公与创作", dur: "5h 32m", pct: 12, color: "var(--c-work)" },
        { name: "系统与工具", dur: "2h 49m", pct: 6, color: "var(--c-sys)" },
      ],
      apps: [
        { name: "Microsoft Edge", dur: "9h 12m", pct: 100, color: "var(--c-comm)" },
        { name: "Antigravity", dur: "8h 46m", pct: 95, color: "var(--c-dev)" },
        { name: "TRAE", dur: "6h 18m", pct: 68, color: "var(--c-dev)" },
        { name: "洛克王国：世界", dur: "5h 02m", pct: 55, color: "var(--c-media)" },
        { name: "DeepSeek", dur: "4h 24m", pct: 48, color: "var(--c-dev)" },
        { name: "WPS Office", dur: "3h 36m", pct: 39, color: "var(--c-work)" },
      ],
      sites: [
        { domain: "douyin.com", dur: "3h 14m", color: "var(--c-media)" },
        { domain: "github.com", dur: "2h 48m", color: "var(--c-dev)" },
        { domain: "doubao.com", dur: "2h 26m", color: "var(--c-dev)" },
        { domain: "feishu.cn", dur: "1h 58m", color: "var(--c-work)" },
      ],
      insights: [
        "连续 <strong>7 天</strong> 稳定记录，周四为本周屏幕时长峰值",
        "<strong>开发与 AI</strong> 稳居第一分类，占比由上周 36% 升至 42%",
        "全部 5 大分类规则覆盖 96% 时长，零手动整理负担",
      ],
    },
  };

  let curPeriod = "today";

  function buildSmoothPath(vals, w, h, padTop, padBottom) {
    const maxV = Math.max(...vals, 1);
    const n = vals.length;
    const pts = vals.map((v, i) => ({
      x: n === 1 ? w / 2 : (i / (n - 1)) * w,
      y: padTop + (1 - v / maxV) * (h - padTop - padBottom),
    }));
    let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[i];
      const p1 = pts[i + 1];
      const mx = ((p0.x + p1.x) / 2).toFixed(1);
      d += ` Q ${p0.x.toFixed(1)} ${p0.y.toFixed(1)}, ${mx} ${((p0.y + p1.y) / 2).toFixed(1)}`;
    }
    const last = pts[pts.length - 1];
    d += ` T ${last.x.toFixed(1)} ${last.y.toFixed(1)}`;
    const area = `${d} L ${w} ${(h - padBottom).toFixed(1)} L 0 ${(h - padBottom).toFixed(1)} Z`;
    return { line: d, area };
  }

  function renderWorkbench(periodKey) {
    curPeriod = periodKey;
    const d = WB_DATA[periodKey];
    document.getElementById("wb-total-val").textContent = d.total;
    document.getElementById("wb-delta").textContent = d.delta;
    document.getElementById("wb-screen-foot").textContent = d.foot;
    document.getElementById("wb-app-count").textContent = d.appCount;

    const pCur = buildSmoothPath(d.series, 540, 140, 18, 16);
    const pPrev = buildSmoothPath(d.prev, 540, 140, 18, 16);
    document.getElementById("wb-line-path").setAttribute("d", pCur.line);
    document.getElementById("wb-area-path").setAttribute("d", pCur.area);
    document.getElementById("wb-prev-path").setAttribute("d", pPrev.line);

    const axisG = document.getElementById("wb-axis-labels");
    axisG.innerHTML = d.axis
      .map((lbl, idx) => {
        const x = (idx / (d.axis.length - 1)) * 516 + 12;
        return `<text x="${x.toFixed(1)}" y="152" text-anchor="${idx === 0 ? "start" : idx === d.axis.length - 1 ? "end" : "middle"}">${lbl}</text>`;
      })
      .join("");

    document.getElementById("wb-cat-strip").innerHTML = d.cats
      .map((c) => `<span class="cat-seg" style="width:${c.pct}%;background:${c.color}" title="${c.name} ${c.pct}%"></span>`)
      .join("");

    document.getElementById("wb-cat-list").innerHTML = d.cats
      .map((c) => `<li class="cat-row"><i style="background:${c.color}"></i><b>${c.name}</b><span class="tnum">${c.dur}</span><em class="tnum">${c.pct}%</em></li>`)
      .join("");

    document.getElementById("wb-app-list").innerHTML = d.apps
      .map(
        (a) =>
          `<li class="rank-row"><span class="rank-name">${a.name}</span><span class="rank-track"><i style="width:${a.pct}%;background:${a.color}"></i></span><span class="rank-val tnum">${a.dur}</span></li>`,
      )
      .join("");

    document.getElementById("wb-ins-list").innerHTML = d.insights.map((s) => `<li class="ins-item">${s}</li>`).join("");

    document.getElementById("wb-site-grid").innerHTML = d.sites
      .map((s) => `<div class="site-tile" style="border-left-color:${s.color}"><strong>${s.domain}</strong><span class="tnum">${s.dur}</span></div>`)
      .join("");

    // Populate modal fields
    const m = d.modal;
    document.getElementById("wb-modal-sub").textContent = d.label;
    document.getElementById("wb-m-total").textContent = m.total;
    document.getElementById("wb-m-active").textContent = m.active;
    document.getElementById("wb-m-still").textContent = m.still;
    document.getElementById("wb-m-apct").textContent = `${m.apct}%`;
    document.getElementById("wb-m-spct").textContent = `${m.spct}%`;
    document.getElementById("wb-m-offtotal").textContent = m.offTotal;
    document.getElementById("wb-m-locked").textContent = m.locked;
    document.getElementById("wb-m-sleep").textContent = m.sleep;
    document.getElementById("wb-m-off").textContent = m.off;
    const sum = m.segs.reduce((a, b) => a + b, 0);
    const cols = ["var(--c-active)", "var(--c-still)", "var(--c-locked)", "var(--c-sleep)", "var(--c-off)"];
    document.getElementById("wb-modal-bar").innerHTML = m.segs
      .map((v, idx) => `<i style="width:${((v / sum) * 100).toFixed(2)}%;background:${cols[idx]}"></i>`)
      .join("");
  }

  // Render subtle 24x3 heatmap cells
  const heatEl = document.getElementById("wb-heat-matrix");
  if (heatEl) {
    const pattern = [
      0, 0, 0, 0, 0, 0, 0, 1, 2, 4, 4, 3, 1, 3, 4, 4, 3, 2, 3, 4, 4, 3, 1, 0,
      0, 0, 0, 0, 0, 0, 0, 0, 3, 4, 3, 2, 2, 3, 4, 3, 3, 2, 2, 4, 3, 2, 1, 0,
      0, 0, 0, 0, 0, 0, 1, 2, 3, 3, 4, 3, 1, 2, 4, 4, 4, 3, 3, 3, 4, 2, 1, 0,
    ];
    const opacities = [0, 0.16, 0.34, 0.6, 0.9];
    heatEl.innerHTML = pattern
      .map((lv) => {
        const bg = lv === 0 ? "var(--surface-soft)" : `rgba(234, 88, 12, ${opacities[lv]})`;
        return `<span class="hm-cell" style="background:${bg}"></span>`;
      })
      .join("");
  }

  renderWorkbench("today");

  // Workbench mode switcher (Full / Compact / Real Screenshot)
  document.querySelectorAll("[data-wb-mode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const mode = btn.dataset.wbMode;
      const group = btn.closest("[data-segmented]");
      group.querySelectorAll(".seg-opt").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      syncSegmented(group);

      const inter = document.getElementById("wb-interactive");
      const real = document.getElementById("wb-real");
      const grid = document.getElementById("wb-grid");
      if (mode === "real") {
        inter.hidden = true;
        real.hidden = false;
      } else {
        real.hidden = true;
        inter.hidden = false;
        grid.classList.toggle("is-compact", mode === "compact");
      }
    });
  });

  // Workbench period switcher
  document.querySelectorAll("[data-wb-period]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const group = btn.closest("[data-segmented]");
      group.querySelectorAll(".seg-opt").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      syncSegmented(group);
      renderWorkbench(btn.dataset.wbPeriod);
    });
  });

  // Workbench Modal Open / Close
  const wbModal = document.getElementById("wb-modal");
  document.getElementById("wb-open-modal")?.addEventListener("click", () => {
    wbModal.hidden = false;
  });
  document.getElementById("wb-close-modal")?.addEventListener("click", () => {
    wbModal.hidden = true;
  });
  wbModal?.addEventListener("click", (e) => {
    if (e.target === wbModal) wbModal.hidden = true;
  });

  // =========================================================================
  // 6. Section 2: Three-Time Engine Simulator (Presets 5/15/30/60 + Media Switch)
  // =========================================================================
  let awayMin = 30;
  let mediaKeeps = true;

  // Base day total = 9h 12m (552 min); off-screen = 10h 48m (locked 52m + sleep 116m + off 480m)
  const STILL_TABLE = {
    5: { on: 112, off: 168 },
    15: { on: 74, off: 126 },
    30: { on: 46, off: 94 },
    60: { on: 18, off: 54 },
  };

  function fmtMin(m) {
    const h = Math.floor(m / 60);
    const r = m % 60;
    return h > 0 ? `${h}h ${String(r).padStart(2, "0")}m` : `${r}m`;
  }

  function renderEngine() {
    const screenTotal = 552;
    const still = STILL_TABLE[awayMin][mediaKeeps ? "on" : "off"];
    const active = screenTotal - still;
    const locked = 52;
    const sleep = 116;
    const off = 480;
    const all = screenTotal + locked + sleep + off;
    const pct = Math.round((active / screenTotal) * 100);

    document.getElementById("eng-total").textContent = fmtMin(screenTotal);
    document.getElementById("eng-active").textContent = fmtMin(active);
    document.getElementById("eng-still").textContent = fmtMin(still);
    document.getElementById("eng-ratio-label").textContent = `活跃占比 ${pct}%`;

    const barSegs = [
      { v: active, c: "var(--c-active)" },
      { v: still, c: "var(--c-still)" },
      { v: locked, c: "var(--c-locked)" },
      { v: sleep, c: "var(--c-sleep)" },
      { v: off, c: "var(--c-off)" },
    ];
    document.getElementById("eng-bar").innerHTML = barSegs
      .map((s) => `<i style="width:${((s.v / all) * 100).toFixed(2)}%;background:${s.c}"></i>`)
      .join("");

    // 24h realistic day blocks: overnight off -> morning active -> brief still/locked -> afternoon active -> media block -> evening active
    const mediaColor = mediaKeeps ? "var(--c-active)" : "var(--c-still)";
    const stillShare = Math.max(2.5, (still / all) * 100);
    const tl = [
      { w: 33, c: "var(--c-off)", tip: "00:00 至 08:00 关机 / 离线" },
      { w: 14, c: "var(--c-active)", tip: "上午深度编码（活跃）" },
      { w: 4, c: "var(--c-locked)", tip: "午休锁屏" },
      { w: 8, c: "var(--c-sleep)", tip: "午后合盖休眠" },
      { w: Math.max(8, 20 - stillShare * 0.55), c: "var(--c-active)", tip: "下午工作流（活跃）" },
      { w: stillShare * 0.65, c: "var(--c-still)", tip: `无操作超过 ${awayMin} 分钟（静止）` },
      { w: 9, c: mediaColor, tip: mediaKeeps ? "影音 / 独占全屏（保活算作活跃）" : "影音 / 全屏（关闭保活归入静止）" },
      { w: Math.max(4, 12 - stillShare * 0.35), c: "var(--c-active)", tip: "晚间整理与浏览（活跃）" },
    ];
    document.getElementById("eng-timeline").innerHTML = tl
      .map((s) => `<span class="tl-seg" style="width:${s.w.toFixed(2)}%;background:${s.c}" title="${s.tip}"></span>`)
      .join("");
  }

  document.querySelectorAll("[data-away]").forEach((btn) => {
    btn.addEventListener("click", () => {
      awayMin = Number(btn.dataset.away);
      const group = btn.closest("[data-segmented]");
      group.querySelectorAll(".seg-opt").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-checked", String(on));
      });
      syncSegmented(group);
      renderEngine();
    });
  });

  const mediaSw = document.getElementById("eng-media-switch");
  mediaSw?.addEventListener("click", () => {
    mediaKeeps = !mediaKeeps;
    mediaSw.classList.toggle("is-on", mediaKeeps);
    mediaSw.setAttribute("aria-checked", String(mediaKeeps));
    renderEngine();
  });

  renderEngine();

  // =========================================================================
  // 7. Section 3: Complete Feature Explorer Tabs + Interactive Mini-Demos
  // =========================================================================
  document.querySelectorAll("[data-feat]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const key = btn.dataset.feat;
      const group = btn.closest("[data-segmented]");
      group.querySelectorAll(".seg-opt").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      syncSegmented(group);
      document.querySelectorAll("[data-pane]").forEach((p) => {
        const show = p.dataset.pane === key;
        p.hidden = !show;
        p.classList.toggle("is-active", show);
      });
    });
  });

  // Mini Settings sub-page interactive preview
  const SM_COPY = {
    general: ["常规设置", "支持中英文切换、默认启动页选择、记住窗口大小与更改自动保存。"],
    appearance: ["外观 · 默认浅色", "v2.2 默认采用清爽浅色画布，一键切换深色或跟随系统，支持界面缩放与自定义字体。"],
    behavior: ["行为 · 30 分钟静止档", "四档快捷静止阈值、媒体与全屏保活、忽略名单与覆盖层穿透规则集中管理。"],
    unc: ["专属未分类页", "从分类页移出不再占位，支持按应用或网站筛选、批量归类、一键智能补全与重排 5 类。"],
    live: ["实时显示", "可独立开启任务栏迷你计时条或桌面悬浮面板，不打开主窗也掌握今日节奏。"],
    remind: ["每日用量提醒", "给任意应用、网站或分类设定每日上限，触发时通过系统通知温和提醒。"],
  };

  document.querySelectorAll("#sm-nav .sm-item").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("#sm-nav .sm-item").forEach((b) => b.classList.toggle("is-on", b === btn));
      const [title, desc] = SM_COPY[btn.dataset.sm] || SM_COPY.general;
      document.getElementById("sm-title").textContent = title;
      document.getElementById("sm-desc").textContent = desc;
    });
  });

  document.getElementById("trigger-demo-toast")?.addEventListener("click", () => {
    showToast("已将 WPS Office 移到 办公与创作", "撤销", () => {
      showToast("已撤销刚才的分类调整");
    });
  });

  // Vault health-check / VACUUM interactive demo
  let compacted = false;
  document.getElementById("vm-run-check")?.addEventListener("click", (e) => {
    const btn = e.currentTarget;
    btn.textContent = "正在校验与压缩...";
    btn.disabled = true;
    setTimeout(() => {
      compacted = !compacted;
      document.getElementById("vm-health").textContent = "quick_check 正常 · 耗时 4ms";
      document.getElementById("vm-size").textContent = compacted ? "4.1 MB（已释放 0.8 MB）" : "4.9 MB";
      btn.textContent = "再次运行体检与压缩";
      btn.disabled = false;
      showToast("SQLite 数据体检通过，空间已整理完成");
    }, 520);
  });

  // =========================================================================
  // 8. Section 4: Interactive 5-Category Smart Classifier Playground
  // =========================================================================
  const CLF_CATS = {
    app: [
      { id: "dev", name: "开发与 AI", desc: "IDE、AI 助手、终端、API 与版本控制", color: "var(--c-dev)", rule: "antigravity* · trae* · deepseek*" },
      { id: "work", name: "办公与创作", desc: "文档表格、笔记、设计、3D 与剪辑软件", color: "var(--c-work)", rule: "wps* · jianying* · obsidian" },
      { id: "comm", name: "浏览与沟通", desc: "各类浏览器、即时通讯、会议与邮件", color: "var(--c-comm)", rule: "msedge · ego* · weixin" },
      { id: "media", name: "影音娱乐", desc: "游戏、启动器、模拟器、音乐与播放器", color: "var(--c-media)", rule: "*-win64-shipping · zenless*" },
      { id: "sys", name: "系统与工具", desc: "文件管理、远程桌面、安全、输入法与效率工具", color: "var(--c-sys)", rule: "explorer · gameviewer* · hrupdate*" },
    ],
    site: [
      { id: "dev", name: "开发与 AI", desc: "代码托管、云服务、AI 对话与本地开发端口", color: "var(--c-dev)", rule: "*.github.com · *.deepseek.com" },
      { id: "work", name: "学习与办公", desc: "在线文档、协作空间、高校平台与学术检索", color: "var(--c-work)", rule: "*.feishu.cn · *.edu.cn" },
      { id: "info", name: "检索与资讯", desc: "搜索引擎、百科问答与科技资讯", color: "#0097d2", rule: "*.bing.com · *.zhihu.com" },
      { id: "media", name: "影音与社交", desc: "短视频、长视频、音乐流媒体与社区", color: "var(--c-media)", rule: "*.douyin.com · *.bilibili.com" },
      { id: "design", name: "设计与工具", desc: "创意生成、视觉设计、在线转换与效率工具", color: "#be62c4", rule: "*.lovart.ai · *.muse.ai" },
    ],
  };

  const CLF_SAMPLES = {
    app: [
      { label: "Antigravity", cat: "dev", rule: "进程规则 antigravity*" },
      { label: "TRAE", cat: "dev", rule: "进程规则 trae*" },
      { label: "DeepSeek", cat: "dev", rule: "进程与描述规则 *deepseek*" },
      { label: "Doubao", cat: "dev", rule: "进程规则 doubao*" },
      { label: "WPS Office", cat: "work", rule: "进程规则 wps*" },
      { label: "剪映专业版", cat: "work", rule: "描述规则 *剪映* / jianying*" },
      { label: "Microsoft Edge", cat: "comm", rule: "进程规则 msedge" },
      { label: "ego (lite)", cat: "comm", rule: "进程规则 ego*" },
      { label: "Weixin", cat: "comm", rule: "进程规则 weixin" },
      { label: "绝区零", cat: "media", rule: "进程规则 zenless*" },
      { label: "洛克王国：世界", cat: "media", rule: "描述与通配 *-win64-shipping" },
      { label: "网易UU远程", cat: "sys", rule: "进程规则 gameviewer* / *uu远程*" },
      { label: "资源管理器", cat: "sys", rule: "进程规则 explorer" },
    ],
    site: [
      { label: "github.com", cat: "dev", rule: "子域通配 *.github.com" },
      { label: "deepseek.com", cat: "dev", rule: "子域通配 *.deepseek.com" },
      { label: "doubao.com", cat: "dev", rule: "子域通配 *.doubao.com" },
      { label: "chatgpt.com", cat: "dev", rule: "子域通配 *.chatgpt.com" },
      { label: "cloudflare.com", cat: "dev", rule: "子域通配 *.cloudflare.com" },
      { label: "feishu.cn", cat: "work", rule: "子域通配 *.feishu.cn" },
      { label: "bing.com", cat: "info", rule: "子域通配 *.bing.com" },
      { label: "douyin.com", cat: "media", rule: "子域通配 *.douyin.com" },
      { label: "bilibili.com", cat: "media", rule: "子域通配 *.bilibili.com" },
      { label: "lovart.ai", cat: "design", rule: "子域通配 *.lovart.ai" },
      { label: "muse.ai", cat: "design", rule: "子域通配 *.muse.ai" },
    ],
  };

  let clfKind = "app";

  function renderClassifier(kind) {
    clfKind = kind;
    const cats = CLF_CATS[kind];
    const samples = CLF_SAMPLES[kind];
    const samplesEl = document.getElementById("clf-samples");
    const colsEl = document.getElementById("clf-cols");
    const readout = document.getElementById("clf-readout");

    colsEl.innerHTML = cats
      .map(
        (c) => `
        <div class="clf-col" data-cat-id="${c.id}" style="--col-c:${c.color}">
          <h3>${c.name}</h3>
          <p>${c.desc}</p>
          <div class="clf-rule-line">${c.rule}</div>
        </div>`,
      )
      .join("");

    samplesEl.innerHTML = samples
      .map((s, idx) => `<button type="button" class="sample-btn${idx === 0 ? " is-picked" : ""}" data-sidx="${idx}">${s.label}</button>`)
      .join("");

    function selectSample(idx, announce) {
      const s = samples[idx];
      const cat = cats.find((c) => c.id === s.cat);
      samplesEl.querySelectorAll(".sample-btn").forEach((b, i) => b.classList.toggle("is-picked", i === idx));
      colsEl.querySelectorAll(".clf-col").forEach((col) => {
        const hit = col.dataset.catId === s.cat;
        col.classList.toggle("is-hit", hit);
        if (hit) {
          col.querySelector(".clf-rule-line").textContent = `命中：${s.rule}`;
        } else {
          const base = cats.find((c) => c.id === col.dataset.catId);
          if (base) col.querySelector(".clf-rule-line").textContent = base.rule;
        }
      });
      readout.innerHTML = `<strong>${s.label}</strong> 匹配 <strong>${s.rule}</strong>，自动归入 <strong>${cat.name}</strong>`;
      if (announce) {
        showToast(`已自动将 ${s.label} 归入 ${cat.name}`);
      }
    }

    samplesEl.querySelectorAll(".sample-btn").forEach((btn) => {
      btn.addEventListener("click", () => selectSample(Number(btn.dataset.sidx), true));
    });

    selectSample(0, false);
  }

  document.querySelectorAll("[data-clf]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const group = btn.closest("[data-segmented]");
      group.querySelectorAll(".seg-opt").forEach((b) => {
        const on = b === btn;
        b.classList.toggle("is-active", on);
        b.setAttribute("aria-selected", String(on));
      });
      syncSegmented(group);
      renderClassifier(btn.dataset.clf);
    });
  });

  renderClassifier("app");

  // =========================================================================
  // 9. Copy SHA-256 checksum buttons -> Top-center pill toast
  // =========================================================================
  document.querySelectorAll(".copy-sha").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const sha = btn.dataset.sha || "";
      try {
        await navigator.clipboard.writeText(sha);
        showToast(`已复制 SHA-256：${sha.slice(0, 12)}...`);
      } catch {
        showToast(`SHA-256：${sha.slice(0, 20)}...`);
      }
    });
  });
})();
