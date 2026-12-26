<script setup lang="ts">
// Centered in-page time breakdown modal: displays Active / Still (within Total window-open time)
// and off-screen system states (Locked / Sleep / Shutdown) without opening a second OS window.
import { computed, ref, watch } from "vue";
import { t as tx } from "../../i18n";
import { api, type TimeBreakdown } from "../../lib/api";
import { durShort } from "../../lib/charts";
import { fail, state } from "../../lib/store";
import Icon from "../Icon.vue";
import { Dialog, Skeleton } from "../ui";

const props = defineProps<{
  title: string;
  start: string;
  end: string;
}>();
const open = defineModel<boolean>("open", { default: false });

const data = ref<TimeBreakdown | null>(null);
const loading = ref(false);
let seq = 0;

async function load() {
  if (!open.value || !props.start || !props.end) return;
  const my = ++seq;
  loading.value = true;
  try {
    const res = await api.timeBreakdown(props.start, props.end);
    if (my === seq) data.value = res;
  } catch (e) {
    if (my === seq) fail(e);
  } finally {
    if (my === seq) loading.value = false;
  }
}

watch([open, () => props.start, () => props.end], ([isOpen]) => {
  if (isOpen) void load();
});

const awayMin = computed(() => state.config?.Behavior.AwayMinutes ?? 30);
const mediaKeeps = computed(() => state.config?.Behavior.MediaKeepsActive ?? true);
const sleepWatch = computed(() => state.config?.Behavior.IsSleepWatch ?? true);

const screenTotal = computed(() => data.value?.totalSeconds ?? 0);
const offTotal = computed(() => {
  const d = data.value;
  return d ? d.lockedSeconds + d.sleepSeconds + d.offSeconds : 0;
});
const grandTotal = computed(() => screenTotal.value + offTotal.value);

const pct = (part: number, whole: number): number => (whole > 0 ? Math.round((part / whole) * 100) : 0);

interface BarSeg {
  key: string;
  label: string;
  secs: number;
  color: string;
  pct: number;
}

const segments = computed<BarSeg[]>(() => {
  const d = data.value;
  if (!d) return [];
  const all: Omit<BarSeg, "pct">[] = [
    { key: "active", label: tx("tb.active"), secs: d.activeSeconds, color: "var(--chart-1)" },
    { key: "still", label: tx("tb.still"), secs: d.stillSeconds, color: "var(--chart-3)" },
    { key: "locked", label: tx("tb.locked"), secs: d.lockedSeconds, color: "var(--chart-7)" },
    { key: "sleep", label: tx("tb.sleep"), secs: d.sleepSeconds, color: "var(--chart-6)" },
    { key: "off", label: tx("tb.off"), secs: d.offSeconds, color: "var(--chart-uncategorized)" },
  ];
  const sum = Math.max(1, grandTotal.value);
  return all.filter((s) => s.secs > 0).map((s) => ({ ...s, pct: (s.secs / sum) * 100 }));
});

const fmt = (s: number) => (s <= 0 ? "0m" : durShort(s));
</script>

<template>
  <Dialog
    v-model:open="open"
    :title="tx('tb.title')"
    :description="title"
    :width="472"
  >
    <div v-if="loading && !data" class="tb-sk">
      <Skeleton height="14" :radius="7" />
      <Skeleton height="74" :radius="8" />
      <Skeleton height="68" :radius="8" />
    </div>

    <div v-else-if="data" class="tb">
      <!-- Full-period stacked composition bar -->
      <div class="tb-bar-wrap">
        <div class="tb-bar" role="img" :aria-label="tx('tb.title')">
          <div
            v-for="s in segments"
            :key="s.key"
            class="tb-seg"
            :style="{ width: `${Math.max(s.pct, 1.5)}%`, background: s.color }"
            :title="`${s.label}: ${fmt(s.secs)} (${Math.round(s.pct)}%)`"
          />
          <div v-if="!segments.length" class="tb-seg empty" />
        </div>
        <div class="tb-legend">
          <span class="lg"><i style="background: var(--chart-1)" />{{ tx("tb.active") }}</span>
          <span class="lg"><i style="background: var(--chart-3)" />{{ tx("tb.still") }}</span>
          <span class="lg"><i style="background: var(--chart-7)" />{{ tx("tb.locked") }}</span>
          <span class="lg"><i style="background: var(--chart-6)" />{{ tx("tb.sleep") }}</span>
          <span class="lg"><i style="background: var(--chart-uncategorized)" />{{ tx("tb.off") }}</span>
        </div>
      </div>

      <!-- Screen window-open time (Total = Active + Still) -->
      <section class="tb-group">
        <div class="tb-gh">
          <span class="tb-gt">{{ tx("tb.screen") }}</span>
          <span class="tb-gv tnum">{{ fmt(screenTotal) }}</span>
        </div>
        <div class="tb-pair">
          <div class="tb-tile">
            <div class="tl-h">
              <span class="dot" style="background: var(--chart-1)" />
              <span class="tl-l">{{ tx("tb.active") }}</span>
              <span class="tl-p tnum">{{ pct(data.activeSeconds, screenTotal) }}%</span>
            </div>
            <div class="tl-v tnum">{{ fmt(data.activeSeconds) }}</div>
            <div class="tl-d">{{ tx("tb.active.d") }}</div>
          </div>
          <div class="tb-tile">
            <div class="tl-h">
              <span class="dot" style="background: var(--chart-3)" />
              <span class="tl-l">{{ tx("tb.still") }}</span>
              <span class="tl-p tnum">{{ pct(data.stillSeconds, screenTotal) }}%</span>
            </div>
            <div class="tl-v tnum">{{ fmt(data.stillSeconds) }}</div>
            <div class="tl-d">
              {{
                sleepWatch
                  ? tx(mediaKeeps ? "tb.still.dMedia" : "tb.still.d", { n: awayMin })
                  : tx("tb.still.off")
              }}
            </div>
          </div>
        </div>
      </section>

      <!-- Off-screen states (Locked / Sleep / Off) -->
      <section class="tb-group">
        <div class="tb-gh">
          <span class="tb-gt">{{ tx("tb.offscreen") }}</span>
          <span class="tb-gv tnum">{{ fmt(offTotal) }}</span>
        </div>
        <div class="tb-tri">
          <div class="tb-mini">
            <div class="tm-h">
              <Icon name="lock" :size="12" style="color: var(--chart-7)" />
              <span>{{ tx("tb.locked") }}</span>
            </div>
            <div class="tm-v tnum">{{ fmt(data.lockedSeconds) }}</div>
          </div>
          <div class="tb-mini">
            <div class="tm-h">
              <Icon name="moon" :size="12" style="color: var(--chart-6)" />
              <span>{{ tx("tb.sleep") }}</span>
            </div>
            <div class="tm-v tnum">{{ fmt(data.sleepSeconds) }}</div>
          </div>
          <div class="tb-mini">
            <div class="tm-h">
              <Icon name="power" :size="12" style="color: var(--muted-foreground)" />
              <span>{{ tx("tb.off") }}</span>
            </div>
            <div class="tm-v tnum">{{ fmt(data.offSeconds) }}</div>
          </div>
        </div>
      </section>

      <p class="tb-note">{{ tx("tb.note") }}</p>
    </div>
  </Dialog>
</template>

<style scoped>
.tb-sk {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.tb {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.tb-bar-wrap {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.tb-bar {
  height: 12px;
  border-radius: 999px;
  background: var(--muted);
  display: flex;
  overflow: hidden;
  gap: 1.5px;
}
.tb-seg {
  height: 100%;
  min-width: 3px;
  transition: width var(--dur-2) var(--ease-out);
}
.tb-seg.empty {
  width: 100%;
  background: var(--muted);
}
.tb-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 12px;
  font-size: 11px;
  color: var(--muted-foreground);
}
.lg {
  display: inline-flex;
  align-items: center;
  gap: 5px;
}
.lg i {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  flex: none;
}
.tb-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.tb-gh {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
}
.tb-gt {
  font-size: 12px;
  font-weight: 600;
  color: var(--foreground);
}
.tb-gv {
  font-size: 13px;
  font-weight: 700;
  color: var(--foreground);
}
.tb-pair {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}
.tb-tile {
  padding: 10px 12px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border);
  background: var(--card);
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.tl-h {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11.5px;
  color: var(--muted-foreground);
}
.dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  flex: none;
}
.tl-l {
  font-weight: 500;
  color: var(--foreground);
}
.tl-p {
  margin-left: auto;
  font-size: 11px;
  color: var(--muted-foreground);
}
.tl-v {
  font-size: 18px;
  font-weight: 700;
  line-height: 24px;
  color: var(--foreground);
}
.tl-d {
  font-size: 10.5px;
  line-height: 14px;
  color: var(--muted-foreground);
}
.tb-tri {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}
.tb-mini {
  padding: 9px 10px;
  border-radius: var(--radius-md);
  border: 1px solid var(--border);
  background: var(--card);
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.tm-h {
  display: flex;
  align-items: center;
  gap: 5px;
  font-size: 11px;
  color: var(--muted-foreground);
}
.tm-v {
  font-size: 15px;
  font-weight: 600;
  color: var(--foreground);
}
.tb-note {
  margin: 0;
  font-size: 11px;
  line-height: 16px;
  color: var(--subtle-foreground);
}
</style>
