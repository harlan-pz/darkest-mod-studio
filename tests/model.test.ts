import { describe, it, expect } from "vitest";
import { resolveLevel } from "../apps/mod-studio/src/model";

it("英雄等级按战役的决心经验门槛即时换算", () => {
  const base = [0, 2, 8, 14, 24, 36, 48];
  expect(
    [0, 1, 2, 7, 8, 47, 48, 9999].map((xp) => resolveLevel(xp, base)),
  ).toEqual([0, 0, 1, 1, 2, 5, 6, 6]);
  expect(resolveLevel(7, [0, 2, 7, 13, 21, 29, 40])).toBe(2);
  expect(resolveLevel(24, [0, 25, 40])).toBe(0);
});
import {
  newRules,
  setMode,
  setOption,
  court,
  openingSummary,
} from "../apps/mod-studio/src/rules";

describe("战役开局", () => {
  it("空槽全选已安装 DLC，保留难度限制，各槽的勾选相互独立", () => {
    const installed = [court, "color_of_madness", "arena_mp"];
    const first = newRules([...installed, court]);
    expect(first.dlc).toEqual(installed);
    expect(setMode(first, "new_game_plus").dlc).toEqual(installed.slice(1));
    first.dlc.pop();
    expect(newRules(installed).dlc).toEqual([
      court,
      "color_of_madness",
      "arena_mp",
    ]);
  });
  it("跳过老路与开局解锁设施互相独立，切换难度不串改开关", () => {
    expect(newRules()).toMatchObject({
      skipRoad: false,
      unlockBuildings: false,
    });
    for (const skipRoad of [true, false])
      for (const unlockBuildings of [true, false]) {
        const r = setMode(
          { ...newRules(), skipRoad, unlockBuildings },
          "bloodmoon",
        );
        expect(r).toMatchObject({ skipRoad, unlockBuildings });
        expect(openingSummary(r)).toContain(
          skipRoad ? "跳过老路" : "从老路开始",
        );
        expect(openingSummary(r)).toContain(
          unlockBuildings ? "开局解锁全部设施" : "设施正常解锁",
        );
      }
  });
  it("血月联动庭院，狱火移除庭院，两者都锁定高级规则", () => {
    const initial = {
      ...newRules(),
      dlc: ["districts", court],
      skipRoad: true,
    };
    const blood = setMode(initial, "bloodmoon");
    expect(blood.dlc).toEqual(["districts", court]);
    expect(openingSummary(blood)).toContain("血月 · 2 项 DLC · 跳过老路");
    const fire = setMode(blood, "new_game_plus");
    expect(fire.dlc).toEqual(["districts"]);
    for (const r of [fire, blood]) {
      expect(setOption(r, "dd_mode", false)).toBe(r);
      expect(setOption(r, "town_events", "off")).toBe(r);
      expect(setOption(r, "curio_tracker", false).options.curio_tracker).toBe(
        false,
      );
    }
  });
  it("恢复默认重置高级设置，切换明耀保留通用设置", () => {
    const base = setOption(newRules(), "quest_select_warnings", false);
    expect(setOption(base, "corpses", false)).toBe(base);
    const edit = setOption(setOption(base, "dd_mode", false), "corpses", false);
    expect(edit.options.corpses).toBe(false);
    expect(setOption(edit, "dd_mode", true)).toEqual(base);
    expect(setMode(edit, "radiant").options).toMatchObject({
      dd_mode: false,
      never_again: "permissive",
      corpses: true,
      quest_select_warnings: false,
    });
  });
});
import {
  Mod,
  Scan,
  blank,
  conflicts,
  exportProfile,
  readProfile,
  reconcileEnabled,
  initial,
  campaignName,
  compareMods,
  defaultSlot,
  steamHint,
  forgetCampaign,
  renameLocalId,
  launchProfile,
  slotId,
  Slot,
  dragOrder,
  changeEnabled,
  libraryOrder,
  moveDisabledToEnd,
  menuTargets,
  assignGroup,
  workshopTargets,
  setFavorites,
  toggle,
  move,
  fromSave,
} from "../apps/mod-studio/src/model";
const mod = (id: string, title: string): Mod => ({
  id,
  title,
  folder: id,
  version: "1.0",
  published: id.slice(2),
  steam: id.startsWith("s:"),
  guid: "guid-" + id,
  tags: [],
  heroes: [],
  description: "",
  path: "",
  cats: [],
  imageCount: 0,
  fileCount: 0,
  size: 0,
  symbols: [],
  refs: [],
  launch: id.startsWith("s:")
    ? { source: "Steam", name: id.slice(2) }
    : { source: "mod_local_source", name: title },
});
const items = [
  mod("s:123", "同名"),
  mod("l:other", "同名"),
  mod("l:abc", "三"),
];
const profile = {
  ...blank("示例"),
  ids: ["l:abc", "s:123", "l:other"],
  groups: [{ name: "常用", ids: ["s:123", "l:other"] }],
};
const data: Scan = {
  items,
  collisions: { "heroes/a": ["l:other", "s:123"] },
  account: 0,
  game: "",
  home: "",
  workshop: "",
  notes: [],
  official: [],
  slots: [],
};
describe("campaign launcher", () => {
  const steam: Slot = {
    index: 0,
    steam: true,
    mods: [items[0].launch, items[1].launch],
    token: "steam",
    estate: "Darkest",
    backups: [],
    date: "2026-12-26 10:20:00",
  };
  const local: Slot = {
    ...steam,
    steam: false,
    mods: [items[2].launch],
    token: "local",
    date: "2026-12-27 10:20:00",
  };
  const free: Slot = {
    steam: true,
    index: 1,
    empty: true,
    token: "empty",
    mods: [],
    backups: [],
  };
  const scan = { ...data, account: 77, slots: [steam, local, free] };
  const prefs = { ...initial(scan), profiles: [profile], active: profile.name };
  const index = new Map(items.map((m) => [m.id, m]));
  it("distinguishes client, login and save discovery failures from a usable empty slot", () => {
    const environment = {
      client: true,
      running: true,
      workshop: false,
      manual: false,
    };
    const ready = { ...scan, environment, slots: [free] };
    expect(steamHint(ready).tip).toBe("");
    expect(steamHint({ ...ready, slots: [] }).label).toBe("存档目录不可用");
    expect(steamHint({ ...ready, account: 0 }).label).toBe("未识别 Steam 账号");
    expect(
      steamHint({ ...ready, environment: { ...environment, running: false } })
        .label,
    ).toBe("Steam 未启动");
    expect(
      steamHint({ ...ready, environment: { ...environment, client: false } })
        .label,
    ).toBe("未找到 Steam");
  });
  it("opens the last selection, otherwise picks the latest readable save or an empty slot", () => {
    expect(defaultSlot(scan)).toBe("steam-77-0");
    expect(defaultSlot(scan, "local-0")).toBe("steam-77-0");
    expect(defaultSlot({ ...scan, slots: [local] })).toBe("");
    expect(defaultSlot(scan, "steam-77-0")).toBe("steam-77-0");
    expect(
      defaultSlot({ ...scan, slots: [{ ...local, error: "unsafe" }, free] }),
    ).toBe("steam-77-1");
    expect(defaultSlot({ ...scan, slots: [] })).toBe("");
  });
  it("drops only the removed slot's alias and binding", () => {
    const settings = {
      ...prefs,
      bindings: { "steam-77-0": "main", "steam-42-0": "other" },
      aliases: { "steam-77-0": "alias", "steam-77-2": "keep" },
    };
    expect(forgetCampaign(settings, "steam-77-0")).toEqual({
      bindings: { "steam-42-0": "other" },
      aliases: { "steam-77-2": "keep" },
    });
    expect(settings.bindings["steam-77-0"]).toBe("main");
  });
  it("distinguishes a campaign alias across accounts and local slots", () => {
    const named = { ...prefs, aliases: { [slotId(steam, 77)]: "第一周目" } };
    expect(campaignName(steam, named, 77)).toBe("第一周目");
    expect(campaignName(steam, named, 42)).toBe("Darkest");
    expect(campaignName(local, named, 77)).toBe("Darkest");
  });
  it("resumes an unbound campaign in its own order while new slots use the editor selection", () => {
    const saved = launchProfile(steam, prefs, scan);
    expect(saved.ids).toEqual(["s:123", "l:other"]);
    expect(compareMods(steam, saved, index).unchanged).toBe(true);
    expect(launchProfile(free, prefs, scan)).toBe(profile);
    const bound = { ...prefs, bindings: { "steam-77-0": profile.name } };
    expect(launchProfile(steam, bound, scan)).toBe(profile);
    expect(launchProfile(local, bound, scan).ids).toEqual(["l:abc"]);
  });
  it("空槽关闭全部模组后忽略未匹配名称，原方案和旧档仍保留缺失检查", () => {
    const skin = "【Example】 Hero Skin";
    const imported = readProfile(
      { version: 3, mods: [{ name: skin }, { name: "三" }] },
      items,
    );
    const order = libraryOrder(imported, items);
    const off = {
      ...imported,
      ...changeEnabled(order, imported.ids, ["l:abc"], false),
    };
    const settings = {
      ...prefs,
      profiles: [off],
      active: off.name,
      bindings: { [slotId(steam, scan.account)]: off.name },
    };
    const plan = launchProfile(free, settings, scan);
    expect(plan).toMatchObject({ name: off.name, ids: [], missing: [] });
    expect(compareMods(free, plan, index).missing).toBe(0);
    expect(off.missing).toEqual([skin]);
    expect(launchProfile(steam, settings, scan).missing).toEqual([skin]);
    const enabled = launchProfile(
      free,
      { ...settings, profiles: [imported] },
      scan,
    );
    expect(compareMods(free, enabled, index).missing).toBe(1);
  });
  it("空槽保留已启用但尚未下载的工坊 ID", () => {
    const pending = { ...profile, ids: ["s:404"] };
    const plan = launchProfile(free, { ...prefs, profiles: [pending] }, scan);
    expect(plan.ids).toEqual(["s:404"]);
    expect(compareMods(free, plan, index).missing).toBe(1);
  });
  it("旧档关联方案中已启用的唯一同名本地模组不再重复报缺失", () => {
    const title = "【Example】 Hero Skin";
    const skin = { ...mod("l:skin", title + " "), title };
    const library = [...items, skin];
    const linked = { ...steam, index: 4, mods: [items[0].launch, skin.launch] };
    const unbound = { ...steam, index: 2, mods: [skin.launch] };
    const preset = {
      ...blank("示例方案"),
      ids: [items[0].id, skin.id],
      missing: [title],
    };
    const saved = {
      ...prefs,
      active: preset.name,
      profiles: [preset],
      bindings: { [slotId(linked, scan.account)]: preset.name },
    };
    const d = { ...scan, saved, items: library, slots: [linked, unbound] };
    const settings = initial(d);
    const map = new Map(library.map((m) => [m.id, m]));
    for (const slot of d.slots) {
      const plan = launchProfile(slot, settings, d);
      expect(plan.missing).toEqual([]);
      expect(compareMods(slot, plan, map).unchanged).toBe(true);
    }
    expect(settings.profiles[0].ids).toEqual(preset.ids);
    expect(preset.missing).toEqual([title]);
    expect(fromSave(library, linked).missing).toEqual([]);
    expect(
      fromSave(library, { ...linked, mods: [{ ...skin.launch, name: title }] })
        .ids,
    ).toEqual([skin.id]);
  });
  it("只消除已启用且可唯一匹配的旧名称，不猜测同名项、来源或工坊 ID", () => {
    const p = {
      ...blank("旧方案"),
      ids: ["l:abc"],
      missing: ["三 ", "别的模组"],
    };
    expect(reconcileEnabled(p, [])).toBe(p);
    const off = { ...p, ids: ["l:other"] };
    expect(reconcileEnabled(off, items)).toBe(off);
    for (const duplicate of [mod("l:copy", "三"), mod("s:321", "三")])
      expect(reconcileEnabled(p, [...items, duplicate])).toBe(p);
    const steamOnly = { ...p, ids: ["s:321"] };
    expect(reconcileEnabled(steamOnly, [mod("s:321", "三")])).toBe(steamOnly);
    const original = {
      version: 3,
      mods: [{ name: "三", provider_id: "steam", external_id: "404" }],
    };
    expect(reconcileEnabled({ ...p, original }, items).missing).toEqual(
      p.missing,
    );
    const result = reconcileEnabled({ ...p, ids: ["s:404", ...p.ids] }, items);
    expect(result.missing).toEqual(["别的模组"]);
    expect(result.ids).toEqual(["s:404", "l:abc"]);
    expect(compareMods(steam, result, index).missing).toBe(2);
    expect(reconcileEnabled(result, items)).toBe(result);
  });
  it("requires confirmation for order or membership changes and detects missing mods", () => {
    expect(
      compareMods(steam, { ...profile, ids: ["l:other", "s:123"] }, index),
    ).toMatchObject({ unchanged: false, reordered: true });
    expect(
      compareMods(steam, { ...profile, ids: ["l:abc", "l:other"] }, index),
    ).toMatchObject({ added: 1, removed: 1, unchanged: false });
    expect(compareMods(steam, profile, new Map())).toMatchObject({
      missing: 3,
      unchanged: false,
    });
  });
});
describe("模组库右键菜单", () => {
  it("批量加入已有组，保留原成员顺序，去重并清理变空的旧组", () => {
    const groups = [
      { name: "来源", ids: ["a", "b"] },
      { name: "目标", ids: ["c", "d"] },
      { name: "清空", ids: ["e"] },
    ];
    const selected = ["e", "a", "d", "a"];
    const next = assignGroup(groups, "目标", selected);
    expect(next).toEqual([
      { name: "来源", ids: ["b"] },
      { name: "目标", ids: ["c", "d", "e", "a"] },
    ]);
    expect(assignGroup(next, "目标", selected)).toEqual(next);
    expect(groups[0].ids).toEqual(["a", "b"]);
  });
  it("新建分组接收混合启停项，原方案顺序与启用状态不变", () => {
    const order = ["a", "b", "c"];
    const old = {
      ids: ["b"],
      libraryOrder: order,
      groups: [{ name: "原组", ids: ["b"] }],
    };
    const next = {
      ...old,
      groups: assignGroup(old.groups, "新组", ["a", "b"]),
    };
    expect(next.groups).toEqual([{ name: "新组", ids: ["a", "b"] }]);
    expect(next.ids).toEqual(["b"]);
    expect(next.libraryOrder).toEqual(order);
    expect(old.groups[0].ids).toEqual(["b"]);
  });
  it("混选批量启停只修改所选项，完整顺序不变", () => {
    const order = ["a", "b", "c", "d"];
    const keys = ["c", "a"];
    expect(changeEnabled(order, ["a", "b"], keys, true)).toEqual({
      libraryOrder: order,
      ids: ["a", "b", "c"],
    });
    expect(changeEnabled(order, ["a", "b"], keys, false)).toEqual({
      libraryOrder: order,
      ids: ["b"],
    });
  });
  it("右键选区外只操作当前项，选区内仅操作仍在结果里的模组", () => {
    const selected = ["l:abc", "s:123", "hidden"];
    expect(menuTargets(items, selected, items[1])).toEqual([items[1]]);
    expect(menuTargets(items, selected, items[2])).toEqual([
      items[0],
      items[2],
    ]);
  });
  it("工坊页面按有效的数字 ID 去重，也识别带工坊 ID 的本地模组", () => {
    const extra = [
      "00123",
      "0",
      "-1",
      "12e2",
      "18446744073709551616",
      "456",
    ].map((published) => ({ ...mod("l:" + published, "本地"), published }));
    expect(workshopTargets([...items, ...extra])).toEqual(["s:123", "l:456"]);
    expect(workshopTargets(items.slice(1))).toEqual([]);
  });
  it("混合收藏可批量补全或移除，不影响选区外的收藏", () => {
    const fav = ["l:other", "s:123"];
    const keys = ["s:123", "l:abc"];
    expect(setFavorites(fav, keys, true)).toEqual([...fav, "l:abc"]);
    expect(setFavorites(fav, keys, false)).toEqual(["l:other"]);
    expect(fav).toEqual(["l:other", "s:123"]);
  });
  it("混选置顶、置底或移动保留原有次序和启用状态", () => {
    const order = ["a", "b", "c", "d", "e"];
    const keys = ["d", "b"];
    expect(move(order, keys, 1)).toEqual(["b", "d", "a", "c", "e"]);
    expect(move(order, keys, order.length)).toEqual(["a", "c", "e", "b", "d"]);
    const next = move(order, keys, 2);
    expect(next).toEqual(["a", "b", "d", "c", "e"]);
    const enabled = new Set(["a", "c", "d"]);
    expect(next.filter((id) => enabled.has(id))).toEqual(["a", "d", "c"]);
  });
});
describe("模组库顺序", () => {
  it("未启用置低仅整理一次，保留两组各自的顺序和缺失项优先级", () => {
    const ids = ["l:abc", "missing", "s:123"];
    const active = new Set(ids);
    const order = ["l:other", "l:abc", "missing", "s:500", "s:123"];
    const sorted = moveDisabledToEnd(order, active);
    expect(sorted).toEqual([...ids, "l:other", "s:500"]);
    expect(order[0]).toBe("l:other");
    expect(moveDisabledToEnd(sorted, active)).toBe(sorted);
    expect(moveDisabledToEnd(order, new Set())).toBe(order);
    expect(moveDisabledToEnd(ids, active)).toBe(ids);
    expect(changeEnabled(sorted, ids, ["l:abc"], false).libraryOrder).toEqual(
      sorted,
    );
  });
  it("单项开关、批量开关和重开方案保留原行与加载顺序", () => {
    const start = libraryOrder(profile, items);
    expect(start).toEqual(profile.ids);
    const off = changeEnabled(start, profile.ids, ["s:123"], false);
    expect(off.ids).toEqual(["l:abc", "l:other"]);
    const reopened = JSON.parse(JSON.stringify({ ...profile, ...off }));
    expect(libraryOrder(reopened, items)).toEqual(start);
    const none = changeEnabled(start, off.ids, off.ids, false);
    expect(none.libraryOrder).toEqual(start);
    expect(
      changeEnabled(start, none.ids, [...profile.ids].reverse(), true).ids,
    ).toEqual(profile.ids);
  });
  it("拖动未启用行只调整列表位置，后续启用才计入优先级", () => {
    const enabled = ["l:abc", "l:other"];
    const next = dragOrder(profile.ids, profile.ids, ["s:123"], "s:123", 1);
    const saved = { ...profile, ids: enabled, libraryOrder: next };
    expect(libraryOrder(saved, items)).toEqual(["l:abc", "l:other", "s:123"]);
    expect(
      launchProfile(
        {
          index: 0,
          steam: true,
          empty: true,
          mods: [],
          backups: [],
          token: "empty",
        },
        { ...initial(data), active: saved.name, profiles: [saved] },
        data,
      ).ids,
    ).toEqual(enabled);
    expect(changeEnabled(next, enabled, ["s:123"], true).ids).toEqual(next);
  });
  it("数字调整优先级保留未启用位置，扫描追加新模组并保留缺失提示", () => {
    const p = {
      ...profile,
      libraryOrder: profile.ids,
      ids: ["l:other", "l:abc", "missing"],
    };
    expect(libraryOrder(p, [...items, mod("s:500", "新模组")])).toEqual([
      "l:other",
      "s:123",
      "l:abc",
      "missing",
      "s:500",
    ]);
    expect(
      libraryOrder(
        p,
        items.filter((m) => m.id !== "s:123"),
      ),
    ).toEqual(p.ids);
  });
});
describe("profiles", () => {
  it("can star and unstar a row without editing its profile", () => {
    const fav = toggle([], profile.ids[1]);
    expect(fav).toEqual(["s:123"]);
    expect(toggle(fav, "s:123")).toEqual([]);
    expect(profile.ids).toEqual(["l:abc", "s:123", "l:other"]);
  });
  it("projects filtered drops onto the full order and ignores disabled rows", () => {
    const ids = ["a", "b", "c", "d", "e", "f"];
    const shown = ["b", "d", "e", "disabled"];
    expect(dragOrder(ids, shown, ["b"], "b", 1)).toEqual([
      "a",
      "c",
      "d",
      "b",
      "e",
      "f",
    ]);
    expect(dragOrder(ids, shown, ["e"], "e", -12)).toEqual([
      "a",
      "e",
      "b",
      "c",
      "d",
      "f",
    ]);
    expect(dragOrder(ids, shown, ["b"], "b", 80)).toEqual([
      "a",
      "c",
      "d",
      "e",
      "b",
      "f",
    ]);
    expect(dragOrder(ids, shown, ["e"], "e", 1)).toBe(ids);
  });
  it("keeps multi-row previews stable and cancels without editing the source", () => {
    const ids = ["a", "b", "c", "d", "e", "f"];
    const pick = ["d", "b"];
    expect(dragOrder(ids, ids, pick, "b", 2)).toEqual([
      "a",
      "c",
      "e",
      "b",
      "d",
      "f",
    ]);
    expect(dragOrder(ids, ids, pick, "d", -2)).toEqual([
      "b",
      "d",
      "a",
      "c",
      "e",
      "f",
    ]);
    expect(dragOrder(ids, ids, pick, "b", 0)).toBe(ids);
    expect(ids).toEqual(["a", "b", "c", "d", "e", "f"]);
  });
  it("preserves group membership, source and load order in v3", () => {
    const p = readProfile(exportProfile(profile, items), items);
    expect(p.ids).toEqual(profile.ids);
    expect(p.groups).toEqual(profile.groups);
  });
  it("distinguishes a Workshop ID from a local title when loading a save", () => {
    const slot = {
      steam: true,
      token: "hash",
      index: 0,
      mods: items.map((x) => x.launch),
      backups: [],
    };
    expect(fromSave(items, slot).ids).toEqual(items.map((x) => x.id));
    expect(initial({ ...data, slots: [slot], account: 7 }).slot).toBe(
      "steam-7-0",
    );
  });
  it("can prepare an empty preset without a campaign", () =>
    expect(initial(data).profiles[0].ids).toEqual([]));
  it("never enables a disabled or missing item", () => {
    const p = readProfile(
      {
        version: 3,
        mods: [{ name: "missing" }, { name: "三", enabled: false }],
      },
      items,
    );
    expect(p.ids).toEqual([]);
    expect(p.missing).toEqual(["missing"]);
  });
  it("moves selected rows as one block and preserves priority", () => {
    const ids = ["b", "d", "c", "e", "a"];
    expect(move(ids, ["a", "c"], 1)).toEqual(["c", "a", "b", "d", "e"]);
    expect(move(ids, ["b", "c"], 50)).toEqual(["d", "e", "a", "b", "c"]);
    expect(move(ids, ["c"], 2)).toEqual(["b", "c", "d", "e", "a"]);
  });
  it("reports overlaps only for active mods in priority order", () => {
    expect(conflicts(data, profile, {})).toEqual([
      { type: "覆盖", label: "heroes/a", ids: ["s:123", "l:other"] },
    ]);
    expect(conflicts(data, { ...profile, ids: ["l:other"] }, {})).toHaveLength(
      0,
    );
  });
  it("distinguishes required dependencies and inferred buff providers from vanilla", () => {
    const a = { ...items[0], refs: ["buffs:b", "buffs:base"] },
      b = { ...items[2], symbols: ["buffs:b", "buffs:base"] };
    const result = conflicts(
      { ...data, items: [a, b], baseBuffs: ["buffs:base"] },
      { ...profile, ids: [a.id] },
      { [a.id]: [b.id] },
    );
    expect(result.map((x) => x.type)).toEqual(["前置", "疑似前置"]);
  });
  it("preserves exact titles and remaps the local ID throughout settings", () => {
    const m = mod("l:hero", " Hero ");
    m.title = "Hero";
    expect(readProfile({ version: 1, mods: [m.launch] }, [m]).ids).toEqual([
      m.id,
    ]);
    const s = initial(data);
    s.profiles = [
      {
        ...profile,
        ids: [m.id],
        libraryOrder: [m.id],
        locked: [m.id],
        before: [[m.id, "s:123"]],
        groups: [{ name: "g", ids: [m.id] }],
        cover: m.id,
        sources: { [m.id]: { title: m.title, version: "1" } },
      },
    ];
    s.dependencies = { [m.id]: ["s:123"], "s:456": [m.id] };
    s.fav = [m.id];
    const next = renameLocalId(s, m.id, "l:new");
    expect(JSON.stringify(next)).not.toContain(m.id);
    expect(next.dependencies["s:456"]).toEqual(["l:new"]);
    expect(next.profiles[0].sources?.["l:new"].title).toBe("Hero");
    expect(s.profiles[0].ids).toEqual([m.id]);
  });
  it("distinguishes inactive copies, shared metadata and dual activation", () => {
    const a = { ...items[1], refs: ["buffs:b"], published: "123" },
      b = { ...items[0], symbols: ["buffs:b"] },
      c = { ...items[2], published: "123" };
    const check = (ids: string[]) =>
      conflicts({ ...data, items: [a, b, c] }, { ...profile, ids }, {}).map(
        (i) => i.type,
      );
    expect(check([a.id])).toEqual([]);
    expect(check([a.id, b.id])).toEqual(["本地与工坊版本同时启用", "覆盖"]);
    expect(check([a.id, c.id])).toEqual(["本地模组共用工坊 ID"]);
  });
  it("rejects bad imports", () =>
    expect(() => readProfile({ version: 2, mods: [] }, items)).toThrow());
  it("retains disabled members without enabling them after export", () => {
    const p = { ...profile, ids: ["s:123"] };
    const copy = readProfile(exportProfile(p, items), items);
    expect(copy.groups).toEqual(p.groups);
    expect(copy.ids).toEqual(p.ids);
  });
  it("never substitutes a different Workshop ID or an unknown source by title", () => {
    expect(
      readProfile(
        {
          version: 3,
          mods: [{ name: "同名", provider_id: "steam", external_id: "456" }],
        },
        items,
      ).ids,
    ).toEqual(["s:456"]);
    expect(
      readProfile(
        { version: 1, mods: [{ name: "三", source: "unknown" }] },
        items,
      ).missing,
    ).toEqual(["三"]);
  });
});
import {
  blocked,
  quirkDiff,
  type QuirkBook,
} from "../apps/mod-studio/src/quirks";

it("怪癖互斥、唯一、上限和锁定校验，并生成跨英雄确认明细", () => {
  const q = {
    kind: "positive" as const,
    name: "坚韧",
    source: "原版",
    effect: "生命",
    cantLock: false,
    unique: false,
    conflicts: ["n"],
  };
  const b: QuirkBook = {
    entries: {
      a: q,
      n: { ...q, kind: "negative", conflicts: [] },
      b: { ...q, unique: true },
      c: { ...q, cantLock: true },
      d: { ...q, slots: 2 },
    },
    limits: { positive: 2, locked_positive: 1 },
  };
  const other = new Set(["b"]);
  expect(blocked(b, { a: false }, "d", other)).toContain("位置不足");
  expect(blocked(b, { a: true }, "n", other)).toContain("互斥");
  expect(blocked(b, { a: true }, "b", other)).toContain("其他英雄");
  expect(blocked(b, { a: true, b: false }, "b", other, true)).toContain("已满");
  expect(blocked(b, { a: true }, "a", other, true)).toBe("");
  expect(blocked(b, { c: false }, "c", other, true)).toContain("不允许");
  expect(
    quirkDiff(b, { a: false, n: true }, { a: true, b: false }, "甲 · ").map(
      (d) => [d.from, d.to],
    ),
  ).toEqual([
    ["未锁定", "已锁定"],
    ["已锁定", "无"],
    ["无", "未锁定"],
  ]);
});

import {
  diagnostic,
  language,
  setLanguage,
  subscribeLanguage,
  tr,
} from "../apps/mod-studio/src/i18n";

it("切换语言只影响显示，保留用户名称、存档规则与诊断中的路径", () => {
  const initial = language();
  const seen: string[] = [];
  const stop = subscribeLanguage(() => seen.push(language()));
  const rules = { ...newRules(), estate: "设置", skipRoad: true };
  const before = structuredClone(rules);
  try {
    setLanguage("en");
    expect(tr("设置")).toBe("Settings");
    expect(tr("自定义模组")).toBe("自定义模组");
    expect(diagnostic("模组/设置 · 缺少 project.xml")).toBe(
      "模组/设置 · Missing project.xml",
    );
    expect(diagnostic("无法添加或锁定该怪癖：夜行")).toBe(
      "Cannot add or lock this quirk: 夜行",
    );
    expect(openingSummary(rules)).toContain("Skip the Old Road");
    expect(openingSummary(rules).startsWith("设置 · ")).toBe(true);
    setLanguage("unknown");
    expect(language()).toBe("en");
    setLanguage("zh-CN");
    expect(tr("设置")).toBe("设置");
    expect(diagnostic("缺少 project.xml")).toBe("缺少 project.xml");
    expect(openingSummary(rules)).toContain("跳过老路");
    expect(seen).toEqual(["en", "zh-CN"]);
    expect(rules).toEqual(before);
  } finally {
    stop();
    setLanguage(initial);
  }
});
