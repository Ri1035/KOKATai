// Measure the first-screen cost of a built KOKATai exe through WebView2 CDP.
// Usage: node scripts/perf-cdp.mjs [--exe PATH] [--runs 3] [--port 9223] [--json OUT]
// The exe is launched with a temporary remote-debugging port, measured after it settles,
// then asked to exit with `--quit`. Do not run it while another KOKATai instance is open.
import fs from "node:fs";
import path from "node:path";
import { spawn, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");
const args = process.argv.slice(2);
const opt = (name, fallback) => {
  const i = args.indexOf(name);
  return i >= 0 && i + 1 < args.length ? args[i + 1] : fallback;
};
const exe = path.resolve(opt("--exe", path.join(root, "target", "release", "kokatai.exe")));
const runs = Number(opt("--runs", "1"));
if (!Number.isInteger(runs) || runs < 1) throw new Error("--runs must be a positive integer");
const port = Number(opt("--port", "9223"));
if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error("--port must be an integer between 1 and 65535");
const outFile = opt("--json", "");
const distDir = path.resolve(opt("--dist", path.join(root, "app", "dist", "assets")));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function alive(pid) {
  try {
    const out = spawnSync("tasklist", ["/FI", `PID eq ${pid}`, "/FO", "CSV", "/NH"], { encoding: "utf8", windowsHide: true });
    return out.stdout.includes(`"${pid}"`);
  } catch {
    return false;
  }
}

async function target() {
  try {
    const list = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
    return list.find((t) => t.type === "page" && (t.url.includes("tauri.localhost") || t.title.includes("KOKATai"))) || null;
  } catch {
    return null;
  }
}

function assetSize(name, fallback) {
  try {
    return fs.statSync(path.join(distDir, name)).size;
  } catch {
    return fallback;
  }
}

function connect(page) {
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(page.webSocketDebuggerUrl);
    let seq = 0;
    const pending = new Map();
    const errors = [];
    ws.onerror = () => reject(new Error("WebSocket error"));
    ws.onmessage = (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id && pending.has(msg.id)) {
        const p = pending.get(msg.id);
        pending.delete(msg.id);
        msg.error ? p.reject(new Error(JSON.stringify(msg.error))) : p.resolve(msg.result);
      } else if (msg.method === "Runtime.exceptionThrown") {
        errors.push(msg.params?.exceptionDetails?.exception?.description || msg.params?.exceptionDetails?.text || "exception");
      } else if (msg.method === "Runtime.consoleAPICalled" && msg.params?.type === "error") {
        errors.push((msg.params.args || []).map((a) => a.value ?? a.description ?? "").join(" "));
      } else if (msg.method === "Log.entryAdded" && msg.params?.entry?.level === "error") {
        errors.push(msg.params.entry.text || "log error");
      }
    };
    ws.onopen = () => {
      const send = (method, params = {}) => new Promise((res, rej) => {
        const id = ++seq;
        pending.set(id, { resolve: res, reject: rej });
        ws.send(JSON.stringify({ id, method, params }));
      });
      const evaluate = async (expression) => {
        const res = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
        if (res.exceptionDetails) throw new Error(res.exceptionDetails.exception?.description || res.exceptionDetails.text || "evaluate failed");
        return res.result?.value;
      };
      resolve({ ws, send, evaluate, errors });
    };
  });
}

if (await target()) throw new Error(`CDP port ${port} already has a KOKATai page; quit the running app first`);
if (!fs.existsSync(exe)) throw new Error(`Missing exe: ${exe}`);

const results = [];
for (let run = 1; run <= runs; run++) {
  const started = performance.now();
  const env = { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}` };
  const child = spawn(exe, [], { env, detached: true, stdio: "ignore", windowsHide: true });
  child.unref();
  const pid = child.pid;
  let readyMs = null;
  let page = null;
  const deadline = Date.now() + 20000;
  try {
    while (Date.now() < deadline) {
      page = await target();
      if (page) {
        readyMs = Math.round(performance.now() - started);
        break;
      }
      await sleep(50);
    }
    if (!page) throw new Error("CDP target did not appear within 20s");
    const { ws, send, evaluate, errors } = await connect(page);
    try {
      await send("Runtime.enable");
      await send("Log.enable");
      // Let the first screen, data and optional lazy chunks settle.
      const settleDeadline = Date.now() + 8000;
      while (Date.now() < settleDeadline) {
        const hasOv = await evaluate("!!document.querySelector('.ov')").catch(() => false);
        if (hasOv) break;
        await sleep(100);
      }
      await sleep(2200);
      const info = await evaluate(`(() => {
        const ov = document.querySelector(".ov");
        const cards = ov ? Array.from(ov.children).filter((el) => el.offsetWidth || el.offsetHeight || el.getClientRects().length) : [];
        const nav = performance.getEntriesByType("navigation")[0];
        return {
          title: document.title,
          href: location.href,
          nav: nav ? { domInteractive: nav.domInteractive, domContentLoadedEventEnd: nav.domContentLoadedEventEnd, loadEventEnd: nav.loadEventEnd } : null,
          ovClass: ov ? ov.className : null,
          visibleCards: cards.length,
          canvas: document.querySelectorAll("canvas").length,
          svg: document.querySelectorAll(".ov svg").length,
          domNodes: document.querySelectorAll("*").length,
          storedView: (() => { try { return localStorage.getItem("kokatai:overview:view"); } catch { return "n/a"; } })(),
          heap: performance.memory ? performance.memory.usedJSHeapSize : null,
          resources: performance.getEntriesByType("resource").map((e) => ({ name: e.name, duration: e.duration, decodedBodySize: e.decodedBodySize || 0 })),
        };
      })()`);
      const assets = info.resources
        .filter((e) => /\/assets\//.test(e.name))
        .map((e) => {
          const name = decodeURIComponent(e.name.split("?")[0].split("/").pop() || "");
          return { name, size: assetSize(name, e.decodedBodySize || 0), duration: Math.round(e.duration) };
        })
        .sort((a, b) => b.size - a.size);
      const js = assets.filter((a) => a.name.endsWith(".js"));
      const css = assets.filter((a) => a.name.endsWith(".css"));
      const wsInfo = spawnSync("powershell", ["-NoProfile", "-Command", `(Get-Process -Id ${pid} -ErrorAction SilentlyContinue).WorkingSet64`], { encoding: "utf8", windowsHide: true });
      results.push({
        run,
        readyMs,
        exe,
        title: info.title,
        hash: (info.href.split("#")[1] || ""),
        ovClass: info.ovClass,
        visibleCards: info.visibleCards,
        canvas: info.canvas,
        svg: info.svg,
        domNodes: info.domNodes,
        storedView: info.storedView,
        heapUsed: info.heap,
        workingSetBytes: Number(wsInfo.stdout.trim()) || null,
        jsBytes: js.reduce((s, a) => s + a.size, 0),
        jsCount: js.length,
        cssBytes: css.reduce((s, a) => s + a.size, 0),
        assets,
        errors,
      });
    } finally {
      ws.close();
    }
  } finally {
    spawnSync(exe, ["--quit"], { timeout: 5000, windowsHide: true });
    const quitDeadline = Date.now() + 8000;
    while (Date.now() < quitDeadline && alive(pid)) await sleep(100);
    if (alive(pid)) spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"], { timeout: 5000, windowsHide: true });
    const portDeadline = Date.now() + 5000;
    while (Date.now() < portDeadline && (await target())) await sleep(100);
  }
}

const median = (values) => {
  const v = values.filter((n) => typeof n === "number").sort((a, b) => a - b);
  if (!v.length) return null;
  const mid = Math.floor(v.length / 2);
  return v.length % 2 ? v[mid] : Math.round((v[mid - 1] + v[mid]) / 2);
};
const summary = {
  runs,
  exe,
  readyMs: median(results.map((r) => r.readyMs)),
  jsBytes: median(results.map((r) => r.jsBytes)),
  jsCount: median(results.map((r) => r.jsCount)),
  cssBytes: median(results.map((r) => r.cssBytes)),
  domNodes: median(results.map((r) => r.domNodes)),
  heapUsed: median(results.map((r) => r.heapUsed)),
  workingSetBytes: median(results.map((r) => r.workingSetBytes)),
  visibleCards: median(results.map((r) => r.visibleCards)),
  canvas: median(results.map((r) => r.canvas)),
};
const out = { summary, results };
if (outFile) fs.writeFileSync(path.resolve(outFile), JSON.stringify(out, null, 2));
console.log(JSON.stringify(out, null, 2));
