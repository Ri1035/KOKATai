// One-click starter categories helper: dry-run preview -> confirmation -> apply -> refresh store.
import { t, tn } from "../i18n";
import { api, type CategoryImport } from "./api";
import { fail, loadCategories, state, toast } from "./store";
import { confirm } from "./ui";

function summaryText(r: CategoryImport): string {
  const items = [r.apps ? tn("common.nApps", r.apps) : "", r.sites ? tn("common.nSites", r.sites) : ""].filter(Boolean);
  return [
    r.categories && tn("set.cats.new", r.categories),
    r.rules && tn("set.cats.rules", r.rules),
    items.length && t("set.cats.sort", { what: items.length > 1 ? t("set.cats.both", { a: items[0], b: items[1] }) : items[0] }),
    r.kept && tn("set.cats.kept", r.kept),
    r.skippedRules && tn("set.cats.skipped", r.skippedRules),
  ]
    .filter(Boolean)
    .join("\n");
}

/** Preview and apply built-in 5-category starter rules. `overwrite`: also re-classify existing categorized items. */
export async function runStarterCategories(overwrite = false): Promise<boolean> {
  try {
    const preview = await api.applyStarterCategories(true, overwrite);
    if (!(preview.categories || preview.rules || preview.apps || preview.sites)) {
      toast(t("cats.starter.nothing"));
      return false;
    }
    const ok = await confirm(
      t(overwrite ? "cats.starter.askOverwrite" : "cats.starter.ask"),
      summaryText(preview),
      { ok: t("cats.starter.apply") },
    );
    if (!ok) return false;
    await api.applyStarterCategories(false, overwrite);
    await loadCategories();
    state.tick++;
    toast(t("cats.starter.done"));
    return true;
  } catch (e) {
    fail(e);
    return false;
  }
}
