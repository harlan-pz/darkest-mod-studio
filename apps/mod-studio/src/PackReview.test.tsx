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
  regular: { count: 240000, bytes: 16 * GiB, metadata: 0 },
  optional: { count: 2, bytes: 4096, metadata: 0 },
  examples: ["Example · localization/localization.bat", "Example · tool.exe"],
  free: 40 * GiB,
  duplicates: ["Example · l:a", "Example · l:b"],
  unavailable: ["s:123"],
  directory: "D:\\Packs",
};
it("按实际选择显示文件数，大包和压缩前估算不阻断导出", () => {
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
  expect(
    checkPlan(
      {
        ...plan,
        regular: { count: 1_000_001, bytes: 150 * GiB, metadata: 1000 },
        free: GiB,
      },
      true,
    ).error,
  ).toBe("");
});
it("预检列明重名项和缺失项，磁盘已满可换目录", () => {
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
  expect(html).toContain("Example · l:a");
  expect(html).toContain("Example · l:b");
  expect(html).toContain("s:123");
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
