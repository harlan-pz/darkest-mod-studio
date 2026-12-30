import { it, expect } from "vitest";
import {
  loadoutDiff,
  findDiagnosticOwner,
  selectDlc,
  libraryState,
} from "../apps/mod-studio/src/workflow";
import { blank, type Slot, type Mod } from "../apps/mod-studio/src/model";
import { reportText } from "../apps/mod-studio/src/Diagnostics";

const mod = (n: string) =>
  ({
    id: "s:" + n,
    folder: n,
    title: "Steam " + n,
    launch: { name: n, source: "Steam" },
    steam: true,
  }) as Mod;
const items = ["1", "2", "3", "4"].map(mod);
const slot = {
  index: 2,
  token: "tag",
  steam: true,
  mods: items.slice(0, 3).map((m) => m.launch),
  backups: [],
} as Slot;
const map = new Map(items.map((m) => [m.id, m]));
it("分别显示增删、未匹配和相对顺序变更", () => {
  const diff = loadoutDiff(
    slot,
    {
      ...blank("A"),
      ids: ["s:4", "s:3", "s:1", "s:404"],
      missing: ["missing"],
    },
    map,
  );
  expect(diff.moved.map((row) => row.name)).toEqual(["Steam 3", "Steam 1"]);
  expect(diff.removed.map((row) => row.id)).toEqual(["s:2"]);
  expect(diff.added.map((row) => row.id)).toEqual(["s:4"]);
  expect(diff.missing.map((row) => row.name)).toEqual(["missing", "s:404"]);
  expect(
    loadoutDiff(slot, { ...blank("B"), ids: ["s:4", "s:1", "s:3"] }, map).moved,
  ).toEqual([]);
});
it("DLC 批量操作保留难度限制", () => {
  const ids = ["color_of_madness", "crimson_court"];
  expect(selectDlc(ids, "bloodmoon", false)).toEqual(["crimson_court"]);
  expect(selectDlc(ids, "new_game_plus", true)).toEqual(["color_of_madness"]);
  expect(selectDlc(ids, "base", true)).toEqual(ids);
  expect(selectDlc(ids, "radiant", false)).toEqual([]);
});
it("从完整工坊路径或跳过消息定位，忽略不明确的记录", () => {
  expect(
    findDiagnosticOwner(
      "F:\\steamapps\\workshop\\content\\262060\\3\\modfiles.txt",
      items,
    )?.id,
  ).toBe("s:3");
  expect(findDiagnosticOwner("'4' (Steam)", items)?.id).toBe("s:4");
  expect(findDiagnosticOwner("failed: 1234", items)).toBeUndefined();
  expect(
    findDiagnosticOwner("workshop/content/262060/33/a", items),
  ).toBeUndefined();
});
it("报告带上启动时的列表和缺项，不暴露账号或槽位指纹", () => {
  const text = reportText(
    {
      account: 999888777,
      index: 2,
      time: 1,
      estate: "Old",
      plan: "Preset",
      issues: [],
      ids: ["s:1", "s:2"],
      report: {
        expected: 2,
        finished: true,
        incomplete: false,
        failed: false,
        actual: {
          count: 1,
          matched: false,
          missing: [items[1].launch],
          extra: [],
        },
        profile: null,
        persisted: null,
        previousToken: "token-a",
        errors: { count: 1, messages: { pirouette: 1 } },
      },
    },
    items,
  );
  expect(text).toContain("Steam 2");
  expect(text).toContain("1/2");
  expect(text).toContain("pirouette");
  expect(text).not.toMatch(/999888777|token-a/);
});
it("本地偏好不可用时默认进入完整模组列表", () =>
  expect(libraryState("unavailable").tab).toBe("全部"));
