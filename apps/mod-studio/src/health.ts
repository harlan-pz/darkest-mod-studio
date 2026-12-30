import type { Mod, Profile } from "./model";
import type { Report } from "./LaunchChecks";
import { t } from "./impact";

type Stamp = { version: string; revision?: string };
export type Snapshot = Record<string, Stamp>;
export function snapshot(ids: string[], map: Map<string, Mod>): Snapshot {
  return Object.fromEntries(
    ids.flatMap((id) => {
      const m = map.get(id);
      return m ? [[id, { version: m.version, revision: m.revision }]] : [];
    }),
  );
}
export function changedMods(
  plan: Profile,
  map: Map<string, Mod>,
  old?: Snapshot,
) {
  return plan.ids.flatMap((id) => {
    const m = map.get(id),
      prev = old?.[id];
    if (!m || !prev) return [];
    if (prev.version !== m.version)
      return [m.title + " · " + prev.version + " → " + m.version];
    if (prev.revision && m.revision && prev.revision !== m.revision)
      return [m.title + " · " + t("文件有变动", "Files changed")];
    return [];
  });
}
export function skippedIds(report: Report) {
  const actual = report.actual?.missing
    .filter((m) => m.source === "Steam")
    .map((m) => "s:" + m.name);
  const logged = report.profile?.skipped.flatMap((line) => {
    const id = /^'(\d+)' \(Steam\)$/i.exec(line);
    return id ? ["s:" + id[1]] : [];
  });
  return [...new Set(actual ?? logged ?? [])].filter((id) =>
    /^s:\d+$/.test(id),
  );
}
export function loadAlert(r: Report) {
  // A profile acceptance count is not proof of a mount.
  if (r.actual && !r.actual.matched)
    return (
      t("实际挂载异常", "Mount mismatch") +
      " · " +
      r.actual.count +
      " / " +
      r.expected +
      (r.actual.missing.length
        ? " · " + t("缺少 ", "Missing ") + r.actual.missing.length
        : t(" · 请核对顺序和额外项", " · Check order and extras"))
    );
  if (!r.actual && r.profile && r.profile.applied !== r.expected)
    return (
      t("清单未完整应用", "Partial loadout") +
      " · " +
      r.profile.applied +
      " / " +
      r.expected
    );
  return "";
}
