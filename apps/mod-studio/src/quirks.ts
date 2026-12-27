import { tr } from "./i18n";
export type Quirks = Record<string, boolean>;
export type Kind = "positive" | "negative" | "disease";
export type Quirk = {
  name: string;
  source: string;
  kind: Kind;
  effect: string;
  conflicts: string[];
  cantLock: boolean;
  unique: boolean;
  slots?: number;
  duration?: number;
};
export type QuirkBook = {
  entries: Record<string, Quirk>;
  limits: Record<string, number>;
};
export const kindLabel = {
  positive: "正面",
  negative: "负面",
  disease: "疾病",
};
export function counts(book: QuirkBook, values: Quirks, kind: Kind) {
  const ids = Object.keys(values).filter(
    (id) => book.entries[id]?.kind === kind,
  );
  return {
    total: ids.reduce((n, id) => n + (book.entries[id].slots ?? 1), 0),
    locked: ids.filter((id) => values[id]).length,
    max: book.limits[kind],
    lockMax: book.limits["locked_" + kind],
  };
}
export function blocked(
  book: QuirkBook,
  current: Quirks,
  id: string,
  others: Set<string>,
  locking = false,
) {
  const q = book.entries[id];
  if (!q || q.kind === "disease") return tr("无法编辑");
  const { locked, total, max, lockMax } = counts(book, current, q.kind);
  if (locking) {
    if (current[id]) return "";
    if (q.cantLock) return tr("此怪癖不允许锁定");
    return locked >= lockMax ? tr("锁定数已满") : "";
  }
  if (Object.hasOwn(current, id)) return tr("已拥有");
  if (q.unique && others.has(id)) return tr("其他英雄已拥有");
  const other = Object.keys(current).find(
    (k) => q.conflicts.includes(k) || book.entries[k]?.conflicts.includes(id),
  );
  if (other)
    return tr("与「") + (book.entries[other]?.name ?? other) + tr("」互斥");
  return total + (q.slots ?? 1) > max
    ? tr(kindLabel[q.kind]) + tr("位置不足")
    : "";
}
export function quirkName(book: QuirkBook, id: string) {
  const name = book.entries[id]?.name;
  if (!name) return id;
  return Object.values(book.entries).some(
    (q) => q !== book.entries[id] && q.name === name,
  )
    ? name + " · " + id
    : name;
}
export function quirkDiff(
  book: QuirkBook,
  old: Quirks,
  next: Quirks,
  prefix: string,
) {
  const state = (v: Quirks, id: string) =>
    !Object.hasOwn(v, id) ? tr("无") : v[id] ? tr("已锁定") : tr("未锁定");
  return Array.from(new Set([...Object.keys(old), ...Object.keys(next)]))
    .filter((k) => old[k] !== next[k])
    .map((k) => ({
      label: prefix + quirkName(book, k),
      from: state(old, k),
      to: state(next, k),
    }));
}
