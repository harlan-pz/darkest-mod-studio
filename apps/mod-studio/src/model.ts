import { tr } from "./i18n";
import type { Rules } from "./rules";
export type Launch = { name: string; source: string };
export type Mod = {
  startingFiles?: string[];
  nested?: boolean;
  requiresDme?: boolean;
  id: string;
  title: string;
  folder: string;
  description: string;
  cats: string[];
  tags: string[];
  heroes: string[];
  steam: boolean;
  published: string;
  guid: string;
  version: string;
  size: number;
  fileCount: number;
  revision?: string;
  imageCount: number;
  symbols: string[];
  refs: string[];
  path: string;
  launch: Launch;
};
export type Group = { name: string; ids: string[] };
export type Profile = {
  name: string;
  ids: string[];
  libraryOrder?: string[];
  locked?: string[];
  before?: [string, string][];
  // Display metadata for portable IDs, including pending Workshop downloads.
  sources?: Record<
    string,
    { title: string; version: string; guid?: string; workshop?: string }
  >;
  groups: Group[];
  missing: string[];
  note?: string;
  cover?: string;
  updated?: number;
  original?: any;
};
export type Backup = {
  kind?: "manual" | "automatic" | "protected";
  recovery?: "opening" | "unknown";
  key: number;
  estate: string;
  mods: Launch[];
  date: string;
};
export type Slot = {
  recovery?: "opening" | "unknown";
  rules?: Rules | null;
  index: number;
  steam: boolean;
  token: string;
  error?: string;
  date?: string;
  mode?: string;
  inRaid?: boolean | null;
  dungeon?: string | null;
  weeks?: number | null;
  elapsed?: number | null;
  estate?: string;
  mods: Launch[];
  empty?: boolean;
  backups: Backup[];
};
export type Settings = {
  version: 1;
  profiles: Profile[];
  active: string;
  fav: string[];
  density: string;
  accent: string;
  slot: string;
  dependencies: Record<string, string[]>;
  bindings: Record<string, string>;
  autoBackups?: number;
  communityRules?: [string, string][];
  useCommunity?: boolean;
  useSuggestions?: boolean;
  aliases?: Record<string, string>;
};
export type Scan = {
  upgradeBackup?: string;
  environment?: {
    client: boolean;
    running: boolean;
    manual: boolean;
    workshop: boolean;
  };
  installedDlc?: string[];
  dlcIcons?: Record<string, string>;
  baseBuffs?: string[];
  subscribed?: string[] | null;
  items: Mod[];
  slots: Slot[];
  collisions: Record<string, string[]>;
  game: string;
  home: string;
  workshop: string;
  account: number;
  notes: string[];
  official: any[];
  saved?: Settings;
};
export function steamHint(data: Scan) {
  if (!data.environment?.client)
    return {
      label: tr("未找到 Steam"),
      tip: tr("请安装并启动 Steam 客户端，登录后重新检测。"),
    };
  if (!data.environment.running)
    return {
      label: tr("Steam 未启动"),
      tip: tr("请启动 Steam 客户端，登录后重新检测。"),
    };
  if (!data.account)
    return {
      label: tr("未识别 Steam 账号"),
      tip: tr("请在 Steam 中登录要使用的账号，再重新检测。"),
    };
  if (!data.slots.length)
    return {
      label: tr("存档目录不可用"),
      tip: tr(
        "首次游玩请先从 Steam 启动一次游戏，退出并等待同步完成后重新检测。",
      ),
    };
  return { label: tr("Steam 账号已识别"), tip: "" };
}

export const slotId = (s: Slot, account: number) =>
  (s.steam ? "steam-" + account + "-" : "local-") + s.index;
export const campaigns = (slots: Slot[]) =>
  slots
    .filter((s) => s.steam && !s.empty)
    .sort(
      (a, b) =>
        Number(!!a.error) - Number(!!b.error) ||
        (b.date || "").localeCompare(a.date || ""),
    );
export function defaultSlot(d: Scan, preferred?: string) {
  const slots = d.slots.filter((x) => x.steam);
  const remembered = slots.find(
    (x) => slotId(x, d.account) === preferred && !x.error,
  );
  const choice =
    remembered ??
    campaigns(d.slots).find((x) => !x.error) ??
    slots.find((x) => x.empty) ??
    slots[0];
  return choice ? slotId(choice, d.account) : "";
}
export function renameLocalId(
  settings: Settings,
  oldId: string,
  newId: string,
): Settings {
  const replace = (id: string) => {
    if (id === newId) throw Error(tr("该目录名已被其他方案使用"));
    return id === oldId ? newId : id;
  };
  const pair = ([a, b]: [string, string]): [string, string] => [
    replace(a),
    replace(b),
  ];
  return {
    ...settings,
    fav: settings.fav.map(replace),
    dependencies: Object.fromEntries(
      Object.entries(settings.dependencies).map(([key, ids]) => [
        replace(key),
        ids.map(replace),
      ]),
    ),
    profiles: settings.profiles.map((p) => ({
      ...p,
      ids: p.ids.map(replace),
      libraryOrder: p.libraryOrder?.map(replace),
      groups: p.groups.map((g) => ({ ...g, ids: g.ids.map(replace) })),
      cover: p.cover && replace(p.cover),
      locked: p.locked?.map(replace),
      before: p.before?.map(pair),
      sources:
        p.sources &&
        Object.fromEntries(
          Object.entries(p.sources).map(([id, v]) => [replace(id), v]),
        ),
    })),
  };
}
export function forgetCampaign(settings: Settings, id: string) {
  const aliases = { ...settings.aliases },
    bindings = { ...settings.bindings };
  delete aliases[id];
  delete bindings[id];
  return { aliases, bindings };
}
export function campaignName(s: Slot, settings: Settings, account: number) {
  if (s.empty) return tr("新建战役");
  if (s.recovery) return s.estate || tr("待恢复存档");
  return settings.aliases?.[slotId(s, account)] || s.estate || tr("存档不可读");
}
export const slotName = (s: Slot, settings: Settings, account: number) =>
  (s.steam ? "Steam" : tr("本地")) +
  " · " +
  String(s.index + 1).padStart(2, "0") +
  "  " +
  campaignName(s, settings, account);
export const uniq = <T>(a: T[]) => Array.from(new Set(a));
export const toggle = (a: string[], id: string) =>
  a.includes(id) ? a.filter((x) => x !== id) : [...a, id];
export const blank = (name: string): Profile => ({
  name,
  ids: [],
  groups: [],
  missing: [],
});
export const fromSave = (items: Mod[], s: Slot) =>
  readProfile(
    {
      version: 1,
      mods: s.mods,
      name:
        (s.estate || tr("战役")) +
        (s.steam ? " · Steam " : tr(" · 本地 ")) +
        (s.index + 1),
    },
    items,
  );
// Older presets can retain an unresolved local title alongside its enabled ID.
// Never infer a Workshop ID, change load order or enable an installed mod here.
export function reconcileEnabled(p: Profile, items: Mod[]): Profile {
  if (!p.missing.length || !p.ids.length) return p;
  const enabled = new Set(p.ids);
  const unique = new Map<string, Mod | null>();
  for (const item of items) {
    const title = item.title.trim();
    unique.set(title, unique.has(title) ? null : item);
  }
  const missing = p.missing.filter((name) => {
    const title = name.trim();
    const item = unique.get(title);
    if (!item || item.steam || !enabled.has(item.id)) return true;
    if (Array.isArray(p.original?.mods)) {
      const matches = p.original.mods.filter(
        (row: any) =>
          typeof row?.name === "string" && row.name.trim() === title,
      );
      const row = matches[0];
      if (
        matches.length > 1 ||
        row?.source === "Steam" ||
        row?.provider_id === "steam" ||
        (row?.external_id && row.provider_id !== "manual") ||
        (row?.mod_guid && row.mod_guid !== item.guid)
      )
        return true;
    }
    return false;
  });
  return missing.length === p.missing.length ? p : { ...p, missing };
}
export function initial(d: Scan): Settings {
  if (
    d.saved?.version === 1 &&
    d.saved.profiles?.length &&
    d.saved.profiles.some((x) => x.name === d.saved?.active)
  )
    return {
      ...d.saved,
      profiles: d.saved.profiles.map((p) =>
        reconcileEnabled(recoverLegacy(p, d.items), d.items),
      ),
      slot: defaultSlot(d, d.saved.slot),
    };
  const used = campaigns(d.slots).find((s) => !s.error && s.mods.length);
  const p = used ? fromSave(d.items, used) : blank(tr("默认方案"));
  return {
    version: 1,
    profiles: [p],
    active: p.name,
    fav: [],
    density: "compact",
    accent: "gold",
    slot: defaultSlot(d),
    dependencies: {},
    bindings: {},
  };
}
// A campaign without a binding always resumes with its own recorded loadout.
export function launchProfile(s: Slot, settings: Settings, d: Scan) {
  const name = s.empty
    ? settings.active
    : settings.bindings[slotId(s, d.account)];
  const plan =
    settings.profiles.find((p) => p.name === name) ?? fromSave(d.items, s);
  // Unmatched names survive disabling every mod. Keep them on the preset,
  // but don't require them for a new campaign with an empty load order.
  if (s.empty && !plan.ids.length && plan.missing.length)
    return { ...plan, missing: [] };
  return plan;
}
export function compareMods(
  slot: Slot,
  profile: Profile,
  items: Map<string, Mod>,
) {
  const key = (m: Launch) => JSON.stringify([m.source, m.name]);
  const saved = slot.mods.map(key);
  const next = profile.ids
    .map((id) => items.get(id)?.launch)
    .filter((v): v is Launch => !!v)
    .map(key);
  const prevSet = new Set(saved),
    nextSet = new Set(next);
  const added = next.filter((k) => !prevSet.has(k)).length;
  const removed = saved.filter((k) => !nextSet.has(k)).length;
  const reordered = !added && !removed && saved.some((k, i) => k !== next[i]);
  const missing = profile.missing.length + profile.ids.length - next.length;
  return {
    added,
    removed,
    reordered,
    missing,
    unchanged:
      !added &&
      !removed &&
      !reordered &&
      !missing &&
      saved.length === next.length,
  };
}
// Older profiles have only the load order. Keep disabled slots in place when
// explicit priority edits (number, group or keyboard) change the active order.
export function libraryOrder(profile: Profile, items: Mod[]) {
  const active = new Set(profile.ids);
  const known = new Set([...active, ...items.map((m) => m.id)]);
  const saved = (profile.libraryOrder ?? []).filter(
    (id) => known.has(id) || profile.sources?.[id],
  );
  const all = uniq([...saved, ...known]);
  let i = 0;
  return all.map((id) => (active.has(id) ? profile.ids[i++] : id));
}

export function moveDisabledToEnd(
  order: string[],
  active: ReadonlySet<string>,
) {
  const first = order.findIndex((id) => !active.has(id));
  if (first < 0 || first === active.size) return order;
  return [
    ...order.filter((id) => active.has(id)),
    ...order.filter((id) => !active.has(id)),
  ];
}

export function changeEnabled(
  order: string[],
  ids: string[],
  keys: string[],
  yes: boolean,
) {
  const enabled = new Set(ids);
  for (const id of keys) {
    if (yes) enabled.add(id);
    else enabled.delete(id);
  }
  const libraryOrder = yes ? uniq([...order, ...keys]) : order;
  return { libraryOrder, ids: libraryOrder.filter((id) => enabled.has(id)) };
}

export function menuTargets(rows: Mod[], selected: string[], target: Mod) {
  if (!selected.includes(target.id)) return [target];
  const keys = new Set(selected);
  return rows.filter((m) => keys.has(m.id));
}

export function assignGroup(
  groups: Group[],
  name: string,
  ids: string[],
): Group[] {
  const selected = new Set(ids);
  const next = groups.map((g) => ({
    ...g,
    ids:
      g.name === name
        ? uniq([...g.ids, ...selected])
        : g.ids.filter((id) => !selected.has(id)),
  }));
  if (!groups.some((g) => g.name === name))
    next.push({ name, ids: [...selected] });
  return next.filter((g) => g.ids.length);
}

export function workshopTargets(mods: Mod[]) {
  const pages = new Map<bigint, string>();
  for (const m of mods) {
    if (!/^\d+$/.test(m.published)) continue;
    const id = BigInt(m.published);
    if (id > 0n && id <= 0xffffffffffffffffn && !pages.has(id))
      pages.set(id, m.id);
  }
  return [...pages.values()];
}

export function setFavorites(fav: string[], ids: string[], add: boolean) {
  const next = new Set(fav);
  for (const id of ids) add ? next.add(id) : next.delete(id);
  return [...next];
}

export function move(ids: string[], pick: string[], target: number) {
  const picked = new Set(pick);
  const keep = ids.filter((x) => !picked.has(x)),
    part = ids.filter((x) => picked.has(x));
  keep.splice(
    Math.max(0, Math.min(Math.round(target) - 1, keep.length)),
    0,
    ...part,
  );
  return keep;
}
// Count crossed rows in the filtered list, then resolve the insertion against
// the complete library so hidden neighbours keep their relative positions.
export function dragOrder(
  ids: string[],
  shown: string[],
  pick: string[],
  anchor: string,
  delta: number,
) {
  const picked = new Set(pick);
  const visible = new Set(shown);
  const rest = ids.filter((id) => !picked.has(id));
  const neighbours = rest.filter((id) => visible.has(id));
  const origin = shown.indexOf(anchor);
  if (!delta || origin < 0 || !neighbours.length) return ids;
  const start = shown.slice(0, origin).filter((id) => !picked.has(id)).length;
  const slot = Math.max(0, Math.min(neighbours.length, start + delta));
  if (slot === start) return ids;
  const down = slot > start;
  const ref = neighbours[down ? slot - 1 : slot];
  return move(ids, pick, rest.indexOf(ref) + (down ? 2 : 1));
}
// Pre-0.1.6 v3 imports sometimes only kept display names in missing.
// Recover unique numeric Workshop references without overwriting later manual edits.
export function recoverLegacy(p: Profile, items: Mod[]): Profile {
  if (
    !p.missing.length ||
    p.original?.version !== 3 ||
    !Array.isArray(p.original.mods)
  )
    return p;
  const original = p.original.mods as {
    name: string;
    enabled?: boolean;
    external_id?: string;
    provider_id?: string;
  }[];
  let reference: Profile;
  try {
    reference = readProfile(p.original, items);
  } catch {
    return p;
  }
  const ids = [...p.ids],
    sources = { ...p.sources };
  const missing = p.missing.filter((name) => {
    const matches = original.filter(
      (m) => m.name === name && m.enabled !== false,
    );
    if (
      matches.length !== 1 ||
      matches[0].provider_id === "manual" ||
      !/^[1-9]\d{0,18}$/.test(matches[0].external_id ?? "")
    )
      return true;
    const id = "s:" + matches[0].external_id;
    const pos = reference.ids.indexOf(id);
    if (pos < 0) return true;
    if (!ids.includes(id)) {
      const next = reference.ids
        .slice(pos + 1)
        .find((key) => ids.includes(key));
      ids.splice(next ? ids.indexOf(next) : ids.length, 0, id);
    }
    sources[id] = reference.sources?.[id] ?? { title: name, version: "" };
    return false;
  });
  return missing.length === p.missing.length
    ? p
    : { ...p, ids, missing, sources };
}
export function readProfile(file: any, items: Mod[]): Profile {
  if (![1, 3].includes(file?.version) || !Array.isArray(file.mods))
    throw Error(tr("请选择官方 v3 方案或 v1 启动配置"));
  const p = blank(
    String(file.name || tr("导入方案"))
      .trim()
      .slice(0, 60) || tr("导入方案"),
  );
  const byGuid = new Map<string, string>();
  for (const m of file.mods) {
    if (!m || typeof m.name !== "string") throw Error(tr("模组条目缺少名称"));
    if (
      file.version === 1 &&
      !["Steam", "mod_local_source"].includes(m.source)
    ) {
      if (m.enabled !== false) p.missing.push(m.name);
      continue;
    }
    const steam =
      m.source === "Steam" ||
      m.provider_id === "steam" ||
      (!!m.external_id && m.provider_id !== "manual");
    const id = String(m.external_id || m.name);
    const exact = items.filter(
      (x) => !steam && !x.steam && x.launch.name === m.name,
    );
    const same = exact.length
      ? exact
      : items.filter((x) => x.steam === steam && x.title === m.name.trim());
    const hit =
      items.find(
        (x) =>
          m.mod_guid &&
          x.guid === m.mod_guid &&
          x.steam === steam &&
          (!steam || !/^\d+$/.test(id) || x.published === id),
      ) ??
      (steam ? items.find((x) => x.steam && x.published === id) : undefined) ??
      (same.length === 1 && !(steam && /^\d+$/.test(id)) ? same[0] : undefined);
    if (hit) {
      (p.libraryOrder ??= []).push(hit.id);
      if (m.enabled !== false) p.ids.push(hit.id);
      if (m.mod_guid) byGuid.set(m.mod_guid, hit.id);
    } else if (steam && /^[1-9]\d{0,18}$/.test(id)) {
      // Preserve the load slot and group mapping while Steam is downloading.
      const key = "s:" + id;
      (p.libraryOrder ??= []).push(key);
      if (m.enabled !== false) p.ids.push(key);
      if (m.mod_guid) byGuid.set(m.mod_guid, key);
      (p.sources ??= {})[key] = {
        title: m.name || id,
        version: typeof m.version === "string" ? m.version : "",
      };
    } else if (m.enabled !== false) p.missing.push(m.name || id);
  }
  p.ids = uniq(p.ids);
  if (p.libraryOrder) p.libraryOrder = uniq(p.libraryOrder);
  p.original = file.version === 3 ? file : undefined;
  const groups = file.studio_groups ?? file.groups;
  if (Array.isArray(groups))
    for (const g of groups) {
      const members = g?.ids ?? g?.mod_guids ?? g?.mods;
      if (!Array.isArray(members) || typeof g.name !== "string") continue;
      const ids = uniq(
        members
          .map((k: any) => byGuid.get(k?.mod_guid ?? k) ?? k)
          .filter(
            (k: any) =>
              items.some((x) => x.id === k) ||
              Object.hasOwn(p.sources ?? {}, k),
          ) as string[],
      );
      if (ids.length) p.groups.push({ name: g.name, ids });
    }
  if (Array.isArray(file.studio_missing))
    p.missing = uniq([
      ...p.missing,
      ...file.studio_missing.filter((x: any) => typeof x === "string"),
    ]);
  return p;
}
export function exportProfile(p: Profile, items: Mod[]) {
  const mods = uniq([
    ...p.ids,
    ...p.groups
      .flatMap((g) => g.ids)
      .filter((id) => items.some((x) => x.id === id)),
  ]).map((id) => {
    const x = items.find((x) => x.id === id);
    if (!x) throw Error(tr("请先处理缺失的模组"));
    const original = p.original?.mods?.find((m: any) =>
      x.steam
        ? m.external_id === x.published
        : !m.external_id && (m.name === x.launch.name || m.name === x.title),
    );
    return {
      ...original,
      mod_guid: x.guid || original?.mod_guid || "",
      provider_id: x.steam ? "steam" : "",
      external_id: x.steam ? x.published : "",
      name: x.steam ? x.title : x.launch.name,
      version: x.version,
      enabled: p.ids.includes(id),
    };
  });
  return {
    ...p.original,
    version: 3,
    name: p.name,
    mods,
    groups: p.original?.groups || [],
    studio_groups: p.groups,
    studio_missing: p.missing,
  };
}
export function conflicts(
  d: Scan,
  p: Profile,
  dependencies: Settings["dependencies"],
) {
  const idx = new Map(d.items.map((m) => [m.id, m]));
  const issues: {
    type: string;
    label: string;
    ids: string[];
    need?: string;
  }[] = [];
  const symbols = new Map<string, string[]>();
  const add = (key: string, id: string) =>
    symbols.set(key, [...(symbols.get(key) || []), id]);
  const enabled = p.ids.flatMap((id) => (idx.has(id) ? [idx.get(id)!] : []));
  const publications = new Map<string, string[]>();
  for (const x of enabled) {
    if (/^[1-9]\d*$/.test(x.published))
      publications.set(x.published, [
        ...(publications.get(x.published) ?? []),
        x.id,
      ]);
    x.symbols.forEach((z) => add(z, x.id));
    if (!x.steam) add(tr("本地标题 · ") + x.launch.name, x.id);
    for (const id of dependencies[x.id] || [])
      if (!p.ids.includes(id))
        issues.push({
          type: "前置",
          label: idx.get(id)?.title || id,
          ids: [x.id],
          need: id,
        });
  }
  for (const [pub, ids] of publications) {
    if (ids.length > 1)
      issues.push({
        type: ids.some((id) => idx.get(id)?.steam)
          ? "本地与工坊版本同时启用"
          : "本地模组共用工坊 ID",
        label: tr("工坊 #") + pub,
        ids,
      });
  }
  for (const [label, ids] of symbols)
    if (ids.length > 1) issues.push({ type: "重复", label, ids });
  for (const [label, entries] of Object.entries(d.collisions)) {
    const ids = p.ids.filter((id) => entries.includes(id));
    if (ids.length > 1) issues.push({ type: "覆盖", label, ids });
  }
  const providers = new Map<string, string[]>();
  const titles = new Set(enabled.map((m) => m.title.toLowerCase()));
  for (const m of d.items) {
    if (
      titles.has(m.title.toLowerCase()) ||
      publications
        .get(m.published)
        ?.some((id) => idx.get(id)?.steam !== m.steam)
    )
      continue;
    for (const z of m.symbols)
      if (z.startsWith("buffs:"))
        providers.set(z, [...(providers.get(z) || []), m.id]);
  }
  for (const m of enabled)
    for (const ref of m.refs) {
      const opts = providers.get(ref);
      if (
        !symbols.has(ref) &&
        opts?.length === 1 &&
        !d.baseBuffs?.includes(ref)
      )
        issues.push({
          type: "疑似前置",
          label: ref,
          ids: [m.id],
          need: opts[0],
        });
    }
  return issues;
}
export function resolveLevel(xp: number, thresholds: number[]) {
  const next = thresholds.findIndex((min) => min > xp);
  return Math.max(0, (next === -1 ? thresholds.length : next) - 1);
}
