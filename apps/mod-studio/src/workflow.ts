import type { Launch, Mod, Slot, Profile } from "./model";
export function readLocal<T>(key: string, fallback: T): T {
  try {
    const value = JSON.parse(localStorage.getItem("dms." + key) ?? "null");
    if (
      value !== null &&
      typeof value === typeof fallback &&
      Array.isArray(value) === Array.isArray(fallback)
    )
      return value;
  } catch {}
  return fallback;
}
export function writeLocal(key: string, value: unknown) {
  try {
    localStorage.setItem("dms." + key, JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}
export const launchKey = (m: Launch) => JSON.stringify([m.source, m.name]);
export function loadoutDiff(
  slot: Slot,
  plan: Profile,
  items: Map<string, Mod>,
) {
  const previous = slot.mods.map(launchKey);
  const next = plan.ids.map((id) => items.get(id)).filter((m): m is Mod => !!m);
  const known = new Map(
    Array.from(items.values(), (m) => [launchKey(m.launch), m]),
  );
  const originals = slot.mods.map((m, i) => ({
    name: known.get(previous[i])?.title ?? m.name,
    id: known.get(previous[i])?.id,
    n: i + 1,
    was: 0,
  }));
  const planned = next.map((m, i) => ({
    name: m.title,
    id: m.id,
    n: i + 1,
    was: previous.indexOf(launchKey(m.launch)) + 1,
  }));
  const remaining = new Set(planned.map((row) => row.was));
  const kept = originals.filter((row) => remaining.has(row.n));
  const moved = planned
    .filter((row) => row.was)
    .filter((row, i) => row.was !== kept[i]?.n);
  return {
    planned,
    originals,
    added: planned.filter((row) => !row.was),
    removed: originals.filter((row) => !remaining.has(row.n)),
    moved,
    missing: [...plan.missing, ...plan.ids.filter((id) => !items.has(id))].map(
      (name) => ({ name, n: 0, was: 0, id: undefined }),
    ),
  };
}
export function selectDlc(installed: string[], mode: string, all: boolean) {
  const selected = new Set(all ? installed : []);
  if (mode === "bloodmoon") selected.add("crimson_court");
  if (mode === "new_game_plus") selected.delete("crimson_court");
  return [...selected];
}
export const libraryDefaults = {
  q: "",
  tab: "全部",
  cat: "全部分类",
  src: "所有来源",
  group: "",
  grid: false,
  alpha: false,
  top: 0,
  limit: 70,
  focus: "",
};
export function libraryState(key: string) {
  const state = readLocal(key, libraryDefaults);
  const restored = { ...libraryDefaults };
  for (const k of Object.keys(restored) as (keyof typeof restored)[]) {
    if (typeof state[k] === typeof restored[k])
      Object.assign(restored, { [k]: state[k] });
  }
  if (!["全部", "已启用", "未启用", "收藏"].includes(restored.tab))
    restored.tab = "全部";
  return restored;
}

export function findDiagnosticOwner(text: string, items: Mod[]) {
  const path = text.replaceAll("\\", "/").toLowerCase();
  const matches = items.filter((m) =>
    m.steam
      ? path.includes("workshop/content/262060/" + m.folder + "/") ||
        path.includes("'" + m.launch.name + "' (steam)")
      : path.includes("/mods/" + m.folder.toLowerCase() + "/") ||
        [m.launch.name, m.title].some((name) =>
          path.includes("'" + name.toLowerCase() + "' (mod_local_source)"),
        ),
  );
  return matches.length === 1 ? matches[0] : undefined;
}
