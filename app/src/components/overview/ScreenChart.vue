<script setup lang="ts">
// A 屏幕时间 area (design/13 §8.3 A), drawn as a small native SVG instead of loading ECharts:
// linear segments (no smoothing, so nothing overshoots), fixed left gutter so the HTML strip under the plot lines up
// with the hour bands.
//   hourly: apps per clock hour (y fixed 0–60m), web drawn INSIDE the apps area (subset, never stacked), the previous
//           day as a thin dashed muted line, and under the hour axis a row of each hour's leading app ICON (identity
//           comes from the icon, never a colour key): consecutive hours with the same leader merge into one run = one
//           icon centred over a thin line in the app's icon colour. Narrow plots (cells < 14px) drop the icon on
//           1-hour runs (the line stays); hovering a run shows that hour's top apps, clicking opens the hour.
//   daily:  totals per day (no-record days are gaps), the previous equal range dashed, faint weekend bands, and the
//           average as a short tick on the y axis only (no line across the plot).
import { computed, ref } from "vue";
import { t as tx } from "../../i18n";
import ChartCallout from "../charts/ChartCallout.vue";
import Icon from "../Icon.vue";
import AppIcon from "../AppIcon.vue";
import { useSize } from "./useSize";
import {
  GRID_DASH,
  alpha,
  areaFill,
  cssColor,
  durAxis,
  durShort,
  hideTip,
  hourRange,
  showTip,
  sparseInterval,
  tip,
  tipRow,
  tipTitle,
  tokens,
  type CalloutContent,
  type CalloutFn,
} from "../../lib/charts";

/** the leading app of one clock hour (hourly strip) */
export interface StripApp {
  id: number;
  name: string;
  /** icon file ("" = letter avatar) */
  icon: string;
  color: string;
  seconds: number;
}

const props = withDefaults(
  defineProps<{
    kind: "hour" | "day";
    labels: string[];
    /** primary values (seconds); null = gap / future */
    apps: (number | null)[];
    /** web seconds (hourly only); hidden when all 0 */
    web?: (number | null)[];
    /** previous day / range (dashed) */
    prev?: (number | null)[];
    /** daily: average tick on the y axis (seconds) */
    avg?: number;
    /** daily: indices to shade (weekends) */
    shade?: number[];
    /** hourly: leading app per hour (null = none) */
    strip?: (StripApp | null)[];
    /** hourly: tooltip HTML of hour h (its top apps); default = the leading app only */
    stripTip?: (hour: number) => string | null;
    callout?: CalloutFn;
    height: number;
    emptyText?: string;
  }>(),
  { web: () => [], prev: () => [], avg: 0, shade: () => [], strip: () => [] },
);
const emit = defineEmits<{ pick: [index: number] }>();

const LEFT = 32;
const RIGHT = 6;
/** icon row height under the hour labels (icon + 2px gap + 1.5px line) */
const STRIP_H = 18;
const hourly = computed(() => props.kind === "hour");
const showStrip = computed(() => hourly.value && props.strip.some(Boolean));
const root = ref<HTMLElement>();
const { w: boxW } = useSize(root);
const cellW = computed(() => (boxW.value - LEFT - RIGHT) / 24);
const iconSize = computed(() => (cellW.value >= 18 ? 14 : 12));
/** consecutive hours with the same leading app → one run */
const stripRuns = computed(() => {
  const out: { start: number; end: number; app: StripApp; icon: boolean }[] = [];
  props.strip.forEach((a, h) => {
    if (!a) return;
    const last = out[out.length - 1];
    if (last && last.end === h - 1 && last.app.id === a.id) last.end = h;
    else out.push({ start: h, end: h, app: a, icon: true });
  });
  for (const r of out) r.icon = r.end > r.start || cellW.value >= 14;
  return out;
});
function runHour(ev: MouseEvent, r: { start: number; end: number }) {
  const el = ev.currentTarget as HTMLElement;
  const rect = el.getBoundingClientRect();
  const span = r.end - r.start + 1;
  return r.start + Math.max(0, Math.min(span - 1, Math.floor(((ev.clientX - rect.left) / Math.max(1, rect.width)) * span)));
}
function onRun(ev: MouseEvent, r: { start: number; end: number }) {
  const h = runHour(ev, r);
  const a = props.strip[h];
  const html = props.stripTip?.(h) ?? (a ? tip(tipTitle(hourRange(h)), tipRow(null, a.name, durShort(a.seconds), { icon: a.icon })) : null);
  if (html) showTip(ev, html);
  else hideTip();
}
function onRunClick(ev: MouseEvent, r: { start: number; end: number }) {
  hideTip();
  emit("pick", runHour(ev, r));
}
const empty = computed(() => !props.apps.some((v) => (v ?? 0) > 0) && !props.prev.some((v) => (v ?? 0) > 0));
const hasWeb = computed(() => props.web.some((v) => (v ?? 0) > 0));
const n = computed(() => Math.max(1, props.labels.length));

function runs(idx: number[]): [number, number][] {
  const s = [...new Set(idx)].filter((i) => i >= 0 && i < n.value).sort((a, b) => a - b);
  const out: [number, number][] = [];
  for (const i of s) {
    const last = out[out.length - 1];
    if (last && i === last[1] + 1) last[1] = i;
    else out.push([i, i]);
  }
  return out;
}

const scale = computed(() => {
  if (hourly.value) return { max: 3600, interval: 1800, label: (v: number) => (v ? `${v / 60}m` : "0") };
  const peak = Math.max(60, ...props.apps.map((v) => v ?? 0), ...props.prev.map((v) => v ?? 0));
  const ax = durAxis(peak);
  return { max: ax.max, interval: ax.interval, label: ax.axisLabel.formatter };
});
type Geo = {
  width: number;
  left: number;
  right: number;
  plotW: number;
  top: number;
  bottom: number;
  plotH: number;
  max: number;
  ticks: { v: number; y: number; label: string }[];
  yAt: (v: number) => number;
};
const geom = computed<Geo>(() => {
  const width = Math.max(1, boxW.value);
  const left = LEFT;
  const right = Math.max(LEFT + 1, width - RIGHT);
  const plotW = Math.max(1, right - left);
  const top = 6;
  const bottom = Math.max(top + 10, props.height - (showStrip.value ? 20 + STRIP_H : 18));
  const plotH = Math.max(1, bottom - top);
  const { max, interval, label } = scale.value;
  const yAt = (v: number) => bottom - (Math.min(max, Math.max(0, v)) / max) * plotH;
  const ticks: { v: number; y: number; label: string }[] = [];
  for (let v = 0; v <= max + 1e-6; v += interval) ticks.push({ v, y: yAt(v), label: label(v) });
  return { width, left, right, plotW, top, bottom, plotH, max, ticks, yAt };
});
function xAt(i: number): number {
  const g = geom.value;
  if (hourly.value) return g.left + ((i + 0.5) / n.value) * g.plotW;
  return n.value === 1 ? g.left + g.plotW / 2 : g.left + (i / (n.value - 1)) * g.plotW;
}

const paths = computed(() => {
  const g = geom.value;
  const yAt = g.yAt;
  const f = (v: number) => +v.toFixed(1);
  const line = (vals: (number | null | undefined)[]) => {
    let d = "";
    let pen = false;
    vals.forEach((v, i) => {
      if (v == null || i >= n.value) {
        pen = false;
        return;
      }
      const p = `${f(xAt(i))} ${f(yAt(v))}`;
      d += pen ? ` L${p}` : ` M${p}`;
      pen = true;
    });
    return d ? d.slice(1) : "";
  };
  const area = (vals: (number | null | undefined)[]) => {
    let d = "";
    let run: { x: number; y: number }[] = [];
    const flush = () => {
      if (run.length > 1)
        d += ` M${f(run[0].x)} ${f(g.bottom)} L${run.map((p) => `${f(p.x)} ${f(p.y)}`).join(" L")} L${f(run[run.length - 1].x)} ${f(g.bottom)} Z`;
      run = [];
    };
    vals.forEach((v, i) => {
      if (v == null || i >= n.value) flush();
      else run.push({ x: xAt(i), y: yAt(v) });
    });
    flush();
    return d;
  };
  // Isolated single points (n === 1 or surrounded by gaps): SVG line `M x y` without `L` draws nothing,
  // so expose them as explicit visible markers (and a subtle bar when n === 1).
  const isolated = (vals: (number | null | undefined)[]) => {
    const out: { i: number; x: number; y: number; v: number }[] = [];
    for (let i = 0; i < n.value; i++) {
      const v = vals[i];
      if (v == null || v <= 0) continue;
      const hasPrev = i > 0 && vals[i - 1] != null;
      const hasNext = i + 1 < n.value && vals[i + 1] != null;
      if (!hasPrev && !hasNext) out.push({ i, x: xAt(i), y: yAt(v), v });
    }
    return out;
  };
  return {
    apps: line(props.apps),
    appsArea: area(props.apps),
    appsSingle: isolated(props.apps),
    web: hasWeb.value ? line(props.web) : "",
    webArea: hasWeb.value ? area(props.web) : "",
    prev: props.prev.some((v) => (v ?? 0) > 0) ? line(props.prev) : "",
    prevSingle: isolated(props.prev),
  };
});
const shadeBands = computed(() => {
  if (hourly.value || n.value < 2) return [];
  const out: { x: number; w: number; key: string }[] = [];
  for (const [ra, rb] of runs(props.shade)) {
    let a = ra;
    let b = rb;
    if (a === b) {
      if (a > 0) a -= 1;
      else b = Math.min(n.value - 1, a + 1);
    }
    const x1 = a === 0 ? geom.value.left : (xAt(a - 1) + xAt(a)) / 2;
    const x2 = b >= n.value - 1 ? geom.value.right : (xAt(b) + xAt(b + 1)) / 2;
    if (x2 > x1) out.push({ x: x1, w: x2 - x1, key: `${a}-${b}` });
  }
  return out;
});
const xLabels = computed(() => {
  const mode = sparseInterval(n.value, hourly.value ? "hour" : "auto", 6);
  const out: { i: number; x: number; label: string }[] = [];
  props.labels.forEach((label, i) => {
    const show = typeof mode === "function" ? mode(i) : i % (mode + 1) === 0;
    if (show) out.push({ i, x: xAt(i), label });
  });
  return out;
});
const gid = `sc${Math.random().toString(36).slice(2, 8)}`;
const colors = computed(() => {
  const t = tokens();
  const c1 = cssColor("var(--chart-1)");
  const c2 = cssColor("var(--chart-2)");
  const dark = typeof document !== "undefined" && document.documentElement.classList.contains("dark");
  return {
    c1,
    c2,
    card: t.card,
    grid: t.grid,
    muted: t.muted,
    shade: alpha(t.fg, dark ? 0.05 : 0.035),
    area1: areaFill(c1, dark ? 0.28 : 0.22),
    area1Top: dark ? 0.28 : 0.22,
    area1Bot: dark ? 0.03 : 0.02,
    area2Top: dark ? 0.30 : 0.24,
    area2Bot: dark ? 0.04 : 0.03,
    web: alpha(c2, 0.9),
    prev: alpha(t.avg, 0.85),
  };
});
const dash = GRID_DASH.join(" ");
const avgY = computed(() => geom.value.yAt(props.avg));

const svg = ref<SVGSVGElement>();
const hoverIdx = ref<number | null>(null);
const activeIdx = computed(() => hoverIdx.value);
const calloutContent = computed<CalloutContent | null>(() => (props.callout && activeIdx.value != null ? props.callout(activeIdx.value) : null));
const calloutPos = computed(() => {
  const i = activeIdx.value;
  if (i == null || !calloutContent.value) return null;
  const g = geom.value;
  return { x: xAt(i), top: g.top, bottom: g.bottom, width: g.width };
});
const activePoint = computed(() => {
  const i = activeIdx.value;
  if (i == null || i >= n.value) return null;
  const v = props.apps[i];
  if (v == null) return null;
  return { x: xAt(i), y: geom.value.yAt(v) };
});

function idxFromEvent(ev: MouseEvent): number | null {
  const el = svg.value;
  if (!el) return null;
  const rect = el.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return null;
  const g = geom.value;
  const x = ((ev.clientX - rect.left) / rect.width) * g.width;
  const y = ((ev.clientY - rect.top) / rect.height) * props.height;
  if (x < g.left || x > g.right || y < g.top || y > g.bottom) return null;
  const count = props.labels.length;
  if (count <= 0) return null;
  if (hourly.value) {
    const i = Math.floor(((x - g.left) / g.plotW) * count);
    return Math.max(0, Math.min(count - 1, i));
  }
  if (count === 1) return 0;
  const i = Math.round(((x - g.left) / g.plotW) * (count - 1));
  return Math.max(0, Math.min(count - 1, i));
}
function onMove(ev: PointerEvent) {
  hoverIdx.value = idxFromEvent(ev);
}
function onLeave() {
  hoverIdx.value = null;
}
function onClick(ev: MouseEvent) {
  const i = idxFromEvent(ev);
  if (i == null) return;
  hideTip();
  hoverIdx.value = null;
  emit("pick", i);
}
</script>

<template>
  <div ref="root" class="sc" :style="{ height: height + 'px' }" @contextmenu.prevent>
    <template v-if="!empty">
      <svg
        v-if="boxW > 0"
        ref="svg"
        class="sc-svg"
        :width="geom.width"
        :height="height"
        role="img"
        :aria-label="tx('ov.screen.title')"
        @pointermove="onMove"
        @pointerleave="onLeave"
        @click="onClick"
      >
        <defs>
          <linearGradient :id="gid + 'a'" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" :stop-color="colors.c1" :stop-opacity="colors.area1Top" />
            <stop offset="100%" :stop-color="colors.c1" :stop-opacity="colors.area1Bot" />
          </linearGradient>
          <linearGradient :id="gid + 'w'" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" :stop-color="colors.c2" :stop-opacity="colors.area2Top" />
            <stop offset="100%" :stop-color="colors.c2" :stop-opacity="colors.area2Bot" />
          </linearGradient>
        </defs>
        <rect
          v-for="b in shadeBands"
          :key="b.key"
          :x="b.x"
          :y="geom.top"
          :width="b.w"
          :height="geom.bottom - geom.top"
          :fill="colors.shade"
        />
        <g v-for="t in geom.ticks" :key="t.v">
          <line :x1="geom.left" :x2="geom.right" :y1="t.y" :y2="t.y" :stroke="colors.grid" stroke-opacity="0.7" stroke-width="1" :stroke-dasharray="dash" />
          <text :x="geom.left - 6" :y="t.y" text-anchor="end" dominant-baseline="middle" class="sc-tick">{{ t.label }}</text>
        </g>
        <line
          v-if="!hourly && avg > 0"
          :x1="geom.left"
          :x2="geom.left + 6"
          :y1="avgY"
          :y2="avgY"
          :stroke="colors.muted"
          stroke-width="2"
        />
        <path v-if="paths.prev" :d="paths.prev" fill="none" :stroke="colors.prev" stroke-width="1.25" :stroke-dasharray="dash" stroke-linecap="round" stroke-linejoin="round" />
        <circle v-for="p in paths.prevSingle" :key="'ps' + p.i" :cx="p.x" :cy="p.y" r="2.5" :fill="colors.prev" />
        <path v-if="paths.appsArea" :d="paths.appsArea" :fill="`url(#${gid}a)`" />
        <rect
          v-if="!hourly && n === 1 && paths.appsSingle.length === 1"
          :x="paths.appsSingle[0].x - 16"
          :y="paths.appsSingle[0].y"
          width="32"
          :height="Math.max(2, geom.bottom - paths.appsSingle[0].y)"
          rx="4"
          :fill="`url(#${gid}a)`"
        />
        <path v-if="paths.apps" :d="paths.apps" fill="none" :stroke="colors.c1" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        <circle v-for="p in paths.appsSingle" :key="'as' + p.i" :cx="p.x" :cy="p.y" r="3.5" :fill="colors.c1" :stroke="colors.card" stroke-width="1.5" />
        <template v-if="hourly && hasWeb">
          <path v-if="paths.webArea" :d="paths.webArea" :fill="`url(#${gid}w)`" />
          <path v-if="paths.web" :d="paths.web" fill="none" :stroke="colors.web" stroke-width="1.15" stroke-linecap="round" stroke-linejoin="round" />
        </template>
        <circle v-if="activePoint" :cx="activePoint.x" :cy="activePoint.y" r="4" :fill="colors.c1" :stroke="colors.card" stroke-width="2" />
        <text v-for="l in xLabels" :key="l.i" :x="l.x" :y="geom.bottom + 14" text-anchor="middle" class="sc-tick">{{ l.label }}</text>
      </svg>
      <ChartCallout
        v-if="callout && calloutPos && calloutContent"
        :x="calloutPos.x"
        :top="calloutPos.top"
        :bottom="calloutPos.bottom"
        :width="calloutPos.width"
        :content="calloutContent"
      />
    </template>
    <div v-else class="sc-empty">
      <Icon v-if="height >= 72" name="chart" :size="16" class="sc-empty-ic" />
      <span>{{ emptyText ?? tx('common.noRecords') }}</span>
    </div>
    <div v-if="showStrip && cellW > 0" class="strip" :style="{ left: LEFT + 'px', right: RIGHT + 'px', height: STRIP_H + 'px' }" @mouseleave="hideTip">
      <div
        v-for="r in stripRuns"
        :key="r.start"
        class="run"
        :style="{ gridColumn: `${r.start + 1} / ${r.end + 2}`, '--c': r.app.color }"
        :aria-label="`${hourRange(r.start, r.end + 1)} ${r.app.name}`"
        @mousemove="onRun($event, r)"
        @click="onRunClick($event, r)"
      >
        <AppIcon v-if="r.icon" :file="r.app.icon || undefined" :name="r.app.name" :size="iconSize" :radius="3" />
        <i class="br" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.sc {
  position: relative;
  width: 100%;
}
.sc-svg {
  position: absolute;
  inset: 0;
  display: block;
  overflow: visible;
  user-select: none;
}
.sc-tick {
  font-size: 10px;
  line-height: 10px;
  fill: var(--muted-foreground);
  font-variant-numeric: tabular-nums;
  font-family: var(--font-sans, inherit);
}
.sc-empty {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 0 8px;
  font-size: var(--fs-base);
  line-height: var(--lh-snug);
  text-align: center;
  color: var(--muted-foreground);
}
.sc-empty-ic {
  color: var(--subtle-foreground);
}
.strip {
  position: absolute;
  bottom: 0;
  display: grid;
  grid-template-columns: repeat(24, minmax(0, 1fr));
  border-top: 1px solid color-mix(in oklab, var(--border) 60%, transparent);
  padding-top: 2px;
}
.run {
  position: relative;
  min-width: 0;
  display: flex;
  justify-content: center;
  align-items: flex-start;
  border-radius: 3px;
  cursor: pointer;
}
.run:hover {
  background: color-mix(in oklab, var(--muted) 60%, transparent);
}
.br {
  position: absolute;
  left: 2px;
  right: 2px;
  bottom: 0;
  height: 1.5px;
  border-radius: 1px;
  background: var(--c);
  opacity: 0.85;
}
</style>
