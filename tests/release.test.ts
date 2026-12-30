import { expect, it } from "vitest";
import {
  blank,
  readProfile,
  recoverLegacy,
  libraryOrder,
  compareMods,
  type Mod,
  type Settings,
  type Slot,
} from "../apps/mod-studio/src/model";
import { portable, decode } from "../apps/mod-studio/src/portable";
import { evidence } from "../apps/mod-studio/src/sorting";
import {
  snapshot,
  changedMods,
  skippedIds,
  loadAlert,
} from "../apps/mod-studio/src/health";
import { diagnosticFile } from "../apps/mod-studio/src/Diagnostics";
import type { Report } from "../apps/mod-studio/src/LaunchChecks";

const items = ["1", "2", "3"].map(
  (n) =>
    ({
      id: "s:" + n,
      title: "title" + n,
      steam: true,
      published: n,
      version: "1",
      guid: "g" + n,
      launch: { source: "Steam", name: n },
      revision: n,
    }) as Mod,
);
const ids = items.map((m) => m.id);
const p = {
  ...blank("order"),
  ids: ["s:1", "s:3"],
  libraryOrder: ids,
  locked: ["s:2"],
  groups: [{ name: "secret", ids: ["s:2"] }],
  before: [["s:2", "s:3"] as [string, string]],
  cover: "s:2",
};
it("recovers missing references in previously saved v3 imports without guessing ambiguous names", () => {
  const original = {
    version: 3,
    mods: items.map((m) => ({
      name: m.title,
      external_id: m.published,
      provider_id: "steam",
    })),
  };
  const broken = { ...p, original, missing: ["title2", "other"] };
  expect(recoverLegacy(broken, [])).toMatchObject({ ids, missing: ["other"] });
  expect(
    recoverLegacy(
      {
        ...broken,
        original: {
          ...original,
          mods: [...original.mods, { name: "title2", external_id: "99" }],
        },
      },
      [],
    ).ids,
  ).toEqual(p.ids);
});
it("round-trips disabled positions, GUIDs, pins and rules with a partial library", () => {
  const partial = [items[0], items[2]];
  const second = decode(portable(p, items), partial);
  const copy = portable(second, partial);
  expect(copy.mods[1].guid).toBe("g2");
  const result = decode(copy, items);
  expect(libraryOrder(result, items)).toEqual(ids);
  expect(result).toMatchObject(p);
});
it("shares enabled rows without disabled names or references", () => {
  const order = portable(p, items, "enabled");
  expect(order.mods.map((m) => m.id)).toEqual(p.ids);
  expect(JSON.stringify(order)).not.toMatch(/s:2|title2|secret/);
  expect(decode(order, items).ids).toEqual(p.ids);
});
it.each([1, 3])("v%i keeps unresolved Workshop IDs until rescan", (version) => {
  const file = {
    version,
    mods: items.map((m) =>
      version === 1
        ? m.launch
        : {
            name: m.title,
            external_id: m.published,
            provider_id: "steam",
            mod_guid: m.guid,
          },
    ),
  };
  const partial = [items[0], items[2]];
  const imported = readProfile(file, partial);
  expect(imported.ids).toEqual(ids);
  expect(imported.missing).toEqual([]);
  const slot = { mods: items.map((x) => x.launch) } as Slot;
  expect(
    compareMods(slot, imported, new Map(partial.map((x) => [x.id, x]))).missing,
  ).toBe(1);
  expect(
    compareMods(slot, imported, new Map(items.map((x) => [x.id, x]))).unchanged,
  ).toBe(true);
});
it("preserves original rules after offline installation, including renamed copies", () => {
  const orig = { ...blank("x"), ids: ["s:3219206082", "s:3265025229"] };
  const aliases = { "s:3219206082": "l:large", "s:3265025229": "l:patch" };
  const local = decode(portable(orig, []), [], aliases);
  const again = decode(portable(local, []), []);
  const automatic = (profile: typeof local) =>
    evidence(profile, new Map(), undefined, {} as Settings).map((e) => e.pair);
  expect(automatic(again)).toEqual([["l:patch", "l:large"]]);
  expect(automatic({ ...again, before: [["l:large", "l:patch"]] })).toEqual([]);
  expect(automatic({ ...again, ids: [...again.ids, orig.ids[0]] })).toEqual([]);
  expect(
    automatic({
      ...blank("legacy"),
      ids: ["l:Workshop-3219206082", "l:Workshop-3265025229"],
    }),
  ).toEqual([["l:Workshop-3265025229", "l:Workshop-3219206082"]]);
  expect(
    automatic({
      ...orig,
      ids: ["s:1689234891", "s:1739294836", "s:2115544857"],
    }),
  ).toHaveLength(2);
});
it("offers translation priority only as an opt-in suggestion", () => {
  const map = new Map(
    items.map((x) => [
      x.id,
      {
        ...x,
        title: x.id === "s:1" ? "汉化补丁" : x.title,
        fileCount: x.id === "s:1" ? 1 : 20,
      },
    ]),
  );
  const report = {
    items: [
      {
        paths: ["localization/chinese.loc2"],
        ids: p.ids,
        unreadable: [],
        changes: [],
        identical: false,
        definition: false,
        total: 0,
      },
    ],
    names: {},
    icons: {},
    skins: {},
    skipped: 0,
  };
  const row = evidence(p, map, report, {} as Settings)[0];
  expect(row.hint).toEqual(p.ids);
  expect(row.automatic).toBeFalsy();
  expect(
    evidence(p, map, report, { useSuggestions: false } as Settings)[0].hint,
  ).toBeUndefined();
});
it("separates changes from first launches and disabled mods", () => {
  const map = new Map(items.map((x) => [x.id, x]));
  const before = snapshot(ids, map);
  expect(changedMods(p, map)).toHaveLength(0);
  expect(changedMods(p, map, before)).toHaveLength(0);
  const after = new Map(
    items.map((x) => [
      x.id,
      { ...x, revision: "9", version: x.id === "s:3" ? "2" : "1" },
    ]),
  );
  expect(changedMods(p, after, before)).toHaveLength(2);
  expect(changedMods(p, after, before)[1]).toContain("1 → 2");
});
it(" distinguishes profile skips from DME evidence and omits private identifiers", () => {
  const report: Report = {
    finished: true,
    failed: false,
    incomplete: false,
    expected: 25,
    profile: { applied: 6, skipped: ["'1689234891' (Steam)"] },
    actual: null,
    persisted: null,
    errors: { count: 1, messages: { "C:/Users/Someone/example.txt": 1 } },
  };
  expect(loadAlert(report)).toContain("6 / 25");
  expect(skippedIds(report)).toEqual(["s:1689234891"]);
  report.actual = {
    matched: false,
    count: 5,
    missing: [items[0].launch],
    extra: [],
  };
  expect(skippedIds(report)).toEqual(["s:1"]);
  expect(loadAlert(report)).toContain("5 / 25");
  const text = diagnosticFile(
    {
      report,
      index: 0,
      account: 1234567,
      estate: "Secret",
      plan: "Private",
      time: 1,
      ids,
      issues: [],
    },
    items,
  );
  expect(text).not.toMatch(/Secret|Private|Someone|1234567/);
  expect(text).toContain("title1");
});
