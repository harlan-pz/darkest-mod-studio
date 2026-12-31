import { it, expect, describe } from "vitest";
import {
  arrange,
  evidence,
  parseRules,
  type Pair,
  community,
} from "../apps/mod-studio/src/sorting";
import {
  orderOnly,
  portable,
  decode,
  versionChanges,
} from "../apps/mod-studio/src/portable";
import {
  blank,
  libraryOrder,
  type Mod,
  type Settings,
} from "../apps/mod-studio/src/model";
import type { Report } from "../apps/mod-studio/src/impact";
const mod = (id: string, title = id) =>
  ({
    id,
    title,
    version: "1",
    steam: id.startsWith("s:"),
    published: id.slice(2),
    fileCount: 10,
    description: "",
  }) as Mod;
const items = ["s:1", "s:2", "l:mine", "s:4", "l:other"].map((x) => mod(x));
const profile = {
  ...blank("A"),
  ids: ["s:1", "l:mine", "s:4"],
  locked: ["s:4"],
  before: [["s:1", "s:4"] as Pair],
  groups: [{ name: "Group", ids: ["s:1", "s:2"] }],
  libraryOrder: ["s:1", "s:2", "l:mine", "s:4", "l:other"],
  note: "Notes",
  cover: "s:1",
};
describe("stable priorities", () => {
  it("leaves unconstrained order and disabled rows alone", () => {
    const ids = arrange(profile.ids, [["s:4", "s:1"]], ["l:mine"]).ids;
    expect(ids).toEqual(["s:4", "l:mine", "s:1"]);
    expect(libraryOrder({ ...profile, ids }, items)).toEqual([
      "s:4",
      "s:2",
      "l:mine",
      "s:1",
      "l:other",
    ]);
    expect(arrange(profile.ids, [["x", "s:4"]], []).ids).toEqual(profile.ids);
  });
  it("returns a cycle witness and never applies a partial result", () => {
    const ids = ["A", "B", "C", "D"];
    const result = arrange(
      ids,
      [
        ["A", "B"],
        ["C", "A"],
        ["B", "C"],
        ["C", "D"],
      ],
      [],
    );
    expect(result.ids).toEqual(ids);
    expect(new Set(result.cycle)).toEqual(new Set(ids.slice(0, 3)));
    expect(arrange(ids, [["D", "A"]], ["A"]).blocked).toBe("A");
  });
  it("reserves all predecessors needed before a pin", () => {
    expect(
      arrange(
        ["X", "Y", "P", "A", "B"],
        [
          ["B", "P"],
          ["A", "B"],
        ],
        ["P"],
      ).ids,
    ).toEqual(["A", "B", "P", "X", "Y"]);
  });
  it("honours every feasible combination of pins in small DAGs", () => {
    const ids = ["a", "b", "c", "d"];
    const paths: Pair[] = [
      ["d", "b"],
      ["d", "c"],
      ["d", "a"],
      ["b", "c"],
      ["b", "a"],
      ["c", "a"],
    ];
    function perm(xs: string[]): string[][] {
      return xs.length
        ? xs.flatMap((x) =>
            perm(xs.filter((k) => k !== x)).map((row) => [x, ...row]),
          )
        : [[]];
    }
    const orders = perm(ids);
    for (let n = 0; n < 64; n++)
      for (let l = 0; l < 16; l++) {
        const edges = paths.filter((_, i) => n & (1 << i)),
          locks = ids.filter((_, i) => l & (1 << i));
        const ok = (r: string[]) =>
          locks.every((x) => ids.indexOf(x) === r.indexOf(x)) &&
          edges.every(([a, b]) => r.indexOf(a) < r.indexOf(b));
        const got = arrange(ids, edges, locks);
        if (orders.some(ok)) expect(ok(got.ids)).toBe(true);
        else expect(got.blocked).toBeTruthy();
      }
  });
  it("user rules override shared priorities without implying dependencies", () => {
    const [a, b] = community[0],
      p = { ...profile, ids: [b, a], before: [] };
    expect(evidence(p, new Map(), undefined, {} as Settings)[0].pair).toEqual([
      a,
      b,
    ]);
    expect(
      evidence(
        { ...p, before: [[b, a]] },
        new Map(),
        undefined,
        {} as Settings,
      ),
    ).toEqual([]);
    expect(() => parseRules([["l:a", "s:99"]])).toThrow();
  });
  it("does not decide competing skins or identical bytes", () => {
    const mods = new Map(items.map((x) => [x.id, x]));
    const f = {
      paths: ["heroes/a.png"],
      ids: ["s:1", "s:4"],
      unreadable: [],
      changes: [],
    };
    const rows = (identical: boolean) =>
      evidence(
        { ...profile, before: [] },
        mods,
        { items: [{ ...f, identical,definition:false,total:0 }],names:{},icons:{},skins:{},skipped:0 } satisfies Report,
        {} as Settings,
      );
    expect(rows(true)).toEqual([]);
    expect(rows(false)[0].automatic).toBeFalsy();
    expect(rows(false)[0].hint).toBeUndefined();
  });
});
describe("portable order", () => {
  it("round trips disabled rows, rules, cover, notes and groups", () => {
    const json = portable(profile, items);
    const back = decode(JSON.parse(JSON.stringify(json)), items);
    expect(back).toMatchObject(profile);
    expect(JSON.stringify(json)).not.toContain("path");
  });
  it("retains missing Workshop positions, restores on scan, and flags version differences", () => {
    const json = portable(profile, items);
    const back = decode(json, items.slice(1));
    expect(back.ids).toEqual(profile.ids);
    expect(libraryOrder(back, items)).toEqual(profile.libraryOrder);
    expect(
      versionChanges(back, new Map([["s:1", { ...items[0], version: "2" }]])),
    ).toHaveLength(1);
  });
  it("maps portable local names and offline aliases in all metadata", () => {
    const back = decode(portable(profile, items), [mod("l:moved", "l:mine")], {
      "s:1": "l:Workshop-1",
    });
    expect(back.ids).toEqual(["l:Workshop-1", "l:moved", "s:4"]);
    expect(back.groups[0].ids[0]).toBe(back.ids[0]);
    expect(back.before![0][0]).toBe(back.cover);
    const moved = decode(portable(profile, items), [mod("l:mine", "unrelated")]);
    expect(moved.ids).not.toContain("l:mine");
    expect(moved.sources?.[moved.ids[1]].title).toBe("l:mine");
  });
  it("keeps same-title entries distinct before and after installation", () => {
    const mods = [mod("l:a", "Same"), mod("l:b", "Same"), mod("s:1", "Same")];
    const source = { ...blank("Same"), ids: mods.map(m => m.id) };
    const input = portable(source, mods);
    const aliases = {"l:a":"l:a", "l:b":"l:b", "s:1":"l:Workshop-1"};
    const expected = Object.values(aliases);
    expect(decode(input, mods.slice(0,1), aliases).ids).toEqual(expected);
    const result=decode(input, [mods[0],mod("l:b","Same [b]"),mod("l:Workshop-1","Same [Workshop-1]")],aliases);
    expect(result.ids).toEqual(expected);
    expect(result.sources?.["l:b"].title).toBe("Same [b]");
    expect(result.sources?.["l:Workshop-1"].workshop).toBe("s:1");
    expect(decode(input,mods.slice(0,1)).ids).toEqual(source.ids);
  });
  it("folds repeated IDs but keeps separate IDs for the same name", () => {
    const source = {...profile, ids:["l:mine","l:mine","s:4"]};
    const order=portable(source,items);
    expect(order.ids).toEqual(["l:mine","s:4"]);
    expect(decode(order,items).ids).toEqual(order.ids);
  });
  it("reads orders beyond ten thousand entries",()=>{
    const mods=Array.from({length:10002},(_,i)=>mod("l:mod-"+i));
    const input=portable({...blank("Large"),ids:mods.map(m=>m.id)},mods);
    expect(decode(input,mods).ids).toEqual(input.ids);
  });
  it("reorders only shared rows and retains private mods and disabled states", () => {
    const incoming = { ...blank("B"), ids: ["s:4", "s:2", "s:1"] };
    const result = orderOnly(profile, incoming, items);
    expect(result.libraryOrder).toEqual([
      "s:4",
      "s:2",
      "l:mine",
      "s:1",
      "l:other",
    ]);
    expect(result.ids).toEqual(["s:4", "l:mine", "s:1"]);
    expect(result.name).toBe("A");
  });
  it("rejects unknown IDs and invalid structures, reads legacy launch files", () => {
    expect(() =>
      decode({ ...portable(profile, items), ids: ["s:99"] }, items),
    ).toThrow();
    expect(
      decode({ version: 1, mods: [{ name: "1", source: "Steam" }] }, items).ids,
    ).toEqual(["s:1"]);
  });
});
