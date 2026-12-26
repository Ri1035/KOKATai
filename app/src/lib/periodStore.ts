// Global single-source time selection shared across Overview, Apps, Categories and CategoryMembers.
// Pages with explicit URL query params (?p=/ ?r=, ?d=, ?s=&e=) adopt them and sync back here;
// navigating between top-level tabs without query params preserves the active range instead of resetting.
import { ref } from "vue";
import { sameSel, selFromQuery, selKeys, today, type Period, type Sel } from "./time";

export const globalSel = ref<Sel>({ period: "day", anchor: today(), end: null });

export function hasSelQuery(q: Record<string, unknown>, key: "p" | "r"): boolean {
  return selKeys(key).some((k) => q[k] !== undefined && q[k] !== null && q[k] !== "");
}

export function setGlobalSel(s: Sel) {
  const next: Sel = { period: s.period, anchor: s.anchor, end: s.period === "custom" ? s.end : null };
  if (!sameSel(globalSel.value, next)) globalSel.value = next;
}

export function initPageSel(q: Record<string, unknown>, key: "p" | "r", allowed: Period[], dflt: Period): Sel {
  if (hasSelQuery(q, key)) {
    const parsed = selFromQuery(q, key, allowed, dflt);
    setGlobalSel(parsed);
    return parsed;
  }
  const g = globalSel.value;
  if (allowed.includes(g.period)) {
    return { period: g.period, anchor: g.anchor, end: g.period === "custom" ? g.end : null };
  }
  return { period: dflt, anchor: today(), end: null };
}
