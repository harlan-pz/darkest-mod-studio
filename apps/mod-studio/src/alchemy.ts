import pool from "../../../docs/饰品词条池/data.json";
import manifest from "../../../mods/RandomTrinkets/dme/manifest.json";

export const { A: affixes, I: bases, tiers, costs, functionChance } = pool;
export const version = manifest.version;
export type Affix = (typeof affixes)[number];
export type Base = (typeof bases)[number];
export function kind(a: Affix) {
  return a.mask === "功能" ? "功能" : a.when === "常驻" ? "常驻" : "条件";
}
export function gate(a: Affix) {
  return pool.gates[a.gate as keyof typeof pool.gates];
}

// Match the compiler's pool precedence, including native and thematic exceptions.
export function eligibility(a: Affix, item: Base) {
  if (item.fun.includes(a.id))
    return item.tags.includes(a.tag) ? "双倍权重" : "功能";
  if (item.nat.includes(a.id)) return "原生";
  if (item.typ.includes(a.id)) return "主题";
  return item.cand.includes(a.id) ? "通用" : "";
}
export function ranges(a: Affix) {
  return pool.B[a.band as keyof typeof pool.B].map((span, tier) => {
    if (!span) return [];
    const sign = tier === 0 ? -a.sign : a.sign;
    return span
      .split("-")
      .map((v) => Number(v) * sign)
      .sort((a, b) => a - b);
  });
}
export function matches(query: string, ...fields: string[]) {
  return fields.join(" ").toLowerCase().includes(query.trim().toLowerCase());
}
