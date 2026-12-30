import { language } from "./i18n";
import { move, uniq, type conflicts } from "./model";

export const t = (zh: string, en: string) => (language() === "en" ? en : zh);
export type Delta = {
  kind: string;
  id: string;
  level: string;
  field: string;
  values: (string | null)[];
};
export type ImpactFile = {
  paths: string[];
  ids: string[];
  definition: boolean;
  identical: boolean;
  variants?: number[];
  unreadable: string[];
  total: number;
  changes: Delta[];
};
export type Report = {
  items: ImpactFile[];
  names: Record<string, string>;
  skipped: number;
  skins: Record<string, string[]>;
  icons: Record<string, Record<string, string>>;
};
export type Issue = ReturnType<typeof conflicts>[number];
export type Kind = "required" | "review" | "appearance" | "feature" | "same";
export type Group = {
  key: string;
  title: string;
  kind: Kind;
  hero?: string;
  ids: string[];
  files: ImpactFile[];
  issues: Issue[];
  hint: string;
};
type Lexicon = Record<string, [string, string]>;
function term(dict: Lexicon, key: string) {
  return Object.hasOwn(dict, key) ? t(...dict[key]) : key;
}
const areas: Lexicon = {
  audio: ["音乐与音效", "Audio"],
  video: ["过场视频", "Cutscenes"],
  fonts: ["字体", "Fonts"],
  localization: ["翻译与文本", "Localization"],
  panels: ["界面面板", "Interface panels"],
  fe_flow: ["主菜单与开局界面", "Main menu & campaign setup"],
  cursors: ["鼠标指针", "Cursors"],
  effects: ["技能与状态效果", "Skill & status effects"],
  fx: ["视觉特效", "Visual effects"],
  overlays: ["界面叠加效果", "Overlays"],
  colours: ["调色与界面颜色", "Color grading & UI colors"],
  loading_screen: ["加载画面", "Loading screens"],
  game_over: ["战役结束画面", "Campaign end"],
  scrolls: ["卷轴与提示", "Scrolls & prompts"],
  monsters: ["怪物", "Monsters"],
  heroes: ["英雄", "Heroes"],
  maps: ["地图", "Maps"],
  dungeons: ["地牢", "Dungeons"],
  props: ["场景物件", "Scenery"],
  curios: ["奇物与互动", "Curios"],
  raid: ["探险界面与规则", "Expeditions"],
  raid_results: ["探险结算", "Expedition results"],
  trinkets: ["饰品属性与限制", "Trinket stats & restrictions"],
  loot: ["战利品与掉落表", "Loot & drop tables"],
  inventory: ["物品与背包", "Inventory"],
  upgrades: ["升级与花费", "Upgrades & costs"],
  campaign: ["战役", "Campaign"],
  shared: ["共用资源", "Shared resources"],
  modes: ["难度与模式", "Game modes"],
  scripts: ["脚本", "Scripts"],
  dlc: ["扩展内容", "DLC"],
  shaders: ["着色器", "Shaders"],
  shaders_d3d11: ["着色器", "Shaders"],
  DME: ["引擎扩展", "Engine extensions"],
};
const systems: Lexicon = {
  buffs: ["增益与减益", "Buffs & debuffs"],
  quirk: ["怪癖与疾病", "Quirks & diseases"],
  trait: ["美德与折磨", "Virtues & afflictions"],
  "rules.json": ["游戏规则与上限", "Rules & limits"],
  "speed.rules.json": ["游戏速度", "Game speed"],
  hero: ["英雄面板", "Hero panel"],
  character: ["角色面板", "Character panel"],
  progression: ["成长与进度", "Progression"],
  starting_save: ["开局存档模板", "Starting save templates"],
  layout: ["界面布局", "Interface layout"],
  tooltip: ["提示框", "Tooltips"],
  name: ["人物名字", "Hero names"],
  quest: ["任务与目标", "Quests & objectives"],
  town_events: ["城镇事件", "Town events"],
  town: ["城镇", "Hamlet"],
  roster: ["名册与等级", "Roster & levels"],
  estate: ["庄园与资源", "Estate & resources"],
  provision: ["补给商店", "Provisions"],
  inventory: ["背包界面", "Inventory UI"],
  heirloom_exchange: ["传家宝兑换", "Heirloom exchange"],
  guild: ["公会", "Guild"],
  abbey: ["修道院", "Abbey"],
  blacksmith: ["铁匠铺", "Blacksmith"],
  camping_trainer: ["生存大师", "Survivalist"],
  graveyard: ["墓园", "Graveyard"],
  nomad_wagon: ["游牧民马车", "Nomad wagon"],
  sanitarium: ["疗养院", "Sanitarium"],
  stage_coach: ["驿站马车", "Stage coach"],
  tavern: ["酒馆", "Tavern"],
  activity_log: ["活动日志", "Activity log"],
  districts: ["区域建筑", "Districts"],
};
const inventory: Lexicon = {
  raid: ["探险背包", "Expedition bag"],
  hero_equipped_trinkets: ["英雄饰品栏", "Equipped trinkets"],
  quest_rewards: ["任务奖励栏", "Quest rewards"],
  provision: ["补给商店", "Provisions"],
  trinket_store: ["饰品商店", "Trinket store"],
  trinket_storage: ["饰品箱", "Trinket storage"],
  loot: ["战利品栏", "Loot window"],
  gold: ["金币", "Gold"],
  gem: ["宝石", "Gems"],
  heirloom: ["传家宝", "Heirlooms"],
  supply: ["补给", "Supplies"],
};
const fields: Lexicon = {
  chances: ["抽取权重", "Roll weight"],
  difficulty: ["难度", "Difficulty"],
  dungeon: ["地区", "Region"],
  data: ["内容", "Contents"],
  cooldown_rounds: ["冷却回合", "Cooldown rounds"],
  weight: ["权重", "Weight"],
  count: ["数量", "Count"],
  table: ["掉落表", "Drop table"],
  is_crit_valid: ["允许暴击", "Can crit"],
  is_knowledgeable: ["已知效果", "Known effect"],
  stat_sub_type_id: ["属性类型", "Stat category"],
  resolve_check_percent: ["美德判定", "Virtue check"],
  rule_type: ["触发条件", "Trigger"],
  rule_data: ["条件参数", "Condition"],
  duration_type: ["持续方式", "Duration type"],
  value: ["数值", "Value"],
  damage: ["伤害", "Damage"],
  speed: ["速度", "Speed"],
  size: ["大小", "Size"],
  id: ["标识", "ID"],
  max_slots: ["槽位上限", "Slot limit"],
  base_stack_limit: ["每格堆叠上限", "Stack limit"],
  use_stack_limits: ["限制堆叠", "Enforce stack limits"],
  number_of_columns: ["显示列数", "Columns"],
  number_of_rows: ["显示行数", "Rows"],
  purchase_gold_value: ["买入价格", "Buy price"],
  sell_gold_value: ["出售价格", "Sell price"],
  price: ["价格", "Price"],
  cost: ["花费", "Cost"],
  quirks_max_positive: ["正面怪癖上限", "Positive quirk limit"],
  quirks_max_negative: ["负面怪癖上限", "Negative quirk limit"],
  quirks_max_locked_positive: [
    "锁定正面怪癖上限",
    "Locked positive quirk limit",
  ],
  quirks_max_locked_negative: [
    "锁定负面怪癖上限",
    "Locked negative quirk limit",
  ],
  resolve_level_thresholds: ["升级经验门槛", "Resolve XP thresholds"],
  atk: ["命中", "Accuracy"],
  dmg: ["伤害", "Damage"],
  crit: ["暴击", "Critical chance"],
  hp: ["生命值", "HP"],
  spd: ["速度", "Speed"],
  prot: ["防御", "Protection"],
  def: ["闪避", "Dodge"],
  launch: ["施放站位", "Launch ranks"],
  target: ["目标站位", "Target ranks"],
  heal: ["治疗", "Healing"],
  effect: ["附加效果", "Effects"],
  targfx: ["目标特效", "Target effect"],
  anim: ["动作", "Animation"],
  icon: ["图标", "Icon"],
  buffs: ["增益", "Buffs"],
  buff_ids: ["增益", "Buffs"],
  duration: ["持续时间", "Duration"],
  stat_type: ["影响属性", "Stat"],
  stat_sub_type: ["属性子类", "Stat subtype"],
  amount: ["数值", "Amount"],
  rarity: ["稀有度", "Rarity"],
  hero_class_requirements: ["职业限制", "Class restrictions"],
  limit: ["数量限制", "Limit"],
  chance: ["概率", "Chance"],
  base_chance: ["基础概率", "Base chance"],
  random_chance: ["随机权重", "Random weight"],
  cooldown: ["冷却", "Cooldown"],
  is_positive: ["正面怪癖", "Positive quirk"],
  is_disease: ["疾病", "Disease"],
  entries: ["掉落内容", "Drop entries"],
  text: ["文本", "Text"],
  pos: ["位置", "Position"],
  start_pos: ["起始位置", "Start position"],
  offset: ["间距", "Spacing"],
  rgba: ["颜色", "Color"],
  type: ["类型", "Type"],
  record: ["条目", "Record"],
  weapon_pos: ["武器位置", "Weapon position"],
  armour_pos: ["护甲位置", "Armor position"],
  number_of_turns_per_round: ["每轮行动数", "Actions per round"],
};
const rows: Lexicon = {
  stats: ["基础属性", "Stats"],
  armour: ["护甲", "Armor"],
  weapon: ["武器", "Weapon"],
  combat_skill: ["战斗技能", "Combat skill"],
  skill: ["怪物技能", "Monster skill"],
  effect: ["效果", "Effect"],
  buffs: ["增益", "Buff"],
  entries: ["饰品", "Trinket"],
  quirks: ["怪癖", "Quirk"],
  hero_trinket_grid_layout: ["饰品栏", "Trinket grid"],
  hero_equipment_layout: ["装备栏", "Equipment"],
  loot_tables: ["掉落表", "Loot table"],
  events: ["城镇事件", "Town event"],
  resistances: ["抗性", "Resistances"],
  inventory_item: ["物品", "Item"],
  inventory_system_config: ["物品栏", "Inventory"],
  text: ["译文", "Translation"],
  colour: ["颜色", "Color"],
};
const resistance: Lexicon = {
  poison: ["腐蚀", "Blight"],
  debuff: ["减益", "Debuff"],
  move: ["位移", "Move"],
  bleed: ["流血", "Bleed"],
  stun: ["眩晕", "Stun"],
  disease: ["疾病", "Disease"],
  trap: ["陷阱", "Trap"],
  death_blow: ["死亡之门", "Death blow"],
};
export function describe(c: Delta, names: Report["names"], hero = "") {
  const k = c.kind,
    id = c.id;
  let label =
    names[
      (
        {
          combat_skill: "combat_skill_name_" + hero + "_",
          skill: "str_monster_skill_",
          entries: "str_inventory_title_trinket",
          quirks: "str_quirk_name_",
        } as Record<string, string>
      )[k] + id
    ] || id;
  if (k.startsWith("inventory_"))
    label = id
      .split("/")
      .map((k) => term(inventory, k))
      .join(" · ");
  const field = c.field.replace(/_resist$/, "");
  const what =
    Object.hasOwn(resistance, field) &&
    (c.kind === "resistances" || field !== c.field)
      ? term(resistance, field) + t("抗性", " resistance")
      : c.field
          .split(".")
          .map((s) => s.replace(/^[^\[]+/, (k) => term(fields, k)))
          .join(" · ");
  const level = !c.level
    ? ""
    : c.level.includes("#")
      ? c.level
      : t("等级 ", "Level ") +
        (k === "combat_skill" && /^\d+$/.test(c.level)
          ? Number(c.level) + 1
          : c.level);
  return [label || term(rows, k), level, what].filter(Boolean).join(" · ");
}
export const importance = (c: Delta) =>
  [
    "max_slots",
    "base_stack_limit",
    "number_of_columns",
    "quirks_max_positive",
    "quirks_max_negative",
    "hp",
    "atk",
    "dmg",
    "targfx",
  ].includes(c.field)
    ? 0
    : Object.hasOwn(fields, c.field)
      ? 1
      : 2;
export function category(file: ImpactFile, names: Report["names"]) {
  const path = file.paths[0],
    parts = path.split("/");
  const [root, family = "", sub = "", fourth = ""] = parts;
  const visual = /\.(png|atlas|skel|jpg|dds|webm|mp4|ttf|otf)$/.test(path);
  let hero: string | undefined;
  let title = term(areas, root),
    kind: Kind = visual ? "appearance" : "feature";
  if (root === "heroes") {
    const skin = visual || path.endsWith(".art.darkest");
    if (skin) hero = family;
    title =
      (names["hero_class_name_" + family] || family) +
      " · " +
      (skin
        ? t("外观与动作", "Skin & actions")
        : t("英雄属性与技能", "Hero stats & skills"));
    if (skin) kind = "appearance";
  } else if (root === "monsters") {
    title +=
      " · " +
      (names["str_monstername_" + family] || family) +
      " · " +
      (visual
        ? t("外观", "Art")
        : path.includes(".brain.")
          ? t("行动逻辑", "AI")
          : t("属性与技能", "Stats & skills"));
  } else if (root === "campaign" && family === "town") {
    const system = sub === "buildings" ? fourth : sub;
    title = term(systems, system || family);
    if (visual)
      title +=
        " · " +
        (path.includes(".character")
          ? t("人物外观", "Character art")
          : t("场景与界面", "Scenery & interface"));
  } else if (root === "dme") {
    title = t("引擎扩展标识重复", "Duplicate engine extension ID");
  } else if (file.changes.some((c) => c.kind === "hero_trinket_grid_layout")) {
    title = term(inventory, "hero_equipped_trinkets");
  } else if (["shared", "scripts", "campaign"].includes(root)) {
    title = term(systems, family) || title;
  } else if (
    root === "dungeons" ||
    root === "maps" ||
    root === "props" ||
    root === "dlc" ||
    root === "modes"
  ) {
    title += " · " + family;
    if (path.includes(".mash.")) title += t(" · 遭遇组合", " · Encounters");
    else if (visual && sub) title += " · " + sub;
  } else if (root === "inventory") {
    const c = file.changes.filter((c) => c.field === "max_slots");
    if (c.length === 1 && c[0].id) title = term(inventory, c[0].id);
    else if (path.endsWith(".items.darkest"))
      title = t("物品堆叠与价格", "Stack limits & prices");
  } else if (root === "panels" && sub === "trinket")
    title = t("饰品图标", "Trinket icons");
  else if (root === "colours" && visual) title = t("画面调色", "Color grading");
  else if (!Object.hasOwn(areas, root))
    title = t("其他资源 · ", "Other resources · ") + root;
  const uncertain =
    file.definition ||
    file.unreadable.length ||
    !Object.hasOwn(areas, root) ||
    /\.(lua|dll|exe|zip|7z|bat|ini|js|py|ps1|cmd)$/.test(path);
  if (uncertain) kind = "review";
  if (file.identical) kind = "same";
  const hint = file.unreadable.length
    ? t("文件无法读取，请重新扫描。", "Unreadable file. Rescan your library.")
    : root === "dme"
      ? t(
          "多个扩展声明同一 ID，请核对启用的版本。",
          "Multiple extensions declare the same ID. Check the enabled versions.",
        )
      : file.definition
        ? t(
            "不同文件定义了同一标识，游戏可能合并这些记录。",
            "Different files define the same ID. The game may merge these records.",
          )
        : file.identical
          ? t("各来源的文件内容完全相同。", "All copies are byte-identical.")
          : uncertain
            ? t(
                "检测到内容不同，无法判断运行时行为。",
                "Content differs. Runtime behavior is unknown.",
              )
            : root === "localization"
              ? t(
                  "按当前语言比较译文，游戏可能合并多个语言包。",
                  "Translations in the selected language. The game may merge language packs.",
                )
              : hero
                ? t(
                    "按皮肤槽分别查找贴图、图集和骨骼。",
                    "Textures, atlases and skeletons are resolved separately per skin slot.",
                  )
                : path.startsWith("scripts/starting_save/")
                  ? t(
                      "同名开局模板由优先级最高的模组提供。启动器将检查文件版本和结构。",
                      "The highest-priority mod supplies each starting template. The launcher checks its version and structure.",
                    )
                  : t(
                      "按方案从上到下比较同路径文件。",
                      "Same-path files in profile priority order.",
                    );
  return { title, hero, kind, hint };
}
export function groupReport(report: Report, issues: Issue[], fallback = false) {
  const map = new Map<string, Group>();
  for (const f of report.items) {
    const info = category(f, report.names);
    const ids = uniq(f.ids);
    const key = JSON.stringify([
      info.kind,
      info.title,
      info.hint,
      [...ids].sort(),
      info.hero,
    ]);
    if (!map.has(key))
      map.set(key, { ...info, key, ids, files: [], issues: [] });
    map.get(key)!.files.push(f);
  }
  for (const issue of issues) {
    if (
      !fallback &&
      (issue.type === "覆盖" ||
        (issue.type === "重复" &&
          !report.skipped &&
          /^(buffs|entries):/.test(issue.label)))
    )
      continue;
    const key = JSON.stringify([issue.type, issue.ids, issue.need]);
    if (!map.has(key))
      map.set(key, {
        key,
        ids: issue.ids,
        title: issue.label,
        kind: issue.type === "前置" ? "required" : "review",
        issues: [],
        files: [],
        hint: issue.type,
      });
    map.get(key)!.issues.push(issue);
  }
  const ranking: Kind[] = [
    "required",
    "review",
    "appearance",
    "feature",
    "same",
  ];
  return [...map.values()].sort(
    (a, b) =>
      ranking.indexOf(a.kind) - ranking.indexOf(b.kind) ||
      Number(!!b.hero) - Number(!!a.hero) ||
      b.files.length - a.files.length,
  );
}
export function prefer(ids: string[], providers: string[], id: string) {
  const start = ids.findIndex((x) => providers.includes(x));
  return start < 0 ||
    !providers.includes(id) ||
    !ids.includes(id) ||
    id === ids[start]
    ? ids
    : move(ids, [id], start + 1);
}
