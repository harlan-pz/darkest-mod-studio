import { t, type Report } from "./impact";
import { type Mod, type Profile, type Settings, uniq } from "./model";
export type Pair = [string, string];
export const samePair = ([a, b]: Pair, [x, y]: Pair) =>
  (a === x && b === y) || (a === y && b === x);
export const withRule = (rules: Pair[], p: Pair) => [
  ...rules.filter((x) => !samePair(x, p)),
  p,
];
export const ruleset = (settings: Settings): Pair[] =>
  settings.communityRules ?? community;
export const community: Pair[] = [
  ["s:3265025229", "s:3219206082"],
  // Steam Workshop authors require both expansions above The Sunward Isles.
  ["s:2115544857", "s:1689234891"],
  ["s:1739294836", "s:1689234891"],
];
export function workshopOrigin(p: Profile, id: string) {
  if (id.startsWith("s:")) return id;
  const copy = /^l:Workshop-([1-9]\d{0,18})$/.exec(id);
  return p.sources?.[id]?.workshop ?? (copy ? "s:" + copy[1] : undefined);
}
export function parseRules(value: unknown): Pair[] {
  if (
    !Array.isArray(value) ||
    value.length > 5000 ||
    value.some(
      (p) =>
        !Array.isArray(p) ||
        p.length !== 2 ||
        p[0] === p[1] ||
        p.some((k) => typeof k !== "string" || !/^s:[1-9]\d{0,18}$/.test(k)),
    )
  )
    throw Error(
      t(
        "规则库需要两列不同的工坊 ID",
        "Rules require pairs of distinct Workshop IDs",
      ),
    );
  return value as Pair[];
}
// Schedule prerequisites before their earliest pinned descendant. Among eligible
// nodes only advance an item when necessary to meet a pin, otherwise preserve order.
export function arrange(ids: string[], pairs: Pair[], locks: string[]) {
  const rank = new Map(ids.map((id, i) => [id, i]));
  const out = ids.map(() => new Set<number>()),
    inc = ids.map(() => 0),
    pinned = new Set(locks);
  for (const [a, b] of pairs) {
    const i = rank.get(a),
      j = rank.get(b);
    if (i == null || j == null || out[i].has(j)) continue;
    out[i].add(j);
    inc[j]++;
  }
  const degree = [...inc],
    topo = degree.flatMap((n, i) => (n ? [] : [i]));
  for (const i of topo) for (const j of out[i]) if (!--degree[j]) topo.push(j);
  if (topo.length !== ids.length) {
    const chain: number[] = [];
    let i = degree.findIndex((n) => n > 0);
    while (!chain.includes(i)) {
      chain.push(i);
      i = out.findIndex((next, k) => degree[k] > 0 && next.has(i));
    }
    return {
      ids,
      cycle: [i, ...chain.slice(chain.indexOf(i)).reverse()].map((k) => ids[k]),
    };
  }
  const deadlines = ids.map((x, i) => (pinned.has(x) ? i : Infinity));
  for (const i of topo.reverse())
    for (const j of out[i]) deadlines[i] = Math.min(deadlines[i], deadlines[j]);
  const ready = new Set(
    inc.flatMap((n, i) => (n || pinned.has(ids[i]) ? [] : [i])),
  );
  const sorted: string[] = [];
  const pending = ids
    .map((_, i) => i)
    .filter((i) => Number.isFinite(deadlines[i]))
    .sort((a, b) => deadlines[a] - deadlines[b]);
  const done = new Set<number>();
  for (let pos = 0; pos < ids.length; pos++) {
    let n = pos;
    if (!pinned.has(ids[pos])) {
      let limit = Infinity,
        need = 0;
      for (const k of pending)
        if (!done.has(k)) {
          if (++need >= deadlines[k] - pos + 1) {
            limit = deadlines[k];
            break;
          }
        }
      n = Infinity;
      for (const i of ready) if (i < n && deadlines[i] <= limit) n = i;
    }
    if (!Number.isFinite(n) || inc[n] > 0)
      return {
        ids,
        blocked: ids.find((x, k) => k >= pos && pinned.has(x)) ?? ids[pos],
      };
    sorted.push(ids[n]);
    done.add(n);
    ready.delete(n);
    for (const j of out[n]) if (!--inc[j] && !pinned.has(ids[j])) ready.add(j);
  }
  return { ids: sorted };
}
export type Evidence = {
  pair: Pair;
  why: string;
  hint?: Pair;
  automatic?: boolean;
};
export function evidence(
  p: Profile,
  map: Map<string, Mod>,
  report: Report | undefined,
  s: Settings,
): Evidence[] {
  const enabled = new Set(p.ids),
    rows: Evidence[] = [];
  const index = new Map<
    string,
    {
      a: Mod;
      b: Mod;
      count: number;
      diff: number;
      visual: boolean;
      localized: boolean;
      keys: Set<string>;
      slots?: [string, string];
    }
  >();
  for (const f of report?.items ?? []) {
    if (f.definition || f.unreadable.length) continue;
    const ids = uniq(f.ids).sort();
    for (let i = 0; i < ids.length; i++)
      for (let j = i + 1; j < ids.length; j++) {
        let a = map.get(ids[i]),
          b = map.get(ids[j]);
        if (!a || !b) continue;
        if (a.fileCount > b.fileCount) [a, b] = [b, a];
        const key = JSON.stringify([a.id, b.id]);
        const row: NonNullable<ReturnType<typeof index.get>> = index.get(
          key,
        ) ?? {
          a,
          b,
          count: 0,
          diff: 0,
          visual: true,
          localized: true,
          keys: new Set<string>(),
        };
        row.count++;
        const ai = f.ids.indexOf(a.id),
          bi = f.ids.indexOf(b.id);
        if (
          !f.identical &&
          (!f.variants || f.variants[ai] !== f.variants[bi])
        ) {
          row.diff++;
          if (!/(?:^|[\\/])localization[\\/]|\.loc2?$/i.test(f.paths[0]))
            row.localized = false;
          if (!/\.(png|atlas|skel|jpg|jpeg|webp)$/i.test(f.paths[0]))
            row.visual = false;
          for (const c of f.changes) {
            const av = c.values[ai],
              bv = c.values[bi];
            if (av === bv) continue;
            row.keys.add(c.field);
            if (c.field === "max_slots" && av && bv) row.slots = [av, bv];
          }
        }
        index.set(key, row);
      }
  }
  const origins = new Map<string, string | null>();
  for (const id of enabled) {
    const key = workshopOrigin(p, id);
    if (key) origins.set(key, origins.has(key) ? null : id);
  }
  if (s.useCommunity !== false)
    for (const rule of ruleset(s)) {
      const a = origins.get(rule[0]),
        b = origins.get(rule[1]);
      if (!a || !b || a === b) continue;
      const pair: Pair = [a, b];
      if (
        pair.every((x) => enabled.has(x)) &&
        !p.before?.some((x) => samePair(x, pair))
      ) {
        const proof =
          index.get(JSON.stringify(pair)) ??
          index.get(JSON.stringify([pair[1], pair[0]]));
        const slots = proof?.slots;
        const detail = slots
          ? " · " +
            t("槽位数", "Slots") +
            " " +
            (pair[0] === proof.a.id ? [slots[1], slots[0]] : slots).join(" → ")
          : "";
        rows.push({
          pair,
          automatic: true,
          why:
            t(
              "兼容规则库 · 指定覆盖顺序",
              "Compatibility library · explicit priority",
            ) + detail,
        });
      }
    }
  for (const { a, b, count, diff, visual, localized, keys } of index.values()) {
    if (
      !diff ||
      rows.some((r) => samePair(r.pair, [a.id, b.id])) ||
      p.before?.some((r) => samePair(r, [a.id, b.id]))
    )
      continue;
    const contained = count === a.fileCount && count < b.fileCount;
    const skin =
      visual || (a.cats?.includes("皮肤") && b.cats?.includes("皮肤"));
    const translation =
      localized &&
      /汉化|翻译|译文|translation|locali[sz]ation/i.test(a.title) &&
      a.fileCount < b.fileCount;
    const patch =
      contained &&
      !skin &&
      keys.size > 0 &&
      (/补丁|patch|fix/i.test(a.title + " " + a.description) ||
        (keys.has("max_slots") && keys.has("number_of_columns")));
    const partial = contained && visual && a.fileCount * 4 < b.fileCount;
    const hint: Pair | undefined =
      (translation || patch || partial) && s.useSuggestions !== false
        ? [a.id, b.id]
        : undefined;
    rows.push({
      pair: [a.id, b.id],
      hint,
      why: [
        translation
          ? t(
              "疑似汉化补丁，核对语言后优先",
              "Possible translation patch · confirm language before raising",
            )
          : partial
            ? t(
                "局部外观替换，可优先使用单项",
                "Smaller visual override · consider raising",
              )
            : skin
              ? t("外观偏好 · 请选用喜欢的版本", "Appearance · choose a look")
              : patch
                ? t(
                    "疑似局部补丁，建议优先",
                    "Possible patch · consider raising",
                  )
                : t("内容重叠，保留当前顺序", "Overlap · keep current order"),
        diff + "/" + count + t(" 个同路径文件有差异", " shared files differ"),
        [...keys].slice(0, 2).join(", "),
      ]
        .filter(Boolean)
        .join(" · "),
    });
  }
  return rows;
}
