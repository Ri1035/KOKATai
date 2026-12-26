<script setup lang="ts">
// 设置 · shadcn, dense + colourful (12-dense-varied §6: keep the layout, apply §3 density and §2 colour). The page keeps
// its three-column layout —
//   [sticky index: brand card + shadcn sidebar nav] [shadcn cards = header + content + grouped rows + footer] [一览 ≥1360px]
// Every section has an accent (a palette var, SECTION_ACCENT) that colours its title square, its row icon tiles and its
// index icon, so every card carries colour. Chart types on the page: area (数据 › 记录概况 by month, export / clear
// ranges as dashed bands), radial bar (记录覆盖), radar (一览 › 每周节律), sparklines (一览 KPI cards), horizontal
// stacked bars (行为 › 规则概况) and tiny daily bars (range previews). 外观 = theme only (配色/主题色 removed).
// All colours are CSS vars / chart tokens, so a palette roll re-themes the page live.
// Every change auto-saves (debounced). A header search filters rows across all groups.
import { computed, nextTick, onBeforeUnmount, onMounted, provide, reactive, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { open, save } from "@tauri-apps/plugin-dialog";
import { langs, t, tn } from "../i18n";
import T from "../i18n/T";
import { dateText } from "../i18n/fmt";
import { api, type AppInfo, type BrowserExtInfo, type CategoryImport, type CompactResult, type Config, type DataHealth } from "../lib/api";
import { state, fail, loadCategories, saveConfig, setLive, SYSTEM_FONT, toast } from "../lib/store";
import { confirm, copyText } from "../lib/ui";
import { openLegacyImport } from "../lib/legacy";
import { backupLine, everyText, fileSize } from "../lib/backup";
import { ymd, today, addDays, dur } from "../lib/time";
import { Button, EmptyState, IconButton, Input, SearchInput, Segmented, Select, Skeleton, Switch, type SegOption, type SelectOption } from "../components/ui";
import { durShort } from "../lib/charts";
import { change } from "../lib/time";
import Icon from "../components/Icon.vue";
import LogoMark from "../components/LogoMark.vue";
import StringList from "../components/StringList.vue";
import SettingSection from "../components/settings/SettingSection.vue";
import SettingRow from "../components/settings/SettingRow.vue";
import ThemePicker from "../components/settings/ThemePicker.vue";
import DateRange from "../components/settings/DateRange.vue";
import LinkGroups from "../components/settings/LinkGroups.vue";
import SettingsGlance from "../components/settings/SettingsGlance.vue";
import ReminderRules from "../components/settings/ReminderRules.vue";
import RuleStats from "../components/settings/RuleStats.vue";
import UsageHistory from "../components/settings/UsageHistory.vue";
import RangeBars from "../components/settings/RangeBars.vue";
import CardTrend from "../components/settings/CardTrend.vue";
import UncategorizedManager from "../components/settings/UncategorizedManager.vue";
import { START_PAGES, statusName, themeName } from "../components/settings/names";
import { reloadUsage, sliceDays, useUsage } from "../components/settings/usage";
import { QUERY_KEY, VIS_KEY } from "../components/settings/context";
import { useWindowWidth } from "../components/apps/useWindowWidth";

const route = useRoute();
const usage = useUsage();
const clone = (c: Config): Config => JSON.parse(JSON.stringify(c));

const cfg = ref<Config | null>(state.config ? clone(state.config) : null);
const info = ref<AppInfo | null>(null);
const infoBusy = ref(false);
const browsers = ref<BrowserExtInfo[]>([]);
const browsersLoaded = ref(false);

// ------------------------------------------------------------------ auto-save
const saving = ref(false);
const savedFlash = ref(false);
let timer: number | undefined;
let flashTimer: number | undefined;
let pending: Config | null = null;
let syncing = false; // true while cfg is replaced from outside (do not echo back a save)

async function doSave() {
  clearTimeout(timer);
  timer = undefined;
  const c = pending;
  pending = null;
  if (!c) return;
  saving.value = true;
  try {
    await saveConfig(c);
    savedFlash.value = true;
    clearTimeout(flashTimer);
    flashTimer = window.setTimeout(() => (savedFlash.value = false), 1200);
    refreshInfo();
  } catch (e) {
    fail(e);
  } finally {
    saving.value = false;
  }
}
function schedule(c: Config, delay = 300) {
  pending = clone(c);
  clearTimeout(timer);
  timer = window.setTimeout(doSave, delay);
}
watch(
  cfg,
  (c, old) => {
    if (!c || !old || syncing) return;
    // Theme and language should feel instant.
    const g = state.config?.General;
    const instant = !!g && (g.Theme !== c.General.Theme || g.Language !== c.General.Language);
    schedule(c, instant ? 60 : 300);
  },
  { deep: true },
);
// Config edited elsewhere (context menu ignore / whitelist / link actions) → pull it in when nothing is pending.
watch(
  () => state.config,
  (sc) => {
    if (!sc || pending || saving.value) return;
    if (cfg.value && JSON.stringify(sc) === JSON.stringify(cfg.value)) return;
    syncing = true;
    cfg.value = clone(sc);
    nextTick(() => (syncing = false));
  },
);

// ------------------------------------------------------------------ 1.x still starts with Windows
const oldAutostart = ref(false);
const oldBusy = ref(false);
function onWindowFocus() {
  if (!infoBusy.value) refreshInfo();
}
onMounted(async () => {
  oldAutostart.value = await api.legacyAutostart().catch(() => false);
  window.addEventListener("focus", onWindowFocus);
});
onBeforeUnmount(() => {
  window.removeEventListener("focus", onWindowFocus);
});
async function stopOldAutostart() {
  oldBusy.value = true;
  try {
    const r = await api.legacyDisableAutostart();
    if (r === "off") oldAutostart.value = false;
    toast(t(r === "off" ? "legacy.autostartOff" : r === "declined" ? "legacy.autostartDeclined" : "legacy.autostartFailed"), r === "off" ? "info" : "error");
  } catch (e) {
    fail(e);
  } finally {
    oldBusy.value = false;
  }
}

async function refreshBrowsers() {
  try {
    browsers.value = await api.browserExtensions();
  } catch {
    /* non-fatal: keep previous list */
  } finally {
    browsersLoaded.value = true;
  }
}
const installedBrowserNames = computed(() =>
  browsers.value.filter((b) => b.state === "connected" || b.state === "installed").map((b) => b.name),
);
const browsersSummary = computed(() => {
  if (!browsersLoaded.value) return t("set.ext.browsers.checking");
  if (!browsers.value.length) return t("set.ext.browsers.empty");
  const names = installedBrowserNames.value;
  if (!names.length) return t("set.ext.browsers.noneInstalled");
  return t("set.ext.browsers.summary", { names: names.join(t("common.listSep")) });
});
function formatLastSeen(ts: string): string {
  const m = ts.match(/^(\d{4})-(\d{2})-(\d{2}) (\d{2}:\d{2})/);
  if (!m) return ts;
  return `${m[1]}-${m[2]}-${m[3]}` === ymd(today()) ? m[4] : `${Number(m[2])}/${Number(m[3])} ${m[4]}`;
}

async function refreshInfo(manual = false) {
  infoBusy.value = true;
  try {
    const [nextInfo] = await Promise.all([api.info(manual), refreshBrowsers()]);
    info.value = nextInfo;
    if (manual) toast(t(info.value.webServerRunning ? "set.srv.toastOn" : "set.srv.toastOff"), info.value.webServerRunning ? "info" : "error");
  } catch (e) {
    if (manual) fail(e);
  } finally {
    infoBusy.value = false;
  }
}

// ------------------------------------------------------------------ options
const pages = computed<SelectOption<number>[]>(() => START_PAGES.map((p, i) => ({ value: i, label: t(p.label), icon: p.icon })));
const languages = computed<SelectOption<string>[]>(() => [
  { value: "", label: t("set.lang.system") },
  ...langs.value.map((l) => ({ value: l.code, label: l.name })),
]);
/** A code this version does not know counts as "follow Windows". */
const language = computed({
  get: () => languages.value.find((o) => o.value === cfg.value?.General.Language)?.value ?? "",
  set: (v) => (cfg.value!.General.Language = v),
});
const AWAY_PRESETS = [5, 15, 30, 60] as const;
const awayOptions = computed<SegOption<number>[]>(() => AWAY_PRESETS.map((n) => ({ value: n, label: t("common.nMin", { n }) })));
const awayMinutesModel = computed({
  get: () => {
    const v = cfg.value?.Behavior.AwayMinutes ?? 30;
    return AWAY_PRESETS.includes(v as (typeof AWAY_PRESETS)[number])
      ? v
      : AWAY_PRESETS.reduce((best, p) => (Math.abs(p - v) < Math.abs(best - v) ? p : best), 30);
  },
  set: (v: number) => {
    if (cfg.value) cfg.value.Behavior.AwayMinutes = v;
  },
});

const ZOOMS: SegOption<number>[] = [100, 110, 125].map((v) => ({ value: v, label: `${v}%` }));

// ------------------------------------------------------------------ live display
/** Not a part of `cfg`: the tray and the display's own menu change it too. */
const live = computed(() => state.config?.Live);
const liveLines = computed<SelectOption<number>[]>(() => [
  { value: 0, label: t("set.live.line.app") },
  { value: 1, label: t("set.live.line.screen") },
]);

// ------------------------------------------------------------------ font (外观)
const fonts = computed<SegOption[]>(() => (["default", "system", "custom"] as const).map((v) => ({ value: v, label: t(`set.font.${v}`) })));
/** 自定义 picked: stays so while the name is still empty (saved as 默认). */
const customFont = ref(false);
let lastFont = ""; // the name comes back after a look at the other two
const fontMode = computed({
  get: () => {
    const f = cfg.value?.General.FontFamily.trim() ?? "";
    return customFont.value ? "custom" : !f ? "default" : f === SYSTEM_FONT ? "system" : "custom";
  },
  set: (m) => {
    const g = cfg.value!.General;
    if (fontMode.value === "custom") lastFont = g.FontFamily;
    customFont.value = m === "custom";
    g.FontFamily = m === "custom" ? lastFont : m === "system" ? SYSTEM_FONT : "";
  },
});
const fontName = computed({
  get: () => cfg.value?.General.FontFamily ?? "",
  set: (v: string | number) => {
    customFont.value = true;
    cfg.value!.General.FontFamily = String(v);
  },
});

// ------------------------------------------------------------------ search
const query = ref("");
const searching = computed(() => query.value.trim().length > 0);
const uncCounts = ref({ app: 0, site: 0 });
const uncTotal = computed(() => uncCounts.value.app + uncCounts.value.site);
const ww = useWindowWidth();
provide(QUERY_KEY, query);
const vis = reactive(new Map<string, boolean>());
provide(VIS_KEY, vis);
const hidden = computed(() => new Set(SECTIONS.filter((s) => vis.get(s.id) === false).map((s) => s.id as string)));
const noMatch = computed(() => searching.value && hidden.value.size === SECTIONS.length);

// ------------------------------------------------------------------ top sliding tabs (6 merged groups)
const SECTIONS = [
  { id: "general", icon: "settings" },
  { id: "appearance", icon: "sun" },
  { id: "startup", icon: "power" },
  { id: "live", icon: "monitor" },
  { id: "web", icon: "globe" },
  { id: "behavior", icon: "eyeoff" },
  { id: "uncategorized", icon: "inbox" },
  { id: "reminders", icon: "bell" },
  { id: "links", icon: "link" },
  { id: "data", icon: "database" },
  { id: "about", icon: "info" },
] as const satisfies readonly { id: string; icon: string }[];
type SectionId = (typeof SECTIONS)[number]["id"];

const TABS = [
  { id: "general", icon: "settings", sections: ["general", "appearance", "startup", "live"] as const },
  { id: "rules", icon: "eyeoff", sections: ["behavior", "reminders", "links"] as const },
  { id: "web", icon: "globe", sections: ["web"] as const },
  { id: "uncategorized", icon: "inbox", sections: ["uncategorized"] as const },
  { id: "data", icon: "database", sections: ["data"] as const },
  { id: "about", icon: "info", sections: ["about"] as const },
] as const;
type TabId = (typeof TABS)[number]["id"];

const TAB_OF: Record<SectionId, TabId> = {
  general: "general",
  appearance: "general",
  startup: "general",
  live: "general",
  behavior: "rules",
  reminders: "rules",
  links: "rules",
  web: "web",
  uncategorized: "uncategorized",
  data: "data",
  about: "about",
};

/** Section accent colours (palette vars → live re-theme). */
const SECTION_ACCENT: Record<SectionId, string> = {
  general: "var(--chart-7)",
  appearance: "var(--chart-6)",
  startup: "var(--chart-5)",
  live: "var(--chart-7)",
  web: "var(--web)",
  behavior: "var(--chart-3)",
  uncategorized: "var(--chart-1)",
  reminders: "var(--chart-6)",
  links: "var(--chart-4)",
  data: "var(--chart-2)",
  about: "var(--chart-8)",
};

/** Groups with at least two apps: the others do nothing. */
const liveLinks = computed(() => cfg.value?.Links.filter((l) => l.ProcessList.length >= 2).length ?? 0);
/** Compact status badge on top sliding tabs where genuinely informative. */
const tabBadge = computed<Partial<Record<TabId, { t?: string; c?: string; dot?: boolean }>>>(() => {
  const c = cfg.value;
  if (!c) return {};
  return {
    web: !c.General.IsWebEnabled
      ? undefined
      : info.value?.webServerRunning
        ? info.value.connectedCount > 0
          ? { t: String(info.value.connectedBrowsers.length || info.value.connectedCount), c: "var(--success)", dot: true }
          : { c: "var(--success)", dot: true }
        : info.value && !info.value.sandbox
          ? { c: "var(--destructive)", dot: true }
          : undefined,
    uncategorized: uncTotal.value > 0 ? { t: String(uncTotal.value), c: "var(--primary-text)" } : undefined,
    data: c.Backup.IsEnabled && state.backup?.error ? { c: "var(--destructive)", dot: true } : undefined,
    about: state.update ? { c: "var(--primary-text)", dot: true } : undefined,
  };
});

// ------------------------------------------------------------------ sliding capsule indicator (matches TopBar.vue)
const activeTab = ref<TabId>("general");
const root = ref<HTMLElement>();
const capRef = ref<HTMLElement>();
const tabEls = new Map<TabId, HTMLElement>();
const ind = ref({ x: 0, w: 0, ready: false });
let scroller: HTMLElement | null = null;
let capRo: ResizeObserver | null = null;

function setTabEl(id: TabId, el: unknown) {
  if (el instanceof HTMLElement) tabEls.set(id, el);
  else tabEls.delete(id);
}

function measureTab() {
  const el = tabEls.get(activeTab.value);
  if (!el || el.offsetWidth <= 0) return;
  ind.value = { x: el.offsetLeft, w: el.offsetWidth, ready: ind.value.ready };
  if (!ind.value.ready) {
    requestAnimationFrame(() => {
      ind.value = { ...ind.value, ready: true };
    });
  }
}

watch([activeTab, uncTotal, () => info.value?.connectedCount, () => cfg.value?.General.Language, ww], () => {
  nextTick(measureTab);
});

function isShown(id: SectionId): boolean {
  return searching.value || activeTab.value === TAB_OF[id];
}
function tabHidden(tab: (typeof TABS)[number]): boolean {
  return searching.value && tab.sections.every((sid) => vis.get(sid) === false);
}
function findScroller(el: HTMLElement | null): HTMLElement | null {
  for (let p = el?.parentElement; p; p = p.parentElement) {
    const o = getComputedStyle(p).overflowY;
    if (o === "auto" || o === "scroll") return p;
  }
  return null;
}
function selectTab(id: TabId) {
  if (searching.value) query.value = "";
  activeTab.value = id;
  history.replaceState(history.state, "", `#/settings#${id}`);
  nextTick(() => {
    measureTab();
    if (!scroller) scroller = findScroller(root.value ?? null);
    scroller?.scrollTo({ top: 0, behavior: "auto" });
  });
}
function go(id: string) {
  const asTab = TABS.find((tb) => tb.id === id)?.id;
  if (asTab) {
    selectTab(asTab);
    return;
  }
  if (!SECTIONS.some((s) => s.id === id)) return;
  const sid = id as SectionId;
  const targetTab = TAB_OF[sid];
  if (searching.value) query.value = "";
  activeTab.value = targetTab;
  history.replaceState(history.state, "", `#/settings#${sid}`);
  nextTick(() => {
    measureTab();
    const isFirst = TABS.find((tb) => tb.id === targetTab)?.sections[0] === sid;
    if (isFirst) {
      if (!scroller) scroller = findScroller(root.value ?? null);
      scroller?.scrollTo({ top: 0, behavior: "auto" });
    } else {
      document.getElementById(`s-${sid}`)?.scrollIntoView({ behavior: "smooth", block: "start" });
    }
  });
}
async function jumpToHash() {
  const h = (route.hash || "").replace(/^#/, "");
  if (h === "titles") {
    query.value = "";
    activeTab.value = "rules";
    await nextTick();
    measureTab();
    return void requestAnimationFrame(() => pickRule("titles", "auto"));
  }
  if (!h) return;
  go(h);
}

// The notice can be clicked while this page is open.
watch(() => route.hash, jumpToHash);
onMounted(async () => {
  scroller = findScroller(root.value ?? null);
  if (capRef.value && typeof ResizeObserver !== "undefined") {
    capRo = new ResizeObserver(() => measureTab());
    capRo.observe(capRef.value);
  }
  nextTick(measureTab);
  refreshInfo();
  countTitles();
  if (!cfg.value) {
    try {
      const c = await api.config();
      syncing = true;
      cfg.value = c;
      await nextTick();
      syncing = false;
    } catch (e) {
      fail(e);
    }
  }
  jumpToHash();
  nextTick(measureTab);
});
onBeforeUnmount(() => {
  capRo?.disconnect();
  clearTimeout(flashTimer);
  if (pending) doSave(); // flush a change made <300ms before leaving
});

// ------------------------------------------------------------------ data
const t0 = today();
const expStart = ref(ymd(new Date(t0.getFullYear(), t0.getMonth(), 1)));
const expEnd = ref(ymd(t0));
const clearStart = ref(ymd(addDays(t0, -30)));
const clearEnd = ref(ymd(t0));
const exporting = ref(false);
const clearing = ref(false);

/** Inclusive day count of a yyyy-MM-dd range (0 when invalid). */
function days(s: string, e: string): number {
  if (!s || !e || s > e) return 0;
  return Math.round((new Date(e + "T00:00:00").getTime() - new Date(s + "T00:00:00").getTime()) / 86400000) + 1;
}
const expDays = computed(() => days(expStart.value, expEnd.value));
const clearDays = computed(() => days(clearStart.value, clearEnd.value));

async function exportData() {
  if (expStart.value > expEnd.value) return toast(t("set.range.wrong"), "error");
  const dir = await open({ directory: true, title: t("set.export.pick") });
  if (typeof dir !== "string") return;
  exporting.value = true;
  try {
    const files = await api.exportData(dir, expStart.value, expEnd.value);
    toast(tn("set.export.done", files.length));
    api.openPath(dir).catch(() => {});
  } catch (e) {
    fail(e);
  } finally {
    exporting.value = false;
  }
}
/** 复制为表格 (#183): the export range as tab-separated text. */
const tableDaily = ref(false);
const copyingTable = ref(false);
async function copyTable() {
  copyingTable.value = true;
  try {
    const text = await api.usageTable(expStart.value, expEnd.value, tableDaily.value);
    const rows = text.split("\n").length - 1; // the first line is the header
    if (!rows) return toast(t("common.noRecords"));
    await copyText(text);
    toast(tn("set.table.done", rows));
  } catch (e) {
    fail(e);
  } finally {
    copyingTable.value = false;
  }
}
async function clearData() {
  if (clearStart.value > clearEnd.value) return toast(t("set.range.wrong"), "error");
  const ok = await confirm(
    t("set.clear"),
    tn("set.clear.ask", clearDays.value, { a: dateText("date.iso", clearStart.value), b: dateText("date.iso", clearEnd.value) }),
    { ok: t("common.clear"), danger: true },
  );
  if (!ok) return;
  clearing.value = true;
  try {
    await api.clearRange(clearStart.value, clearEnd.value);
    countTitles();
    state.tick++;
    reloadUsage();
    toast(t("common.cleared"));
  } catch (e) {
    fail(e);
  } finally {
    clearing.value = false;
  }
}
/** Window titles: how many are recorded, and deleting them all. */
const titles = ref(0);
const clearingTitles = ref(false);
const countTitles = () => api.titleCount().then((n) => (titles.value = n), fail);
async function clearTitles() {
  if (!(await confirm(t("set.clearTitles"), t("set.clearTitles.ask"), { ok: t("common.clear"), danger: true }))) return;
  clearingTitles.value = true;
  try {
    await api.clearTitles();
    await countTitles();
    state.tick++;
    toast(t("common.cleared"));
  } catch (e) {
    fail(e);
  } finally {
    clearingTitles.value = false;
  }
}
/** Who switches it on here knows about it. */
function setTitles(on: boolean) {
  const b = cfg.value!.Behavior;
  b.IsWindowTitleEnabled = on;
  if (on) b.IsTitleNoticeShown = true;
}
/** Category files (#207). */
const JSON_FILES = [{ name: "JSON", extensions: ["json"] }];
const catBusy = ref<"" | "in" | "out">("");
const hasCats = computed(() => state.categories.length + state.webCategories.length > 0);
async function exportCats() {
  try {
    const path = await save({ filters: JSON_FILES, defaultPath: "tai-categories.json" });
    if (!path) return;
    catBusy.value = "out";
    await api.exportCategories(path);
    toast(t("set.cats.exported"));
  } catch (e) {
    fail(e);
  } finally {
    catBusy.value = "";
  }
}
function catsText(r: CategoryImport): string {
  const items = [r.apps ? tn("common.nApps", r.apps) : "", r.sites ? tn("common.nSites", r.sites) : ""].filter(Boolean);
  return [
    r.categories && tn("set.cats.new", r.categories),
    r.rules && tn("set.cats.rules", r.rules),
    items.length && t("set.cats.sort", { what: items.length > 1 ? t("set.cats.both", { a: items[0], b: items[1] }) : items[0] }),
    r.mappedSites && tn("set.cats.mapped", r.mappedSites),
    r.kept && tn("set.cats.kept", r.kept),
    r.skippedRules && tn("set.cats.skipped", r.skippedRules),
  ]
    .filter(Boolean)
    .join("\n");
}
async function importCats() {
  try {
    const path = await open({ filters: JSON_FILES, multiple: false });
    if (typeof path !== "string") return;
    catBusy.value = "in";
    const r = await api.importCategories(path, true);
    if (!(r.categories || r.rules || r.apps || r.sites || r.mappedSites)) return toast(t("set.cats.nothing"));
    if (!(await confirm(t("set.cats.ask"), catsText(r), { ok: t("common.import") }))) return;
    await api.importCategories(path, false);
    await loadCategories();
    state.tick++;
    toast(t("set.cats.imported"));
  } catch (e) {
    fail(e);
  } finally {
    catBusy.value = "";
  }
}
async function copyDir() {
  if (!info.value) return;
  try {
    await copyText(info.value.dataDir);
    toast(t("set.dir.copied"));
  } catch (e) {
    fail(e);
  }
}
function openDir() {
  if (info.value) api.openPath(info.value.dataDir).catch(fail);
}
/** `<data root>\Log` (the data dir is the root: Data/, Log/, AppIcons/ ... sit side by side). */
const logDir = computed(() => (info.value ? `${info.value.dataDir.replace(/[\\/]+$/, "")}\\Log` : ""));
function openLogDir() {
  if (logDir.value) api.openPath(logDir.value).catch(fail);
}
const copyingDiag = ref(false);
const savingDiag = ref(false);
const savedDiagPath = ref<string | null>(null);
async function copyDiagnostics() {
  copyingDiag.value = true;
  try {
    await copyText(await api.diagnosticsText());
    toast(t("set.diag.done"));
  } catch (e) {
    fail(e);
  } finally {
    copyingDiag.value = false;
  }
}
async function saveDiagnostics() {
  if (savingDiag.value) return;
  let path: string | null = null;
  try {
    const base = info.value?.dataDir.replace(/[\\/]+$/, "");
    path = await save({
      title: t("set.diag.saveTitle"),
      defaultPath: base ? `${base}\\KOKATai-diagnostics-${ymd(today())}.txt` : `KOKATai-diagnostics-${ymd(today())}.txt`,
      filters: [{ name: "TXT", extensions: ["txt"] }],
    });
  } catch (e) {
    fail(e);
    return;
  }
  if (typeof path !== "string") return;
  savingDiag.value = true;
  try {
    await api.writeTextFile(path, await api.diagnosticsText());
    savedDiagPath.value = path;
    const name = path.split(/[\\/]/).pop() || path;
    toast(t("set.diag.saved", { name }));
  } catch (e) {
    fail(e);
  } finally {
    savingDiag.value = false;
  }
}
const openUrl = (u: string) => api.openUrl(u).catch(fail);

// ------------------------------------------------------------------ 数据体检与压缩
const health = ref<DataHealth | null>(null);
const healthBusy = ref(false);
const compacting = ref(false);
const compactResult = ref<CompactResult | null>(null);
const healthBad = computed(() => health.value !== null && !health.value.ok);
const healthMeta = computed(() => {
  if (healthBusy.value || !health.value) return "";
  const time = health.value.checkedAt?.slice(11, 16) || "--:--";
  return t("set.health.at", { time, ms: health.value.elapsedMs });
});
const compactResultText = computed(() => {
  const r = compactResult.value;
  if (!r) return "";
  const saved = r.savedBytes === 0 ? "0 KB" : r.savedBytes < 1024 ? `${r.savedBytes} B` : fileSize(r.savedBytes);
  return t("set.compact.result", { before: fileSize(r.beforeBytes), after: fileSize(r.afterBytes), size: saved });
});
const healthText = computed(() => {
  if (healthBusy.value) return t("set.health.checking");
  const h = health.value;
  if (!h) return t("set.health.d");
  if (!h.ok) return t("set.health.bad", { detail: h.detail });
  return t("set.health.ok", {
    apps: h.apps,
    days: h.days,
    hours: h.hours,
    sites: h.sites,
    pages: h.pages,
    size: fileSize(h.dbBytes),
  });
});
async function checkHealth() {
  if (healthBusy.value) return;
  healthBusy.value = true;
  try {
    health.value = await api.dataHealth();
  } catch (e) {
    fail(e);
  } finally {
    healthBusy.value = false;
  }
}
async function compactDatabase() {
  if (compacting.value) return;
  compacting.value = true;
  try {
    const r = await api.compactDatabase();
    compactResult.value = r;
    if (health.value) health.value = { ...health.value, dbBytes: r.afterBytes };
    const saved = r.savedBytes === 0 ? "0 KB" : r.savedBytes < 1024 ? `${r.savedBytes} B` : fileSize(r.savedBytes);
    toast(t("set.compact.done", { size: saved }));
  } catch (e) {
    fail(e);
  } finally {
    compacting.value = false;
  }
}

// ------------------------------------------------------------------ 自动备份 (#221)
const backingUp = ref(false);
const backupInfo = computed(() => backupLine(state.backup, !!cfg.value?.Backup.IsEnabled));
/** The usual values, and the present one when it was set in the file. */
const withOwn = (list: number[], own: number) => (list.includes(own) ? list : [...list, own].sort((a, b) => a - b));
const everyOptions = computed<SelectOption<number>[]>(() => withOwn([1, 7], cfg.value?.Backup.EveryDays ?? 1).map((n) => ({ value: n, label: everyText(n) })));
const keepOptions = computed<SelectOption<number>[]>(() => withOwn([3, 7, 14, 30], cfg.value?.Backup.KeepCount ?? 7).map((n) => ({ value: n, label: tn("set.backup.copies", n) })));
/** False = cancelled. */
async function pickBackupFolder(): Promise<boolean> {
  const b = cfg.value!.Backup;
  const dir = await open({ directory: true, title: t("set.backup.pick"), defaultPath: b.Folder || undefined });
  if (typeof dir !== "string") return false;
  b.Folder = dir;
  return true;
}
async function setBackup(on: boolean) {
  const b = cfg.value!.Backup;
  if (on && !b.Folder && !(await pickBackupFolder())) return;
  b.IsEnabled = on;
}
function openBackupFolder() {
  if (cfg.value?.Backup.Folder) api.openPath(cfg.value.Backup.Folder).catch(fail);
}
async function backupNow() {
  if (!cfg.value!.Backup.Folder && !(await pickBackupFolder())) return;
  backingUp.value = true;
  try {
    await nextTick(); // a folder picked just now is pending only after the watcher ran
    if (pending) await doSave(); // the backend uses the saved settings
    const s = await api.backupNow();
    state.backup = s;
    toast(t("set.backup.done", { size: fileSize(s.lastBytes ?? s.dbBytes) }));
  } catch (e) {
    fail(e);
  } finally {
    backingUp.value = false;
  }
}

// ------------------------------------------------------------------ 检查更新 (#294)
const checking = ref(false);
const checked = ref<"latest" | "failed" | null>(null);
const updateText = computed(() => {
  if (checking.value) return t("set.update.checking");
  if (checked.value === "failed") return t("set.update.failed");
  if (state.update) return t("set.update.found", { v: state.update.version });
  return t(checked.value === "latest" ? "set.update.latest" : "set.update.hint");
});
async function checkUpdate() {
  checking.value = true;
  try {
    state.update = await api.checkUpdate();
    checked.value = "latest";
  } catch {
    checked.value = "failed"; // logged by the backend
  } finally {
    checking.value = false;
  }
}
/** Extension downloads: the bundled package ships with KOKATai; the release page carries the standalone zip. */
const EXT_CHROME = "https://github.com/Ri1035/KOKATai/releases/latest";
function openExtensionDir() {
  if (info.value?.extensionDir) api.openPath(info.value.extensionDir).catch(fail);
}
function openExtensionGuide() {
  if (info.value?.extensionGuide) api.openFile(info.value.extensionGuide).catch(fail);
}

// ------------------------------------------------------------------ 清空已忽略应用的记录 (#383)
const clearingIgnored = ref(false);
const ignoreRules = computed(() => {
  const b = cfg.value?.Behavior;
  return !!b && [...b.IgnoreProcessList, ...b.IgnoreURLList].some((s) => s.trim());
});
async function clearIgnored() {
  if (pending) await doSave(); // the backend matches the saved lists
  clearingIgnored.value = true;
  try {
    const d = await api.ignoredData();
    const apps = d.apps ? tn("set.clearIgnored.apps", d.apps, { dur: dur(d.appSeconds) }) : "";
    const sites = d.sites ? tn("set.clearIgnored.sites", d.sites, { dur: dur(d.siteSeconds) }) : "";
    if (!apps && !sites) {
      toast(t("set.clearIgnored.nothing"));
      return;
    }
    const ok = await confirm(
      t("set.clearIgnored"),
      t("set.clearIgnored.ask", { what: apps && sites ? t("set.clearIgnored.both", { apps, sites }) : apps || sites }),
      { ok: t("common.clear"), danger: true },
    );
    if (!ok) return;
    const r = await api.clearIgnored();
    state.tick++;
    reloadUsage();
    toast(tn("set.clearIgnored.done", r.apps + r.sites));
  } catch (e) {
    fail(e);
  } finally {
    clearingIgnored.value = false;
  }
}

const expRows = computed(() => sliceDays(usage.days.value, expStart.value, expEnd.value));
const clearRows = computed(() => sliceDays(usage.days.value, clearStart.value, clearEnd.value));
const ranges = computed(() => [
  ...(expDays.value ? [{ start: expStart.value, end: expEnd.value, tone: "primary" as const, label: t("common.export") }] : []),
  ...(clearDays.value ? [{ start: clearStart.value, end: clearEnd.value, tone: "danger" as const, label: t("common.clear") }] : []),
]);
const ruleRows = computed(() => {
  const b = cfg.value?.Behavior;
  if (!b) return [];
  return [
    { key: "ignore-app", label: t("set.ignoreApp"), list: b.IgnoreProcessList },
    { key: "ignore-url", label: t("set.ignoreUrl"), list: b.IgnoreURLList, urls: true },
    { key: "whitelist", label: t("set.white.short"), list: b.ProcessWhiteList, off: !b.IsWhiteList },
    { key: "url-whitelist", label: t("set.urlWhite.short"), list: b.URLWhiteList, urls: true, off: !b.IsURLWhiteList },
  ];
});
function pickRule(key: string, behavior: ScrollBehavior = "smooth") {
  const el = document.querySelector(`[data-rule="${key}"]`);
  el?.scrollIntoView({ behavior, block: "center" });
}

/** 数据 card footer: last 30 days vs the 30 before (apps + web). */
const dataTrend = computed(() => {
  if (usage.loading.value) return { text: t("common.loading"), dir: "flat" as const };
  const { cur, prev } = usage.window(30);
  const tot = (rows: { app: number; web: number }[]) => rows.reduce((s, r) => s + r.app + r.web, 0);
  const c = tot(cur);
  const p = tot(prev);
  const d = change(c, p);
  if (d === null) return { text: t("set.trend.only", { dur: durShort(c) }), dir: "flat" as const };
  if (d === 0) return { text: t("set.trend.same"), dir: "flat" as const };
  return { text: t(d > 0 ? "set.trend.more" : "set.trend.less", { p: Math.abs(d) }), dir: d > 0 ? ("up" as const) : ("down" as const) };
});

const saveText = computed(() => t(saving.value ? "set.saving" : savedFlash.value ? "common.saved" : "set.autosave"));
</script>

<template>
  <div ref="root" class="page st-page">
    <!-- Unified top sticky bar: compact KOKATai status + sliding capsule tabs + search -->
    <div class="st-top">
      <div class="st-bar">
        <div class="st-left">
          <button type="button" class="brand-pill" :title="t('set.sec.about')" @click="selectTab('about')">
            <LogoMark :size="20" :paused="state.status.state === 'paused'" />
            <span class="bp-n">KOKATai</span>
            <span class="bp-s">
              <span class="b-dot" :class="state.status.state" />{{ statusName(state.status.state) }}<template v-if="info"> · v{{ info.version }}</template>
            </span>
          </button>
          <span class="save" :class="{ saving, saved: savedFlash && !saving }">
            <span v-if="saving" class="spin" />
            <Icon v-else-if="savedFlash" name="check" :size="12" />
            {{ saveText }}
          </span>
        </div>

        <nav ref="capRef" class="st-capsule" :class="{ searching }" :aria-label="t('set.sections')">
          <span
            class="st-ind"
            :class="{ ready: ind.ready }"
            :style="{
              transform: `translateX(${ind.x}px)`,
              width: `${ind.w}px`,
              opacity: ind.w > 0 && !searching ? 1 : 0,
            }"
            aria-hidden="true"
          />
          <button
            v-for="tb in TABS"
            :key="tb.id"
            :ref="(el) => setTabEl(tb.id, el)"
            type="button"
            class="st-tab"
            :data-active="!searching && activeTab === tb.id"
            :class="{ off: tabHidden(tb) }"
            :aria-current="!searching && activeTab === tb.id ? 'page' : undefined"
            @click="selectTab(tb.id)"
          >
            <Icon :name="tb.icon" :size="13" class="st-ic" />
            <span>{{ t(`set.tab.${tb.id}`) }}</span>
            <span
              v-if="tabBadge[tb.id]"
              class="st-bdg tnum"
              :style="tabBadge[tb.id]?.c ? { color: tabBadge[tb.id]?.c } : undefined"
            >
              <span v-if="tabBadge[tb.id]?.dot" class="st-dot" />{{ tabBadge[tb.id]?.t }}
            </span>
          </button>
        </nav>

        <div class="st-right">
          <SearchInput v-model="query" size="sm" :width="176" :placeholder="t('set.search')" hotkey />
        </div>
      </div>
    </div>

    <div class="layout">
      <!-- ============================== groups -->
      <div v-if="!cfg" class="col">
        <div v-for="g in 3" :key="g" class="sk-g">
          <Skeleton :width="56" :height="10" />
          <div class="sk-grp">
            <div v-for="i in 3" :key="i" class="sk-row">
              <Skeleton :width="22" :height="22" :radius="5" />
              <div class="sk-l"><Skeleton :width="110" :height="11" /><Skeleton :width="200" :height="9" /></div>
              <Skeleton :width="28" :height="16" :radius="4" />
            </div>
          </div>
        </div>
      </div>

      <div v-else class="col">
        <EmptyState v-if="noMatch" size="sm" icon="search" :title="t('set.noMatch', { q: query.trim() })" />

        <!-- 常规 -->
        <SettingSection id="general" :active="isShown('general')" :accent="SECTION_ACCENT.general" :title="t('set.sec.general')" :description="t('set.desc.general')">
          <SettingRow icon="languages" :label="t('set.lang')" :description="t('set.lang.d')" :keywords="t('set.lang.kw')">
            <template #control><Select v-model="language" :options="languages" size="sm" placement="bottom-end" /></template>
          </SettingRow>
          <SettingRow icon="home" :label="t('set.startPage')" :description="t('set.startPage.d')" :keywords="t('set.startPage.kw')">
            <template #control>
              <Select v-model="cfg.General.StartPage" :options="pages" size="sm" placement="bottom-end" />
            </template>
          </SettingRow>
          <SettingRow icon="max" :label="t('set.winSize')" :description="t('set.winSize.d')" :keywords="t('set.winSize.kw')">
            <template #control><Switch v-model="cfg.General.IsSaveWindowSize" size="sm" /></template>
          </SettingRow>
        </SettingSection>

        <!-- 外观 -->
        <SettingSection
          id="appearance"
          :active="isShown('appearance')"
          :accent="SECTION_ACCENT.appearance"
          :title="t('set.sec.appearance')"
          :description="t('set.desc.appearance')"
          :footer="t('set.foot.appearance')"
        >
          <SettingRow
            icon="moon"
            :label="t('set.theme')"
            :description="cfg.General.Theme === 2 ? t('set.theme.dSystem') : t('set.theme.d', { theme: themeName(cfg.General.Theme) })"
            :keywords="t('set.theme.kw')"
          >
            <template #control><ThemePicker v-model="cfg.General.Theme" /></template>
          </SettingRow>
          <SettingRow icon="monitor" :label="t('set.zoom')" :description="t('set.zoom.d')" :keywords="t('set.zoom.kw')">
            <template #control><Segmented v-model="cfg.General.UiZoom" :options="ZOOMS" size="sm" /></template>
          </SettingRow>
          <SettingRow
            icon="type"
            :label="t('set.font')"
            :description="t(fontMode === 'custom' ? 'set.font.dCustom' : 'set.font.d')"
            :keywords="t('set.font.kw')"
          >
            <template #control>
              <Input v-if="fontMode === 'custom'" v-model="fontName" size="sm" class="font-in" :placeholder="t('set.font.placeholder')" :maxlength="64" />
              <Segmented v-model="fontMode" :options="fonts" size="sm" />
            </template>
          </SettingRow>
        </SettingSection>

        <!-- 启动 -->
        <SettingSection id="startup" :active="isShown('startup')" :accent="SECTION_ACCENT.startup" :title="t('set.sec.startup')" :description="t('set.desc.startup')" :footer="t('set.foot.startup')">
          <SettingRow icon="power" :label="t('set.autostart')" :description="t('set.autostart.d')" :keywords="t('set.autostart.kw')">
            <template #control><Switch v-model="cfg.General.IsStartatboot" size="sm" /></template>
          </SettingRow>
          <SettingRow v-if="oldAutostart" icon="alert" tone="danger" :label="t('set.oldAutostart')" :description="t('set.oldAutostart.d')" :keywords="t('set.autostart.kw')">
            <template #control><Button size="sm" icon="shield" :loading="oldBusy" @click="stopOldAutostart">{{ t("legacy.disable") }}</Button></template>
          </SettingRow>
          <SettingRow icon="app" :label="t('set.showOnStart')" :description="t('set.showOnStart.d')" :keywords="t('set.showOnStart.kw')">
            <template #control><Switch v-model="cfg.General.IsStartupShowMainWindow" size="sm" /></template>
          </SettingRow>
          <SettingRow icon="eye" :label="t('set.tray')" :description="t('set.tray.d')" :keywords="t('set.tray.kw')">
            <template #control><Switch v-model="cfg.General.ShowTrayIcon" size="sm" /></template>
          </SettingRow>
        </SettingSection>

        <!-- 实时显示 -->
        <SettingSection v-if="live" id="live" :active="isShown('live')" :accent="SECTION_ACCENT.live" :title="t('set.sec.live')" :description="t('set.desc.live')" :footer="t('set.foot.live')">
          <SettingRow icon="timer" :label="t('set.live.strip')" :description="t('set.live.strip.d')" :keywords="t('set.live.strip.kw')">
            <template #control><Switch :model-value="live.Strip" size="sm" @update:model-value="(v) => setLive({ Strip: v })" /></template>
          </SettingRow>
          <SettingRow v-if="live.Strip" icon="list" :label="t('set.live.line')" :keywords="t('set.live.strip.kw')">
            <template #control>
              <Select :model-value="live.ScreenLine ? 1 : 0" :options="liveLines" size="sm" placement="bottom-end" @update:model-value="(v) => setLive({ ScreenLine: v === 1 })" />
            </template>
          </SettingRow>
          <SettingRow icon="monitor" :label="t('set.live.panel')" :description="t('set.live.panel.d')" :keywords="t('set.live.panel.kw')">
            <template #control><Switch :model-value="live.Panel" size="sm" @update:model-value="(v) => setLive({ Panel: v })" /></template>
          </SettingRow>
          <SettingRow v-if="live.Strip || live.Panel" icon="lock" :label="t('set.live.lock')" :description="t('set.live.lock.d')" :keywords="t('set.live.strip.kw')">
            <template #control><Switch :model-value="live.Locked" size="sm" @update:model-value="(v) => setLive({ Locked: v })" /></template>
          </SettingRow>
        </SettingSection>

        <!-- 网站统计 -->
        <SettingSection id="web" :active="isShown('web')" :accent="SECTION_ACCENT.web" :title="t('set.sec.web')" :description="t('set.desc.web')" :footer="t('set.foot.web')">
          <SettingRow icon="globe" :label="t('set.web')" :keywords="t('set.web.kw')">
            <template #description>
              <T k="set.web.d">
                <template #chrome><button type="button" class="lnk" @click="openUrl(EXT_CHROME)">Chrome / Edge / Brave</button></template>
              </T>
            </template>
            <template #control><Switch v-model="cfg.General.IsWebEnabled" size="sm" /></template>
          </SettingRow>
          <SettingRow
            v-if="cfg.General.IsWebEnabled"
            icon="activity"
            :tone="info && !info.webServerRunning && !info.sandbox ? 'danger' : 'neutral'"
            :label="t('set.srv')"
            :keywords="t('set.srv.kw')"
          >
            <template #description>
              <span v-if="!info" class="stt muted"><span class="sd idle" />{{ t("set.srv.checking") }}</span>
              <span v-else-if="info.webServerRunning" class="stt ok"><span class="sd" />{{ t("set.srv.on") }} · <span class="mono">ws://127.0.0.1:8908</span></span>
              <span v-else-if="info.sandbox" class="stt muted"><span class="sd idle" />{{ t("set.srv.testLong") }}</span>
              <span v-else-if="info.webError === 'inUse'" class="stt bad"><span class="sd" />{{ t("set.srv.inUse") }}</span>
              <span v-else-if="info.webError === 'reserved'" class="stt bad"><span class="sd" />{{ t("set.srv.reserved") }}</span>
              <span v-else class="stt bad"><span class="sd" />{{ t("set.srv.other") }}</span>
            </template>
            <template #control>
              <Button size="sm" variant="ghost" icon="refresh" :loading="infoBusy" @click="refreshInfo(true)">{{ t("set.srv.refresh") }}</Button>
            </template>
          </SettingRow>
          <SettingRow
            v-if="cfg.General.IsWebEnabled"
            icon="globe"
            :label="t('set.ext.browsers')"
            :description="browsersSummary"
            :keywords="t('set.ext.browsers.kw')"
            :stack="browsers.length > 0"
          >
            <div v-if="browsers.length" class="ext-browsers">
              <div v-for="b in browsers" :key="b.process" class="ext-b" :class="b.state">
                <span class="ext-b-dot" />
                <span class="ext-b-name">{{ b.name }}</span>
                <span v-if="b.extVersion" class="ext-b-ver mono">v{{ b.extVersion }}</span>
                <span class="ext-b-state">{{ t(`set.ext.state.${b.state}`) }}</span>
                <span v-if="b.state === 'installed' && b.lastSeen" class="ext-b-seen tnum">{{ t("set.ext.lastSeen", { time: formatLastSeen(b.lastSeen) }) }}</span>
              </div>
            </div>
          </SettingRow>
          <SettingRow icon="file" :label="t('set.ext.guide')" :keywords="t('set.ext.guide.kw')" stack>
            <template #description>{{ t('set.ext.guide.d') }}</template>
            <div class="ext-actions">
              <Button v-if="info?.extensionGuide" size="sm" variant="ghost" icon="file" @click="openExtensionGuide">{{ t('set.ext.guide.open') }}</Button>
              <Button v-if="info?.extensionDir" size="sm" variant="ghost" icon="folderopen" @click="openExtensionDir">{{ t('set.ext.dir') }}</Button>
              <Button size="sm" variant="ghost" icon="download" @click="openUrl(EXT_CHROME)">{{ t('set.ext.download') }}</Button>
            </div>
          </SettingRow>
        </SettingSection>

        <!-- 行为 -->
        <SettingSection id="behavior" :active="isShown('behavior')" :accent="SECTION_ACCENT.behavior" :title="t('set.sec.behavior')" :description="t('set.desc.behavior')" :footer="t('set.foot.behavior')">
          <template #chart><RuleStats :rows="ruleRows" @pick="pickRule" /></template>
          <SettingRow
            icon="coffee"
            :label="t('set.away')"
            :description="tn('set.away.d', cfg.Behavior.AwayMinutes)"
            :keywords="t('set.away.kw')"
          >
            <template #control><Switch v-model="cfg.Behavior.IsSleepWatch" size="sm" /></template>
          </SettingRow>
          <SettingRow v-if="cfg.Behavior.IsSleepWatch" icon="timer" :label="t('set.awayAfter')" :description="t('set.awayAfter.d')" :keywords="t('set.awayAfter.kw')">
            <template #control>
              <Segmented v-model="awayMinutesModel" :options="awayOptions" size="sm" />
            </template>
          </SettingRow>
          <SettingRow v-if="cfg.Behavior.IsSleepWatch" icon="music" :label="t('set.mediaActive')" :description="t('set.mediaActive.d')" :keywords="t('set.mediaActive.kw')">
            <template #control><Switch v-model="cfg.Behavior.MediaKeepsActive" size="sm" /></template>
          </SettingRow>
          <SettingRow icon="filter" :label="t('set.hideIgnored')" :description="t('set.hideIgnored.d')" :keywords="t('set.hideIgnored.kw')">
            <template #control><Switch v-model="cfg.General.HideIgnoredInStats" size="sm" /></template>
          </SettingRow>
          <SettingRow
            data-rule="ignore-app"
            icon="eyeoff"
            :label="t('set.ignoreApp')"
            :description="t('set.ignoreApp.d')"
            :keywords="`${t('set.ignoreApp.kw')} ${cfg.Behavior.IgnoreProcessList.join(' ')}`"
            stack
          >
            <StringList
              v-model="cfg.Behavior.IgnoreProcessList"
              :placeholder="t('set.ignoreApp.placeholder')"
              file-name="ignore-process.json"
              :empty-text="t('set.ignoreApp.empty')"
              io
            />
          </SettingRow>
          <SettingRow
            data-rule="ignore-url"
            icon="globe"
            :label="t('set.ignoreUrl')"
            :description="t('set.ignoreUrl.d')"
            :keywords="`${t('set.ignoreUrl.kw')} ${cfg.Behavior.IgnoreURLList.join(' ')}`"
            stack
          >
            <StringList
              v-model="cfg.Behavior.IgnoreURLList"
              :placeholder="t('set.ignoreUrl.placeholder')"
              file-name="ignore-url.json"
              :empty-text="t('set.ignoreUrl.empty')"
              urls
              io
            />
          </SettingRow>
          <SettingRow
            icon="trash"
            tone="danger"
            :label="t('set.clearIgnored')"
            :description="t(cfg.Behavior.IgnoreURLList.some((s) => s.trim()) ? 'set.clearIgnored.dBoth' : 'set.clearIgnored.d')"
            :keywords="t('set.clearIgnored.kw')"
          >
            <template #control>
              <Button size="sm" variant="destructive" icon="trash" :loading="clearingIgnored" :disabled="!ignoreRules" @click="clearIgnored">{{ t("set.clearIgnored.button") }}</Button>
            </template>
          </SettingRow>
          <SettingRow
            icon="layers"
            :label="t('set.overlay')"
            :description="t('set.overlay.d')"
            :keywords="`${t('set.overlay.kw')} ${cfg.Behavior.OverlayProcessList.join(' ')}`"
            stack
          >
            <StringList
              v-model="cfg.Behavior.OverlayProcessList"
              :placeholder="t('set.overlay.placeholder')"
              :empty-text="t('set.overlay.empty')"
              :regex="false"
            />
          </SettingRow>
          <SettingRow data-rule="titles" icon="app" :label="t('set.titles')" :description="t('set.titles.d')" :keywords="t('set.titles.kw')">
            <template #control><Switch :model-value="cfg.Behavior.IsWindowTitleEnabled" size="sm" @update:model-value="setTitles" /></template>
          </SettingRow>
          <SettingRow
            v-if="cfg.Behavior.IsWindowTitleEnabled"
            icon="shield"
            :label="t('set.noTitles')"
            :description="t('set.noTitles.d')"
            :keywords="`${t('set.titles.kw')} ${cfg.Behavior.TitleIgnoreProcessList.join(' ')}`"
            stack
          >
            <StringList
              v-model="cfg.Behavior.TitleIgnoreProcessList"
              :placeholder="t('set.noTitles.placeholder')"
              file-name="title-ignore.json"
              :empty-text="t('set.overlay.empty')"
              :regex="false"
              io
            />
          </SettingRow>
          <SettingRow
            data-rule="whitelist"
            icon="shield"
            :label="t('set.white')"
            :description="t('set.white.d')"
            :keywords="`${t('set.white.kw')} ${cfg.Behavior.ProcessWhiteList.join(' ')}`"
            :stack="cfg.Behavior.IsWhiteList"
          >
            <template #control><Switch v-model="cfg.Behavior.IsWhiteList" size="sm" /></template>
            <StringList
              v-if="cfg.Behavior.IsWhiteList"
              v-model="cfg.Behavior.ProcessWhiteList"
              :placeholder="t('set.white.placeholder')"
              file-name="whitelist.json"
              :empty-text="t('set.white.empty')"
              io
            />
          </SettingRow>
          <SettingRow
            data-rule="url-whitelist"
            icon="shield"
            :label="t('set.urlWhite')"
            :description="t('set.urlWhite.d')"
            :keywords="`${t('set.urlWhite.kw')} ${cfg.Behavior.URLWhiteList.join(' ')}`"
            :stack="cfg.Behavior.IsURLWhiteList"
          >
            <template #control><Switch v-model="cfg.Behavior.IsURLWhiteList" size="sm" /></template>
            <StringList
              v-if="cfg.Behavior.IsURLWhiteList"
              v-model="cfg.Behavior.URLWhiteList"
              :placeholder="t('set.urlWhite.placeholder')"
              file-name="url-whitelist.json"
              :empty-text="t('set.urlWhite.empty')"
              urls
              io
            />
          </SettingRow>
        </SettingSection>

        <!-- 未分类整理 -->
        <SettingSection
          id="uncategorized"
          :active="isShown('uncategorized')"
          :accent="SECTION_ACCENT.uncategorized"
          :title="t('set.sec.uncategorized')"
          :description="t('set.desc.uncategorized')"
          :footer="t('set.foot.uncategorized')"
        >
          <UncategorizedManager @counts="uncCounts = $event" />
        </SettingSection>

        <!-- 提醒 -->
        <SettingSection
          id="reminders"
          :active="isShown('reminders')"
          :accent="SECTION_ACCENT.reminders"
          :title="t('set.sec.reminders')"
          :description="t('set.desc.reminders')"
          :footer="t('set.foot.reminders')"
        >
          <ReminderRules v-model="cfg.Reminders" :web-on="cfg.General.IsWebEnabled" />
        </SettingSection>

        <!-- 关联 -->
        <SettingSection
          id="links"
          :active="isShown('links')"
          :accent="SECTION_ACCENT.links"
          :title="t('set.sec.links')"
          :description="tn('set.desc.links', cfg.Links.length, { live: liveLinks })"
          :footer="t('set.foot.links')"
        >
          <LinkGroups v-model="cfg.Links" />
        </SettingSection>

        <!-- 数据 -->
        <SettingSection id="data" :active="isShown('data')" :accent="SECTION_ACCENT.data" :title="t('set.sec.data')" :description="t('set.desc.data')">
          <template #chart>
            <UsageHistory
              :months="usage.months.value"
              :loading="usage.loading.value"
              :recorded="usage.recorded.value"
              :first="usage.first.value"
              :totals="usage.totals.value"
              :ranges="ranges"
            />
          </template>
          <SettingRow icon="download" :label="t('set.export')" :keywords="t('set.export.kw')">
            <template #description>
              <span class="tnum">{{ expDays ? tn("set.export.d", expDays) : t("set.range.invalid") }}</span>
            </template>
            <template #control>
              <DateRange v-model:start="expStart" v-model:end="expEnd">
                <Button size="sm" variant="primary" icon="download" :loading="exporting" :disabled="expStart > expEnd" @click="exportData">{{ t("common.export") }}</Button>
              </DateRange>
            </template>
            <RangeBars v-if="expDays" :rows="expRows" :loading="usage.loading.value" />
          </SettingRow>
          <SettingRow
            icon="copy"
            :label="t('set.table')"
            :description="expDays ? t('set.table.d', { a: dateText('date.iso', expStart), b: dateText('date.iso', expEnd) }) : t('set.range.invalid')"
            :keywords="t('set.table.kw')"
          >
            <template #control>
              <Switch v-model="tableDaily" size="sm">{{ t("set.table.daily") }}</Switch>
              <Button size="sm" icon="copy" :loading="copyingTable" :disabled="!expDays" @click="copyTable">{{ t("common.copy") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="trash" tone="danger" :label="t('set.clear')" :keywords="t('set.clear.kw')">
            <template #description>
              <span class="tnum">{{ clearDays ? tn("set.clear.d", clearDays) : t("set.range.invalid") }}</span>
            </template>
            <template #control>
              <DateRange v-model:start="clearStart" v-model:end="clearEnd">
                <Button size="sm" variant="destructive" icon="trash" :loading="clearing" :disabled="clearStart > clearEnd" @click="clearData">{{ t("common.clear") }}</Button>
              </DateRange>
            </template>
            <RangeBars v-if="clearDays" :rows="clearRows" :loading="usage.loading.value" tone="danger" />
          </SettingRow>
          <SettingRow v-if="titles" icon="app" tone="danger" :label="t('set.clearTitles')" :description="t('set.clearTitles.d')" :keywords="t('set.titles.kw')">
            <template #control>
              <Button size="sm" variant="destructive" icon="trash" :loading="clearingTitles" @click="clearTitles">{{ t("common.clear") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="shield" :label="t('set.health')" :keywords="t('set.health.kw')">
            <template #description>
              <span class="tnum" :class="{ bad: healthBad }">{{ healthText }}</span>
              <span v-if="healthMeta" class="health-meta tnum">{{ healthMeta }}</span>
            </template>
            <template #control>
              <Button size="sm" icon="shield" :loading="healthBusy" :disabled="compacting" @click="checkHealth">{{ t("set.health.check") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="database" :label="t('set.compact')" :description="t('set.compact.d')" :keywords="t('set.compact.kw')">
            <template #description>
              <span v-if="compactResult" class="compact-result tnum">{{ compactResultText }}</span>
              <template v-else>{{ t("set.compact.d") }}</template>
            </template>
            <template #control>
              <Button
                size="sm"
                icon="database"
                :loading="compacting"
                :disabled="healthBusy || backingUp || !!state.backup?.running"
                @click="compactDatabase"
              >{{ t("set.compact.run") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="history" :label="t('set.backup')" :keywords="t('set.backup.kw')">
            <template #description>
              <span class="tnum" :class="{ bad: backupInfo.bad }">{{ backupInfo.text }}</span>
            </template>
            <template #control>
              <Button size="sm" :loading="backingUp || state.backup?.running" @click="backupNow">{{ t("set.backup.now") }}</Button>
              <Switch :model-value="cfg.Backup.IsEnabled" @update:model-value="setBackup" />
            </template>
          </SettingRow>
          <SettingRow v-if="cfg.Backup.Folder" icon="folder" :label="t('set.backup.to')" :keywords="t('set.backup.kw')">
            <template #description>
              <span class="mono path ellipsis" :title="cfg.Backup.Folder">{{ cfg.Backup.Folder }}</span>
            </template>
            <template #control>
              <div class="ext-actions">
                <Button size="sm" icon="folderopen" @click="openBackupFolder">{{ t("common.open") }}</Button>
                <Button size="sm" @click="pickBackupFolder">{{ t("set.backup.change") }}</Button>
              </div>
            </template>
          </SettingRow>
          <SettingRow
            v-if="cfg.Backup.IsEnabled"
            icon="calendar"
            :label="t('set.backup.often')"
            :description="tn('set.backup.often.d', cfg.Backup.KeepCount, { size: fileSize(state.backup?.lastBytes ?? state.backup?.dbBytes ?? 0) })"
            :keywords="t('set.backup.kw')"
          >
            <template #control>
              <Select v-model="cfg.Backup.EveryDays" :options="everyOptions" size="sm" :width="88" />
              <Select v-model="cfg.Backup.KeepCount" :options="keepOptions" size="sm" :width="96" />
            </template>
          </SettingRow>
          <SettingRow icon="upload" :label="t('legacy.title.manual')" :description="t('set.import.d')" :keywords="t('set.import.kw')">
            <template #control>
              <Button size="sm" icon="upload" @click="openLegacyImport">{{ t("set.import.button") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="layers" :label="t('set.cats')" :description="t('set.cats.d')" :keywords="t('set.cats.kw')">
            <template #control>
              <Button size="sm" :loading="catBusy === 'out'" :disabled="!hasCats || !!catBusy" @click="exportCats">{{ t("common.export") }}</Button>
              <Button size="sm" :loading="catBusy === 'in'" :disabled="!!catBusy" @click="importCats">{{ t("common.import") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="folder" :label="t('set.dir')" :keywords="`${t('set.dir.kw')} ${info?.dataDir ?? ''}`">
            <template #description>
              <span class="mono path ellipsis" :title="info?.dataDir">{{ info?.dataDir ?? "…" }}</span>
            </template>
            <template #control>
              <IconButton icon="copy" :title="t('set.dir.copy')" size="sm" :disabled="!info" @click="copyDir" />
              <Button size="sm" icon="folderopen" :disabled="!info" @click="openDir">{{ t("common.open") }}</Button>
            </template>
          </SettingRow>
          <template #footer>
            <CardTrend :text="dataTrend.text" :dir="dataTrend.dir" :sub="t('set.foot.data')" />
          </template>
        </SettingSection>

        <!-- 关于 -->
        <SettingSection id="about" :active="isShown('about')" :accent="SECTION_ACCENT.about" :title="t('set.sec.about')" :description="t('set.desc.about')" :footer="t('set.foot.about')">
          <SettingRow :keywords="t('set.about.kw')" class="about-row">
            <template #label>
              <span class="about">
                <LogoMark :size="40" />
                <span class="ab-t">
                  <span class="ab-n">KOKATai</span>
                  <span class="ab-d">{{ t("set.about.d") }}</span>
                  <span class="ab-v tnum">{{ t("set.about.version", { v: info?.version ?? "…" }) }} · Rust + Tauri</span>
                </span>
              </span>
            </template>
          </SettingRow>
          <SettingRow icon="refresh" :label="t('set.update')" :description="updateText" :keywords="t('set.update.kw')">
            <template #control>
              <Button v-if="state.update" size="sm" variant="primary" icon="external" @click="openUrl(state.update.url)">{{ t("set.update.download") }}</Button>
              <Button size="sm" :loading="checking" @click="checkUpdate">{{ t("set.update") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="clock" :label="t('set.updateOnStart')" :description="t('set.updateOnStart.d')" :keywords="t('set.updateOnStart.kw')">
            <template #control><Switch v-model="cfg.General.CheckUpdateOnStart" size="sm" /></template>
          </SettingRow>
          <SettingRow icon="code" :label="t('set.home')" description="github.com/Ri1035/KOKATai" :keywords="t('set.home.kw')" clickable external @click="openUrl('https://github.com/Ri1035/KOKATai')" />
          <SettingRow icon="message" :label="t('set.feedback')" :description="t('set.feedback.d')" :keywords="t('set.feedback.kw')" clickable external @click="openUrl('https://github.com/Ri1035/KOKATai/issues')" />
          <SettingRow icon="file" :label="t('set.log')" :description="t('set.log.d')" :keywords="t('set.log.kw')">
            <template #control>
              <Button size="sm" icon="folderopen" :disabled="!info" @click="openLogDir">{{ t("set.log.open") }}</Button>
            </template>
          </SettingRow>
          <SettingRow icon="copy" :label="t('set.diag')" :description="t('set.diag.d')" :keywords="t('set.diag.kw')">
            <template #description>
              <div v-if="savedDiagPath" class="saved-path">
                <span class="saved-label">{{ t("set.diag.savedTo") }}</span>
                <span class="mono path ellipsis" :title="savedDiagPath">{{ savedDiagPath }}</span>
              </div>
              <template v-else>{{ t("set.diag.d") }}</template>
            </template>
            <template #control>
              <div class="ext-actions">
                <Button size="sm" icon="copy" :disabled="copyingDiag || savingDiag" @click="copyDiagnostics">{{ t("set.diag.copy") }}</Button>
                <Button size="sm" icon="file" :loading="savingDiag" :disabled="copyingDiag" @click="saveDiagnostics">{{ t("set.diag.save") }}</Button>
              </div>
            </template>
          </SettingRow>
          <SettingRow icon="power" tone="danger" :label="t('set.quit')" :description="t('set.quit.d')" :keywords="t('set.quit.kw')">
            <template #control>
              <Button size="sm" variant="destructive" icon="power" @click="api.quit()">{{ t("set.quit.button") }}</Button>
            </template>
          </SettingRow>
        </SettingSection>
      </div>

      <!-- ============================== glance (wide) -->
      <div class="side">
        <SettingsGlance v-if="cfg" :cfg="cfg" :info="info" @go="go" />
        <div v-else class="sk-grp sk-side"><Skeleton :count="8" :height="10" /></div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* ---------------------------------------------------------------- top sliding bar */
.st-top {
  position: sticky;
  top: 0;
  z-index: 6;
  margin: -12px -18px 12px;
  padding: 10px 18px 8px;
  background: color-mix(in oklab, var(--background) 92%, transparent);
  backdrop-filter: blur(10px);
  border-bottom: 1px solid var(--border);
}
.st-bar {
  max-width: 1064px;
  margin: 0 auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}
.st-left {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}
.brand-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 30px;
  padding: 0 10px 0 6px;
  border: 1px solid var(--card-border, var(--border));
  border-radius: var(--radius-lg);
  background: var(--card);
  color: var(--foreground);
  transition: border-color var(--dur-1), background var(--dur-1);
}
.brand-pill:hover {
  border-color: color-mix(in oklab, var(--border) 50%, var(--muted-foreground));
}
.bp-n {
  font-size: 12.5px;
  font-weight: 650;
  letter-spacing: -0.015em;
}
.bp-s {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 11px;
  color: var(--muted-foreground);
  white-space: nowrap;
}
.save {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: var(--fs-sm);
  color: var(--subtle-foreground);
  transition: color var(--dur-2);
  white-space: nowrap;
}
.save.saving {
  color: var(--muted-foreground);
}
.save.saved {
  color: var(--success);
}
.spin {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--primary);
  animation: pulse 1.2s ease-in-out infinite;
}
@keyframes pulse {
  50% {
    opacity: 0.3;
  }
}

/* Sliding capsule nav matching TopBar.vue */
.st-capsule {
  flex: none;
  position: relative;
  display: inline-flex;
  align-items: center;
  gap: 0;
  height: 30px;
  padding: 2px;
  border-radius: var(--radius-lg);
  background: var(--muted);
  max-width: 100%;
  overflow-x: auto;
  scrollbar-width: none;
}
.st-ind {
  position: absolute;
  left: 0;
  top: 2px;
  bottom: 2px;
  z-index: 0;
  border-radius: var(--radius-md);
  background: var(--pill-bg);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06), 0 1px 3px rgba(0, 0, 0, 0.08);
  pointer-events: none;
}
html.dark .st-ind {
  background: color-mix(in oklab, var(--input) 30%, var(--background));
  box-shadow: inset 0 0 0 1px var(--input);
}
.st-ind.ready {
  transition: transform var(--dur-3) var(--ease-spring), width var(--dur-3) var(--ease-spring), opacity var(--dur-2) var(--ease-out);
}
.st-tab {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 26px;
  padding: 0 11px;
  border: 0;
  border-radius: var(--radius-md);
  background: transparent;
  font-size: var(--fs-base);
  font-weight: var(--fw-medium);
  line-height: 1;
  color: var(--muted-foreground);
  white-space: nowrap;
  cursor: pointer;
  transition: color var(--dur-1), opacity var(--dur-2);
}
.st-tab:hover,
.st-tab[data-active="true"] {
  color: var(--foreground);
}
.st-tab.off {
  opacity: 0.32;
}
.st-ic {
  flex: none;
}
.st-bdg {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-size: 10.5px;
  font-weight: 600;
}
.st-dot {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: currentColor;
}
.st-right {
  flex: none;
  display: flex;
  align-items: center;
}

/* ---------------------------------------------------------------- layout */
.layout {
  max-width: 1064px;
  margin: 0 auto;
  display: grid;
  grid-template-columns: minmax(0, 780px) 272px;
  justify-content: center;
  gap: 12px;
  align-items: start;
}
.col {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
  padding-bottom: 16px;
}
.side {
  position: sticky;
  top: 56px;
  min-width: 0;
}
.b-dot {
  flex: none;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--subtle-foreground);
}
.b-dot.tracking {
  background: var(--success);
}
.b-dot.away {
  background: var(--warning);
}
.b-dot.paused {
  background: var(--negative);
}
.b-dot.error {
  background: var(--destructive);
}

/* ---------------------------------------------------------------- rows */
.stt {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}
.stt.ok {
  color: var(--muted-foreground);
}
.stt.ok .sd {
  background: var(--success);
}
.tnum.bad {
  color: var(--destructive);
}
.stt.bad {
  color: var(--destructive);
}
.sd {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: currentColor;
}
.sd.idle {
  background: var(--subtle-foreground);
}
.stt.muted {
  color: var(--muted-foreground);
}
.font-in {
  width: 132px;
}
/* inline text link inside a row description */
.lnk {
  padding: 0;
  border: 0;
  background: none;
  font: inherit;
  color: var(--primary);
  cursor: pointer;
}
.lnk:hover {
  text-decoration: underline;
}
.path {
  display: block;
  max-width: 380px;
  font-size: 11px;
  color: var(--muted-foreground);
  user-select: text;
}
.health-meta {
  display: block;
  margin-top: 2px;
  font-size: 10.5px;
  color: var(--muted-foreground);
}
.compact-result {
  display: block;
}
.saved-path {
  min-width: 0;
  max-width: 100%;
}
.saved-path .path {
  max-width: 100%;
}
.saved-label {
  display: block;
  font-size: 11px;
  color: var(--muted-foreground);
}
.about-row :deep(.main) {
  padding: 10px 0;
}
.about {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}
.ab-t {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.ab-n {
  font-size: 16px;
  font-weight: 700;
  line-height: 22px;
  letter-spacing: -0.01em;
}
.ab-d {
  font-size: 11px;
  color: var(--muted-foreground);
}
.ab-v {
  margin-top: 1px;
  font-size: 11px;
  color: var(--muted-foreground);
}

/* ---------------------------------------------------------------- skeleton */
.sk-g {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-left: 12px;
}
.sk-grp {
  margin-left: -12px;
  border: 1px solid var(--card-border, var(--border));
  border-radius: var(--card-radius);
  background: var(--card);
  padding: 0 14px;
}
.sk-side {
  margin-left: 0;
  padding: 10px 12px;
}
.sk-row {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 36px;
  border-bottom: 1px solid var(--border);
}
.sk-row:last-child {
  border-bottom: 0;
}
.sk-l {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.ext-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.ext-browsers {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.ext-b {
  display: flex;
  align-items: center;
  gap: 7px;
  min-height: 24px;
  padding: 2px 6px;
  border-radius: var(--radius-sm);
  font-size: var(--fs-base);
  line-height: var(--lh-snug);
  color: var(--foreground);
}
.ext-b-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  flex: none;
  background: var(--muted-foreground);
}
.ext-b.connected .ext-b-dot {
  background: var(--success);
}
.ext-b.notInstalled .ext-b-dot {
  background: transparent;
  border: 1.5px solid var(--subtle-foreground);
  box-sizing: border-box;
}
.ext-b.notInstalled .ext-b-name {
  color: var(--muted-foreground);
  font-weight: 400;
}
.ext-b-name {
  font-weight: var(--fw-medium);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.ext-b-ver {
  font-size: var(--fs-xs);
  color: var(--muted-foreground);
  flex: none;
}
.ext-b-state {
  margin-left: auto;
  font-size: var(--fs-sm);
  color: var(--muted-foreground);
  white-space: nowrap;
}
.ext-b.connected .ext-b-state {
  color: var(--success);
  font-weight: var(--fw-medium);
}
.ext-b.notInstalled .ext-b-state {
  color: var(--subtle-foreground);
}
.ext-b-seen {
  font-size: var(--fs-xs);
  color: var(--subtle-foreground);
  white-space: nowrap;
}

/* ---------------------------------------------------------------- responsive */
@media (max-width: 1179px) {
  .layout {
    max-width: 820px;
    grid-template-columns: minmax(0, 1fr);
  }
  .side {
    display: none;
  }
}
@media (max-width: 980px) {
  .bp-s,
  .save {
    display: none;
  }
  .st-tab {
    padding: 0 9px;
  }
}
@media (max-width: 899px) {
  .st-top {
    margin: -10px -12px 10px;
    padding: 8px 12px;
  }
  .brand-pill {
    display: none;
  }
  html:not(:lang(zh)) .st-ic {
    display: none;
  }
}
</style>
