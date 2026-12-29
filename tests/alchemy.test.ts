import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import {
  affixes,
  bases,
  kind,
  ranges,
  eligibility,
  matches,
  functionChance,
} from "../apps/mod-studio/src/alchemy";

test("codex follows the shipping DMELOOT4 tier bounds and every built-in pool", () => {
  const file = readFileSync("mods/RandomTrinkets/dme/affixes.bin");
  const settings = readFileSync(
    "mods/RandomTrinkets/dme/config/settings.lua",
    "utf8",
  );
  expect(Number(settings.match(/eventChance\s*=\s*(\d+)/)?.[1])).toBe(
    functionChance * 100,
  );
  expect(file.toString("ascii", 0, 8)).toBe("DMELOOT4");
  expect([file.readUInt16LE(8), file.readUInt16LE(10)]).toEqual([
    affixes.length,
    bases.length,
  ]);
  let offset = 52;
  const id = () => file.toString("utf8", offset, file.indexOf(0, offset));
  for (const a of affixes) {
    expect(id()).toBe(a.id);
    expect(affixes[file[offset + 72]].id).toBe(a.family);
    const expected = ranges(a).flatMap((row) => [row[0] ?? 0, row.at(-1) ?? 0]);
    expect(expected).toEqual(
      Array.from({ length: 12 }, (_, i) => file.readInt8(offset + 76 + i)),
    );
    offset += 94;
  }
  for (const b of bases) {
    expect(id()).toBe(b.id);
    offset += 202;
    const types = ["", "原生", "主题", "通用", "功能", "双倍权重"];
    expect(affixes.map((a) => types.indexOf(eligibility(a, b)))).toEqual([
      ...file.subarray(offset, offset + affixes.length),
    ]);
    offset += affixes.length + bases.length;
  }
  expect(offset).toBe(file.length);
});
test("signed ranges, missing tiers, reverse search and special effects", () => {
  const pick = (id: string) => affixes.find((a) => a.id === id)!;
  expect(ranges(pick("stress"))[0].every((x) => x > 0)).toBe(true);
  expect(ranges(pick("stress"))[5].every((x) => x < 0)).toBe(true);
  expect(ranges(pick("spd"))[1]).toEqual([]);
  expect(ranges(pick("finish"))).toEqual([[], [], [], [-2], [-3], [-4]]);
  expect(affixes.filter((a) => kind(a) === "功能")).toHaveLength(6);
  expect(matches(" Focus_RING ", "专注戒指", "focus_ring")).toBe(true);
  expect(matches("队友", pick("aid").when)).toBe(true);
});
