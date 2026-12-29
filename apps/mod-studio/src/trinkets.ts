import { language, tr } from "./i18n";
import type { Scan } from "./model";
import { contentNames } from "./rules";
import { triggers } from "./trinketNotes";

export type Trinket = {
  key: string;
  name: string;
  source: string;
  file: string;
  modded: boolean;
  icon: boolean;
  heroes: string[];
  rarity: string;
  visual: string | null;
  effect: string;
  conflicts?: Record<string, unknown[]>;
  bonus: string | null;
  set: Record<string, unknown> | null;
  raw: {
    id: string;
    rarity: string;
    origin_dungeon?: string;
    hero_class_requirements?: string[];
    buffs?: string[];
    limit?: number;
    price?: number;
    shard?: number;
    set_id?: string;
    quest_uses?: number;
    trigger_limit?: number;
    transform_on_quest_complete?: string;
    transform_on_wearer_killed?: string;
    transform_on_trigger_limit_exhausted?: string;
    transform_on_quest_complete_chance?: number;
  };
};
export type Drop = {
  kind: "plot" | "loot" | "quest" | "flashback" | "start" | "wagon";
  source: string;
  file: string;
  code: string;
  item?: string;
  rarity?: string;
  amount?: number;
  title?: string;
  area?: string;
  level?: number;
  length?: number;
  weight?: number;
  total?: number;
};
export type Book = { entries: Trinket[]; drops: Drop[]; warnings: string[] };
export const l = (zh: string, en: string) => (language() === "en" ? en : zh);
export const sourceName = (data: Scan, id: string) =>
  id === "base"
    ? l("游戏本体", "Base game")
    : data.items.find((m) => m.id === id)?.title || tr(contentNames[id] || id);
const labels: Record<string, [string, string]> = {
  crypts: ["遗迹", "Ruins"],
  weald: ["荒野", "Weald"],
  warrens: ["兽窟", "Warrens"],
  cove: ["海湾", "Cove"],
  courtyard: ["庭院", "Courtyard"],
  darkestdungeon: ["极暗地牢", "Darkest Dungeon"],
  farmstead: ["农庄", "Farmstead"],
  town: ["小镇", "Town"],
  T: ["常规战利品", "Regular loot"],
  T_COLLECTOR: ["收集者", "Collector"],
  T_ANTIQ_CAMP: ["古董商人扎营", "Antiquarian camping"],
  T_MADMAN: ["疯子", "Madman"],
  T_INCURSIONSACK: ["入侵战利品袋", "Invasion sack"],
  T_COURTIER: ["廷臣", "Courtier"],
  SHAMBLER: ["蹒跚怪", "Shambler"],
  T_ANCESTOR: ["先祖饰品池", "Ancestral pool"],
  T_CC: ["猩红宫廷套装", "Court set pool"],
  T_COURTYARD: ["庭院战利品", "Courtyard loot"],
  THING_TRINKET: ["星空怪", "Thing from the Stars"],
  MILDRED_KEY_1: ["米尔德里德", "Mildred"],
  TINKER_BOX_RANDOM_TRINKET: ["修补匠工具箱", "Tinker Box"],
  CRAFTWORKS_TRINKET: ["工坊", "Craftworks"],
  CRAFTWORKS_TRINKET_CC: ["工坊 · 庭院", "Craftworks · Court"],
  RW_KINDLE_ASH: ["逃离者 · 生火", "Runaway · Kindle"],
  plot_crow_trinket: ["尖叫魔任务", "Shrieker quest"],
};
export function label(k: string) {
  return Object.hasOwn(labels, k) ? l(...labels[k]) : k;
}
export function inScope(data: Scan, scope: string) {
  const slot = data.slots.find((s) => s.steam && scope === "slot" + s.index);
  const active = new Set([
    "base",
    ...(slot?.rules?.dlc || []),
    ...data.items
      .filter((m) =>
        slot?.mods.some(
          (x) => x.name === m.launch.name && x.source === m.launch.source,
        ),
      )
      .map((m) => m.id),
  ]);
  const allows = (src: string) =>
    slot ? active.has(src) : scope === "base" ? src === "base" : true;
  return {
    entry: (x: Trinket) => {
      if (scope === "backer") return x.raw.rarity === "kickstarter";
      if (scope === "all") return true;
      if (x.raw.rarity === "kickstarter") return false;
      if (scope === "mods") return x.modded;
      if (slot)
        return (
          allows(x.source) &&
          (!x.raw.hero_class_requirements?.length ||
            x.raw.hero_class_requirements.some(
              (c) => !Object.hasOwn(contentNames, c) || active.has(c),
            ))
        );
      return !x.modded && allows(x.source);
    },
    drop: (x: Trinket, d: Drop) =>
      allows(d.source) &&
      (d.source === x.source || !/^([ls]):/.test(d.source)) &&
      (d.item ? d.item === x.raw.id : !!d.rarity && d.rarity === x.raw.rarity),
  };
}
const transforms = [
  "transform_on_quest_complete",
  "transform_on_trigger_limit_exhausted",
  "transform_on_wearer_killed",
] as const;
export function changes(x: Trinket, entries: Trinket[], reverse = false) {
  return transforms.flatMap((key, i) => {
    const matches = entries.filter(
      (y) =>
        x.modded === y.modded &&
        (!x.modded || x.source === y.source) &&
        (reverse ? y.raw[key] === x.raw.id : x.raw[key] === y.raw.id),
    );
    return matches.map((y) => {
      const p = (reverse ? y : x).raw.transform_on_quest_complete_chance;
      const trigger = [
        l("完成任务", "Quest complete"),
        l("次数耗尽", "Charges spent"),
        l("佩戴者阵亡", "Wearer dies"),
      ][i];
      return (
        trigger +
        (i === 0 && p != null ? " " + Math.round(p * 100) + "%" : "") +
        (reverse ? " ← " : " → ") +
        y.name
      );
    });
  });
}
export function effects(x: Trinket) {
  const extra =
    !x.modded && Object.hasOwn(triggers, x.raw.id)
      ? l(...triggers[x.raw.id])
      : "";
  return [
    ...x.effect
      .split(" · ")
      .map((t) => t.trim())
      .filter((t) => t && !t.startsWith("upgrade_discount ")),
    extra,
    x.raw.quest_uses
      ? l("可用任务次数 ", "Quest uses ") + x.raw.quest_uses
      : "",
    x.raw.trigger_limit ? l("触发次数 ", "Charges ") + x.raw.trigger_limit : "",
  ].filter(Boolean);
}
export function dropText(d: Drop) {
  const where = [
    d.area && label(d.area),
    (d.level &&
      (
        {
          1: l("学徒", "Apprentice"),
          3: l("老兵", "Veteran"),
          5: l("冠军", "Champion"),
          6: l("极暗", "Darkest"),
        } as Record<number, string>
      )[d.level]) ||
      (d.level ? "Lv." + d.level : ""),
    d.length &&
      [null, l("短", "Short"), l("中", "Medium"), l("长", "Long")][d.length],
  ]
    .filter(Boolean)
    .join(" · ");
  const name =
    d.kind === "plot"
      ? d.title && d.title !== d.code
        ? d.title
        : label(d.code)
      : d.kind === "quest"
        ? l("任务奖励", "Quest reward")
        : d.kind === "wagon"
          ? l("游牧民马车", "Nomad Wagon")
          : d.kind === "start"
            ? l("开局发放", "Starting item")
            : d.kind === "flashback"
              ? l("完成破盾者梦魇", "Complete Shieldbreaker nightmare") +
                " " +
                (Number(d.code.split("_").at(-1)) + 1 || d.code)
              : label(d.code);
  return [
    name,
    where,
    d.amount && d.amount > 1 ? "×" + d.amount : "",
    d.total
      ? l("权重 ", "Weight ") + d.weight + " / " + Number(d.total.toFixed(4))
      : d.kind === "quest" && d.weight !== 1
        ? l("配置值 ", "Value ") + d.weight
        : "",
  ]
    .filter(Boolean)
    .join(" · ");
}
export function matches(x: Trinket, q: string) {
  const text = [
    x.name,
    ...x.heroes,
    x.rarity,
    x.visual,
    x.file,
    ...effects(x),
    x.bonus,
    JSON.stringify(x.raw),
  ]
    .join(" ")
    .toLowerCase();
  return q
    .toLowerCase()
    .trim()
    .split(/\s+/)
    .every((word) => text.includes(word));
}
