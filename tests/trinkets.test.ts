import { expect, it } from "vitest";
import type { Scan } from "../apps/mod-studio/src/model";
import {
  changes,
  dropText,
  effects,
  inScope,
  matches,
  type Trinket,
  type Drop,
} from "../apps/mod-studio/src/trinkets";
import { builds } from "../apps/mod-studio/src/trinketNotes";

const ring: Trinket = {
  key: "base/focus_ring",
  name: "专注戒指",
  source: "base",
  file: "base.entries.trinkets.json",
  modded: false,
  icon: true,
  heroes: [],
  rarity: "非常稀有",
  visual: null,
  effect: "精准 +10 · 闪避 -8",
  bonus: null,
  set: null,
  raw: {
    id: "focus_ring",
    rarity: "very_rare",
    buffs: ["TRINKET_focus_ring_ACC_BUFF"],
  },
};
const launch = { source: "Steam", name: "123" };
const data = {
  items: [{ launch, id: "s:123" }],
  slots: [
    {
      steam: true,
      index: 1,
      mods: [launch],
      rules: { dlc: ["crimson_court"] },
    },
  ],
} as Scan;
const rule: Drop = {
  kind: "loot",
  source: "base",
  file: "loot/loot.json",
  code: "T",
  level: 3,
  rarity: "very_rare",
  weight: 2,
  total: 130,
};
it("按变量名、增益、效果和多关键词检索", () => {
  expect(matches(ring, "FOCUS_RING 精准")).toBe(true);
  expect(matches(ring, "acc_buff")).toBe(true);
  expect(matches(ring, "focus_ring 速度")).toBe(false);
});
it("区分战役、职业依赖、众筹和模组来源", () => {
  const mod = { ...ring, modded: true, source: "s:123" };
  const backer = { ...ring, raw: { ...ring.raw, rarity: "kickstarter" } };
  const dlc = { ...ring, source: "crimson_court" };
  const cross = {
    ...dlc,
    raw: { ...dlc.raw, hero_class_requirements: ["duelist"] },
  };
  const items = [ring, mod, backer, dlc, cross];
  expect(items.filter(inScope(data, "base").entry)).toEqual([ring]);
  expect(items.filter(inScope(data, "slot1").entry)).toEqual([ring, mod, dlc]);
  expect(items.filter(inScope(data, "backer").entry)).toEqual([backer]);
  expect(items.filter(inScope(data, "official").entry)).toEqual([
    ring,
    dlc,
    cross,
  ]);
  expect(items.filter(inScope(data, "mods").entry)).toEqual([mod]);
});
it("指定奖励与品级权重分别关联，过滤未启用来源", () => {
  const { drop } = inScope(data, "slot1");
  expect(drop(ring, rule)).toBe(true);
  expect(drop(ring, { ...rule, item: "another" })).toBe(false);
  expect(drop(ring, { ...rule, source: "duelist" })).toBe(false);
  expect(drop(ring, { ...rule, source: "l:other" })).toBe(false);
  expect(dropText(rule)).toContain("2 / 130");
  expect(dropText(rule)).not.toContain("%");
});
it("追溯进化及消耗并隔离同名模组定义", () => {
  const t = {
    ...ring,
    raw: {
      id: "before",
      rarity: "rare",
      transform_on_quest_complete: "focus_ring",
      transform_on_quest_complete_chance: 0.5,
      trigger_limit: 6,
    },
  };
  const rows = [ring, t, { ...t, modded: true, source: "s:123" }];
  expect(changes(ring, rows, true)).toHaveLength(1);
  expect(changes(t, rows)[0]).toContain("50%");
  expect(effects(t).at(-1)).toContain("6");
  expect(builds.find((b) => b.hero[1] === "Shieldbreaker")?.requires).toBe(
    "shieldbreaker",
  );
});
