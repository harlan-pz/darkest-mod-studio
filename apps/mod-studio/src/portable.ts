import { t } from "./impact";
import {
  type Mod,
  type Profile,
  libraryOrder,
  uniq,
  readProfile,
} from "./model";
import type { Pair } from "./sorting";
export type Source = {
  id: string;
  title: string;
  version: string;
  guid?: string;
  workshop?: string;
};
export type Portable = {
  format: "dms-order";
  version: 1;
  name: string;
  note?: string;
  cover?: string;
  mods: Source[];
  ids: string[];
  groups: Profile["groups"];
  locked: string[];
  before: Pair[];
  missing: string[];
};
const validId = (x: unknown): x is string =>
  typeof x === "string" && /^(s:[1-9]\d{0,18}|l:[^\0\r\n]+)$/.test(x);
export function portable(
  p: Profile,
  items: Mod[],
  scope: "library" | "enabled" = "library",
): Portable {
  const allowed = new Set(p.ids);
  const ids = [...allowed];
  const included = (id: string) => scope === "library" || allowed.has(id);
  const map = new Map(items.map((m) => [m.id, m]));
  const mods = libraryOrder({ ...p, ids }, items)
    .filter(included)
    .map((id) => {
      const m = map.get(id);
      return {
        id,
        title: m?.title || p.sources?.[id]?.title || id,
        version: m?.version || p.sources?.[id]?.version || "",
        guid: m?.guid || p.sources?.[id]?.guid,
        workshop: p.sources?.[id]?.workshop,
      };
    });
  return {
    format: "dms-order",
    version: 1,
    name: p.name,
    note: p.note,
    cover: p.cover && included(p.cover) ? p.cover : undefined,
    ids,
    groups: p.groups
      .map((g) => ({ ...g, ids: g.ids.filter(included) }))
      .filter((g) => g.ids.length),
    locked: (p.locked ?? []).filter(included),
    before: (p.before ?? []).filter((pair) => pair.every(included)),
    mods,
    missing: p.missing,
  };
}
export function decode(
  raw: any,
  items: Mod[],
  aliases: Record<string, string> = {},
): Profile {
  if (raw?.format !== "dms-order") return readProfile(raw, items);
  const invalid = () => {
    throw Error(
      t("排序文件损坏或格式不支持", "Invalid or unsupported order file"),
    );
  };
  const v = raw as Portable;
  const list = (l: any): l is string[] => Array.isArray(l) && l.every(validId);
  if (
    v.version !== 1 ||
    typeof v.name !== "string" ||
    !Array.isArray(v.mods) ||
    !list(v.ids) ||
    !list(v.locked) ||
    !Array.isArray(v.groups) ||
    !Array.isArray(v.before) ||
    !Array.isArray(v.missing) ||
    v.missing.some((x) => typeof x !== "string")
  )
    invalid();
  const remap = new Map<string, string>(),
    sources: NonNullable<Profile["sources"]> = {};
  const byId = new Map(items.map((m) => [m.id, m]));
  const byTitle = new Map<string, Mod[]>();
  for (const mod of items)
    if (!mod.steam) {
      const bucket = byTitle.get(mod.title) ?? [];
      bucket.push(mod);
      byTitle.set(mod.title, bucket);
    }
  const enabled = new Set(v.ids);
  const reserved = new Set(
    v.mods.map((row) =>
      row && Object.hasOwn(aliases, row.id) ? aliases[row.id] : row?.id,
    ),
  );
  const claimed = new Set<string>();
  const targets = new Set(Object.values(aliases));
  for (const row of v.mods) {
    if (
      !row ||
      !validId(row.id) ||
      typeof row.title !== "string" ||
      typeof row.version !== "string" ||
      (row.workshop !== undefined &&
        (!validId(row.workshop) || !row.workshop.startsWith("s:"))) ||
      remap.has(row.id)
    )
      invalid();
    const assigned = Object.hasOwn(aliases, row.id);
    let id = assigned ? aliases[row.id] : row.id;
    if (!assigned && targets.has(id) && !enabled.has(row.id)) continue;
    // A native pack target is authoritative even when its ID did not change.
    if (
      !assigned &&
      id.startsWith("l:") &&
      (byId.get(id)?.title !== row.title || targets.has(id))
    ) {
      const same = byTitle.get(row.title) ?? [];
      const guid = row.guid && same.find((m) => m.guid === row.guid);
      const candidate = guid || (same.length === 1 ? same[0] : undefined);
      if (
        candidate &&
        !reserved.has(candidate.id) &&
        !claimed.has(candidate.id)
      )
        id = candidate.id;
      else if (byId.has(id) || targets.has(id)) {
        // Preserve an unresolved reference rather than enabling an unrelated installed folder.
        if (!enabled.has(row.id)) continue;
        let suffix = 1;
        do {
          id = row.id + " (missing " + suffix++ + ")";
        } while (byId.has(id) || reserved.has(id) || claimed.has(id));
      }
    }
    claimed.add(id);
    remap.set(row.id, id);
    sources[id] = {
      title: assigned ? (byId.get(id)?.title ?? row.title) : row.title,
      version: row.version,
      guid: typeof row.guid === "string" ? row.guid : undefined,
      workshop: id.startsWith("l:")
        ? row.id.startsWith("s:")
          ? row.id
          : row.workshop
        : undefined,
    };
  }
  const translate = (ids: string[]) =>
    uniq(ids.flatMap((x) => remap.get(x) ?? []));
  if (
    v.ids.some((id) => !remap.has(id)) ||
    translate(v.ids).length !== v.ids.length
  )
    invalid();
  const groups = v.groups
    .map((g) => {
      if (!g || typeof g.name !== "string" || !list(g.ids)) invalid();
      return { name: g.name.slice(0, 100), ids: translate(g.ids) };
    })
    .filter((g) => g.ids.length);
  const before = v.before.flatMap((pair) => {
    if (!list(pair) || pair.length !== 2 || pair[0] === pair[1]) invalid();
    const edge = translate(pair);
    return edge.length === 2 ? [edge as Pair] : [];
  });
  return {
    name: v.name.trim().slice(0, 60) || t("导入方案", "Import"),
    note: typeof v.note === "string" ? v.note.slice(0, 5000) : undefined,
    cover: v.cover && remap.get(v.cover),
    groups,
    ids: translate(v.ids),
    locked: translate(v.locked),
    before,
    libraryOrder: uniq([...remap.values()]),
    missing: uniq(v.missing),
    sources,
  };
}
// Reorder only shared positions. Keep private mods in place, including disabled rows.
export function orderOnly(
  current: Profile,
  incoming: Profile,
  items: Mod[],
): Profile {
  const order = libraryOrder(current, items),
    known = new Set(order),
    active = new Set(current.ids);
  const reference = (incoming.libraryOrder ?? incoming.ids).filter((id) =>
    known.has(id),
  );
  const shared = new Set(reference);
  // Keep local enablement, even if the exporting player disabled an item.
  let i = 0;
  const library = order.map((id) => (shared.has(id) ? reference[i++] : id));
  return {
    ...current,
    libraryOrder: library,
    ids: library.filter((id) => active.has(id)),
  };
}
export function versionChanges(p: Profile, map: Map<string, Mod>) {
  return p.ids.flatMap((id) => {
    const v = p.sources?.[id]?.version,
      m = map.get(id);
    return v && m && v !== m.version
      ? [m.title + " · " + v + " → " + m.version]
      : [];
  });
}
