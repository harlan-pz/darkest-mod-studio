import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { it, expect } from "vitest";
import {
  PackReview,
  checkPlan,
  sizeText,
  TransferWork,
  type Plan,
} from "./PackReview";

const GiB = 2 ** 30;
const plan: Plan = {
  ticket: 1,
  full: true,
  regular: { count: 240000, bytes: 16 * GiB, largest: 2 * GiB, metadata: 0 },
  optional: { count: 2, bytes: 4096, largest: 3072, metadata: 0 },
  examples: ["Example · localization/localization.bat", "Example · tool.exe"],
  free: 40 * GiB,
  limit: 128 * GiB,
  maxFiles: 999996,
  maxFile: 2 * GiB,
  directory: "D:\\Packs",
};
it("默认排除程序文件，按实际选择检查文件数、单文件、总量和目录空间", () => {
  expect(checkPlan(plan, false)).toEqual({
    count: 240000,
    bytes: 16 * GiB,
    error: "",
  });
  expect(checkPlan(plan, true)).toEqual({
    count: 240002,
    bytes: 16 * GiB + 4096,
    error: "",
  });
  for (const changed of [
    { free: plan.regular.bytes },
    { maxFiles: 240000 },
    { limit: plan.regular.bytes },
    { optional: { ...plan.optional, largest: 2 * GiB + 1 } },
  ]) {
    const changedPlan = { ...plan, ...changed };
    expect(checkPlan(changedPlan, false).error).toBe("");
    expect(checkPlan(changedPlan, true).error).not.toBe("");
  }
});
it("预检表明文件来源和默认选项，空间不足禁用导出", () => {
  const noop = () => {};
  const html = renderToStaticMarkup(
    <PackReview
      plan={{ ...plan, free: 0 }}
      include={false}
      toggle={noop}
      back={noop}
      submit={noop}
      choose={noop}
    />,
  );
  expect(html).toContain("Example · localization/localization.bat");
  expect(html).not.toContain("checked=");
  expect(html).toContain("disabled=");
  expect(html).toContain('role="alert"');
});
it("大包进度显示模组、容量和百分比", () => {
  expect(sizeText(16 * GiB)).toBe("16 GiB");
  const html = renderToStaticMarkup(
    <TransferWork
      elapsed={15}
      status={{
        phase: "pack",
        item: "Example",
        count: 400,
        bytes: 4 * GiB,
        total: 16 * GiB,
      }}
      stop={() => {}}
      stopping={false}
    />,
  );
  expect(html).toContain("25.0%");
  expect(html).toContain("4 GiB / 16 GiB");
  expect(html).toContain("Example");
});
