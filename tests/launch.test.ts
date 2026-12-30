import { expect, it } from "vitest";
import { summary, type Report } from "../apps/mod-studio/src/LaunchChecks";

it("游戏应用清单和存档都不能代替实际挂载验证", () => {
  const ok = { matched: true, count: 25, missing: [], extra: [] };
  const report: Report = {
    expected: 25,
    finished: false,
    failed: false,
    incomplete: false,
    actual: null,
    persisted: ok,
    profile: { applied: 25, skipped: [] },
    errors: { count: 0, messages: {} },
  };
  expect(summary(report)).toContain("未核实");
  expect(summary({ ...report, actual: ok })).toContain("25 / 25");
  expect(
    summary({
      ...report,
      actual: ok,
      finished: true,
      failed: true,
      exitCode: 1,
    }),
  ).toContain("游戏退出码 1");
  expect(
    summary({
      ...report,
      actual: ok,
      finished: true,
      failed: true,
      exitCode: -1,
    }),
  ).toContain("异常退出");
  expect(summary({ ...report, actual: { ...ok, matched: false } })).toContain(
    "实际挂载与方案不一致",
  );
  expect(
    summary({ ...report, actual: ok, persisted: { ...ok, matched: false } }),
  ).toContain("存档列表与方案不一致");
  expect(
    summary({
      ...report,
      actual: ok,
      errors: { count: 2, messages: { bad: 2 } },
    }),
  ).toContain("游戏报错");
  expect(summary({ ...report, failed: true, incomplete: true })).toContain(
    "开局未完成",
  );
});
