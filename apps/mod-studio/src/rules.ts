import { tr } from "./i18n";
export type Rules = {
  estate: string;
  mode: string;
  skipRoad: boolean;
  unlockBuildings: boolean;
  dlc: string[];
  options: Record<string, boolean | string>;
};
export const modes: Record<string, string> = {
  radiant: "明耀",
  base: "极暗",
  new_game_plus: "狱火",
  bloodmoon: "血月",
};
export const court = "crimson_court";
export const contentNames: Record<string, string> = {
  musketeer: "火枪手",
  shieldbreaker: "破盾者",
  color_of_madness: "疯狂之色",
  crimson_court: "猩红庭院",
  districts: "地区建筑",
  flagellant: "苦修者",
  fires_edge: "Fire’s Edge",
  duelist: "决斗家",
  runaway: "逃亡者",
  arena_mp: "屠夫马戏团",
};
export const general: Record<string, string> = {
  quest_select_warnings: "任务警告",
  provision_warnings: "启程警告",
  deck_based_stage_coach: "可装载驿站马车",
  curio_tracker: "奇物互动提示",
};
export const advanced: Record<string, string> = {
  corpses: "怪物残留尸骸",
  stall_penalty: "战斗拖延惩罚",
  deaths_door_recovery_debuffs: "重创减益",
  retreats_can_fail: "战斗中撤退可能失败",
  multiplied_enemy_crits: "敌方标准暴击倍率",
};
export const isHard = (mode: string) =>
  mode === "bloodmoon" || mode === "new_game_plus";
const defaults = {
  ...Object.fromEntries(Object.keys(advanced).map((k) => [k, true])),
  town_events: "normal",
  never_again: "strict",
};
export function newRules(installed: string[] = []): Rules {
  return {
    mode: "base",
    estate: "Darkest",
    skipRoad: false,
    unlockBuildings: false,
    dlc: [...new Set(installed)],
    options: {
      ...Object.fromEntries(Object.keys(general).map((k) => [k, true])),
      dd_mode: true,
      ...defaults,
    },
  };
}
export function setMode(r: Rules, mode: string): Rules {
  const dlc =
    mode === "bloodmoon"
      ? [...new Set([...r.dlc, court])]
      : mode === "new_game_plus"
        ? r.dlc.filter((k) => k !== court)
        : r.dlc;
  const radiant = mode === "radiant";
  return {
    ...r,
    mode,
    dlc,
    options: {
      ...r.options,
      ...defaults,
      dd_mode: !radiant,
      never_again: radiant ? "permissive" : "strict",
    },
  };
}
export function setOption(
  r: Rules,
  id: string,
  value: boolean | string,
): Rules {
  if (
    !(id in general) &&
    (isHard(r.mode) || (id !== "dd_mode" && r.options.dd_mode))
  )
    return r;
  return {
    ...r,
    options: {
      ...r.options,
      ...(id === "dd_mode" && value ? defaults : {}),
      [id]: value,
    },
  };
}
export function openingSummary(r: Rules) {
  return [
    r.estate,
    tr(modes[r.mode]),
    r.dlc.length + tr(" 项 DLC"),
    r.skipRoad ? tr("跳过老路") : tr("从老路开始"),
    r.unlockBuildings ? tr("开局解锁全部设施") : tr("设施正常解锁"),
  ].join(" · ");
}
