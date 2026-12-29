import { afterEach, describe, it, expect } from "vitest";
import {
  category,
  groupReport,
  prefer,
  describe as label,
  type Report,
  type Delta,
  type ImpactFile,
} from "../apps/mod-studio/src/impact";
import { setLanguage } from "../apps/mod-studio/src/i18n";
import { libraryOrder, type Mod } from "../apps/mod-studio/src/model";
const ids = ["l:Δ", "s:90817"];
const path = (name: string, changes: Delta[] = []): ImpactFile => ({
  ids,
  paths: [name, name],
  total: changes.length,
  changes,
  identical: false,
  unreadable: [],
  definition: false,
});
const report = (...items: ImpactFile[]): Report => ({
  items,
  names: { hero_class_name_sparrow: "雀" },
  icons: {},
  skins: {},
  skipped: 0,
});
const slots = {
  kind: "inventory_system_config",
  id: "hero_equipped_trinkets",
  field: "max_slots",
  level: "",
  values: ["5", "9"],
};
afterEach(() => setLanguage("zh-CN"));
describe("functional impact", () => {
  it("groups by hero and providers, separates gameplay, identical files, and unresolved definitions", () => {
    const f = report(
      path("heroes/sparrow/anim/sparrow.sprite.idle.skel"),
      path("heroes/sparrow/sparrow_e/anim/sparrow.sprite.idle.png"),
      path("heroes/sparrow/sparrow.art.darkest"),
      path("heroes/sparrow/sparrow.info.darkest"),
      { ...path("heroes/sparrow/anim/x.atlas"), identical: true },
      { ...path("trinkets/custom.entries.trinkets.json"), definition: true },
    );
    const groups = groupReport(f, []);
    expect(groups).toHaveLength(4);
    const skin = groups.find((g) => g.kind === "appearance")!;
    expect(skin.title).toContain("雀");
    expect(skin.files).toHaveLength(3);
    expect(groups.find((g) => g.kind === "review")!.files[0].definition).toBe(
      true,
    );
    expect(groups.filter((g) => g.kind === "same")).toHaveLength(1);
  });
  it("groups display and slot rules without any filename or title convention", () => {
    const files = report(
      path("inventory/anything.darkest", [slots]),
      path("shared/hero/custom.darkest", [
        {
          ...slots,
          kind: "hero_trinket_grid_layout",
          field: "number_of_columns",
        },
      ]),
    );
    expect(groupReport(files, [])).toHaveLength(1);
    expect(label(slots, {})).toBe("英雄饰品栏 · 槽位上限");
    setLanguage("en");
    expect(label(slots, {})).toBe("Equipped trinkets · Slot limit");
    expect(
      label(
        { ...slots, kind: "combat_skill", field: "dmg", id: "fly" },
        { combat_skill_name_bird_fly: "Flight" },
        "bird",
      ),
    ).toBe("Flight · Damage");
  });
  it("distinguishes hamlet NPCs, monsters, difficulty, localization, unknown and unreadable files", () => {
    expect(
      category(path("campaign/town/buildings/tavern/x.character.png"), {})
        .title,
    ).toContain("酒馆");
    expect(category(path("monsters/bug/bug_c.info.darkest"), {}).kind).toBe(
      "feature",
    );
    expect(category(path("modes/dark/quest.json"), {}).title).toContain("dark");
    expect(category(path("localization/abc.english.loc2"), {}).title).toContain(
      "翻译",
    );
    expect(
      category(
        { ...path("heroes/mage/mage.art.darkest"), unreadable: ["a"] },
        {},
      ).kind,
    ).toBe("review");
    expect(category(path("unknown_mod/thing.custom"), {}).kind).toBe("review");
    expect(category(path("scripts/use.lua"), {}).kind).toBe("review");
  });
  it("retains dependency and duplicate-title checks even without an overlap", () => {
    const groups = groupReport(report(), [
      { type: "前置", label: "Base", ids, need: "core" },
      { type: "疑似前置", label: "buffs:x", ids, need: "extra" },
      { type: "重复", label: "Shared name", ids },
    ]);
    expect(groups.map((g) => g.kind)).toEqual(["required", "review", "review"]);
  });
  it("simulates moving a provider, keeping unrelated order and disabled rows", () => {
    const active = ["zero", ...ids.slice(0, 1), "third", ids[1]];
    const next = prefer(active, ids, ids[1]);
    expect(next).toEqual(["zero", ids[1], ids[0], "third"]);
    expect(prefer(active, ids, "absent")).toBe(active);
    expect(prefer(active, ids, ids[0])).toBe(active);
    const library = ["zero", ids[0], "off", "third", ids[1]];
    expect(
      libraryOrder(
        {
          ids: next,
          libraryOrder: library,
          name: "test",
          groups: [],
          missing: [],
        },
        library.map((id) => ({ id }) as Mod),
      )[2],
    ).toBe("off");
  });
});
