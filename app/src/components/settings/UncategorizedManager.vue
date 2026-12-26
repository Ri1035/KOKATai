<script setup lang="ts">
// Settings › 未分类: relocated from the Categories page so uncategorized triage never occupies space when empty.
import { computed, onMounted, ref, watch } from "vue";
import { t as tx, tn } from "../../i18n";
import { api, type App, type CatalogKind, type WebSite } from "../../lib/api";
import { displayName, siteName } from "../../lib/actions";
import { durShort } from "../../lib/charts";
import { normText } from "../../lib/catalog";
import { catInfos, moveTo, undoMove } from "../../lib/categories";
import { runStarterCategories } from "../../lib/starterCategories";
import { fail, loadCategories, state, toast, toastUndo } from "../../lib/store";
import AppIcon from "../AppIcon.vue";
import { Button, Checkbox, EmptyState, SearchInput, Segmented, Select, Skeleton, type SelectOption } from "../ui";

const emit = defineEmits<{ counts: [p: { app: number; site: number }] }>();

const kind = ref<CatalogKind>("app");
const q = ref("");
const loading = ref(false);
const apps = ref<App[]>([]);
const sites = ref<WebSite[]>([]);
const selected = ref<Set<number>>(new Set());
const batchCat = ref<number | null>(null);
const moving = ref(false);

const knownAppCats = computed(() => new Set(state.categories.map((c) => c.id)));
const knownSiteCats = computed(() => new Set(state.webCategories.map((c) => c.id)));

const uncApps = computed(() =>
  apps.value
    .filter((a) => !knownAppCats.value.has(a.categoryId))
    .sort((a, b) => b.totalTime - a.totalTime || a.id - b.id),
);
const uncSites = computed(() =>
  sites.value
    .filter((s) => !knownSiteCats.value.has(s.categoryId))
    .sort((a, b) => b.duration - a.duration || a.id - b.id),
);

watch(
  [uncApps, uncSites],
  ([a, s]) => emit("counts", { app: a.length, site: s.length }),
  { immediate: true },
);

async function load() {
  loading.value = true;
  try {
    if (!state.categories.length && !state.webCategories.length) await loadCategories();
    const [a, s] = await Promise.all([api.allApps(), api.allSites()]);
    apps.value = a;
    sites.value = s;
  } catch (e) {
    fail(e);
  } finally {
    loading.value = false;
  }
}

onMounted(() => void load());
watch(() => state.tick, () => void load());
watch(kind, () => {
  selected.value = new Set();
  batchCat.value = null;
});

const kindOpts = computed(() => [
  { value: "app", label: tx("common.apps"), count: uncApps.value.length },
  { value: "site", label: tx("common.sites"), count: uncSites.value.length },
]);
const kindModel = computed({
  get: () => kind.value,
  set: (v: string) => (kind.value = v === "site" ? "site" : "app"),
});

interface Row {
  id: number;
  name: string;
  sub: string;
  icon: string;
  secs: number;
}

const rows = computed<Row[]>(() => {
  const kw = normText(q.value);
  const src: Row[] =
    kind.value === "app"
      ? uncApps.value.map((a) => ({ id: a.id, name: displayName(a), sub: a.name, icon: a.iconFile, secs: a.totalTime }))
      : uncSites.value.map((s) => ({ id: s.id, name: siteName(s), sub: s.domain, icon: s.iconFile, secs: s.duration }));
  if (!kw) return src;
  return src.filter((r) => normText(r.name).includes(kw) || normText(r.sub).includes(kw));
});

const catOptions = computed<SelectOption<number>[]>(() =>
  catInfos(kind.value).map((c) => ({ value: c.id, label: c.name, color: c.color })),
);

function toggle(id: number, on: boolean) {
  const next = new Set(selected.value);
  if (on) next.add(id);
  else next.delete(id);
  selected.value = next;
}
const allChecked = computed(() => rows.value.length > 0 && rows.value.every((r) => selected.value.has(r.id)));
function toggleAll(on: boolean) {
  selected.value = on ? new Set(rows.value.map((r) => r.id)) : new Set();
}

async function moveItems(ids: number[], target: number, label: string) {
  if (!ids.length || !target) return;
  const k = kind.value;
  const catName = catInfos(k).find((c) => c.id === target)?.name ?? "";
  moving.value = true;
  try {
    const rec = await moveTo(k, ids, target, () => 0);
    selected.value = new Set([...selected.value].filter((id) => !ids.includes(id)));
    await load();
    state.tick++;
    toastUndo(tx("cats.moved", { name: label, cat: catName }), async () => {
      await undoMove(k, rec);
      await load();
      state.tick++;
      toast(tx("common.undone"));
    });
  } catch (e) {
    fail(e);
  } finally {
    moving.value = false;
  }
}

async function moveBatch() {
  if (!batchCat.value || !selected.value.size) return;
  const ids = [...selected.value];
  const label = ids.length === 1
    ? (rows.value.find((r) => r.id === ids[0])?.name ?? "")
    : tn(kind.value === "app" ? "common.nApps" : "common.nSites", ids.length);
  await moveItems(ids, batchCat.value, label);
  batchCat.value = null;
}

async function applySmart(overwrite: boolean) {
  if (await runStarterCategories(overwrite)) {
    await load();
  }
}
</script>

<template>
  <div class="um">
    <div class="um-bar">
      <Segmented v-model="kindModel" :options="kindOpts" size="sm" />
      <SearchInput v-model="q" class="um-srch" size="sm" :placeholder="tx(`cats.list.search.${kind}`)" :debounce="120" />
      <div class="um-acts">
        <Button size="sm" variant="primary" icon="sparkles" @click="applySmart(false)">{{ tx("set.unc.smartFill") }}</Button>
        <Button size="sm" variant="ghost" @click="applySmart(true)">{{ tx("set.unc.smartReset") }}</Button>
      </div>
    </div>

    <div v-if="selected.size" class="um-batch">
      <span class="um-bc">{{ tx("set.unc.selected", { n: selected.size }) }}</span>
      <Select v-model="batchCat" :options="catOptions" size="sm" :width="150" :placeholder="tx('set.unc.pickCat')" />
      <Button size="sm" variant="primary" :loading="moving" :disabled="!batchCat" @click="moveBatch">{{ tx("set.unc.move") }}</Button>
      <Button size="sm" variant="ghost" @click="selected = new Set()">{{ tx("common.cancel") }}</Button>
    </div>

    <div v-if="loading && !apps.length && !sites.length" class="um-sk">
      <Skeleton v-for="i in 5" :key="i" height="36" :radius="6" />
    </div>

    <EmptyState
      v-else-if="!rows.length"
      size="sm"
      icon="check-circle"
      :title="q.trim() ? tx(`cats.list.none.${kind}`, { q: q.trim() }) : tx('set.unc.allDone')"
      :description="q.trim() ? undefined : tx('set.unc.allDone.d')"
    />

    <div v-else class="um-list">
      <div class="um-head">
        <Checkbox :model-value="allChecked" @update:model-value="toggleAll" />
        <span class="um-hn">{{ tx("set.unc.colItem", { n: rows.length }) }}</span>
        <span class="um-ht">{{ tx("apps.col.ever") }}</span>
        <span class="um-hc">{{ tx("common.category") }}</span>
      </div>
      <div v-for="r in rows" :key="r.id" class="um-row">
        <Checkbox :model-value="selected.has(r.id)" @update:model-value="(v) => toggle(r.id, v)" />
        <AppIcon :file="r.icon" :name="r.name" :kind="kind" :size="18" />
        <div class="um-info">
          <div class="um-name truncate" :title="r.name">{{ r.name }}</div>
          <div v-if="r.sub && r.sub !== r.name" class="um-sub mono truncate" :title="r.sub">{{ r.sub }}</div>
        </div>
        <span class="um-time tnum">{{ r.secs > 0 ? durShort(r.secs) : "—" }}</span>
        <div class="um-pick">
          <Select
            :model-value="null"
            :options="catOptions"
            size="sm"
            :width="130"
            :placeholder="tx('set.unc.pickCat')"
            @update:model-value="(v) => v != null && moveItems([r.id], Number(v), r.name)"
          />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.um {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px 14px;
}
.um-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.um-srch {
  flex: 1 1 160px;
  min-width: 120px;
}
.um-acts {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-left: auto;
}
.um-batch {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border-radius: var(--radius-md);
  background: var(--muted);
  font-size: 12px;
}
.um-bc {
  font-weight: 600;
  color: var(--foreground);
}
.um-sk {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.um-list {
  display: flex;
  flex-direction: column;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  max-height: 460px;
  overflow-y: auto;
  scrollbar-width: thin;
}
.um-head {
  position: sticky;
  top: 0;
  z-index: 1;
  display: grid;
  grid-template-columns: 20px minmax(0, 1fr) 64px 134px;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  background: var(--muted);
  border-bottom: 1px solid var(--border);
  font-size: 11px;
  color: var(--muted-foreground);
}
.um-ht {
  text-align: right;
}
.um-row {
  display: grid;
  grid-template-columns: 20px 18px minmax(0, 1fr) 64px 134px;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  border-bottom: 1px solid var(--border);
  font-size: 12px;
}
.um-row:last-child {
  border-bottom: 0;
}
.um-row:hover {
  background: var(--hover);
}
.um-info {
  min-width: 0;
  display: flex;
  flex-direction: column;
}
.um-name {
  font-weight: 500;
  color: var(--foreground);
}
.um-sub {
  font-size: 10.5px;
  color: var(--muted-foreground);
}
.um-time {
  text-align: right;
  font-size: 11.5px;
  color: var(--muted-foreground);
}
.um-pick {
  display: flex;
  justify-content: flex-end;
}
</style>
