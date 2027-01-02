import { afterEach, expect, it } from "vitest";
import {
  engineBlock,
  engineReport,
  type EngineStatus,
} from "../apps/mod-studio/src/engineReport";
import { setLanguage } from "../apps/mod-studio/src/i18n";

const status: EngineStatus = {
  installed: false,
  previous: false,
  valid: false,
  owned: true,
  compatible: true,
  bundled: true,
  version: "1.0.4",
  studioVersion: "0.1.16",
  build: "27064903",
  actualBuild: null,
  path: "C:/Users/private/game",
  backup: "C:/Users/private/game/DME/SDL2.original.dll",
  issues: [],
};

afterEach(() => setLanguage("zh-CN"));

it("keeps a missing manifest distinct from a failed file check", () => {
  expect(engineBlock(status)).toBe("");
  const report = engineReport(status);
  expect(report).toContain("本机 Build  未识别");
  expect(report).toContain("支持的 Build  27064903");
  expect(report).toContain("文件校验通过");
  expect(report).not.toContain("private");
});

it("shares both build IDs, all failures and hashes without disclosing local paths", () => {
  setLanguage("en");
  const failed = {
    ...status,
    compatible: false,
    actualBuild: "27064872",
    issues: [
      {
        path: "_windows/win64/steam_appid.txt",
        reason: "Steam 应用 ID 应为 262060",
      },
      {
        path: "_windows/win64/fmod.dll",
        reason: "SHA-256 校验不符",
        expected: "abc",
        actual: "def",
      },
    ],
  };
  expect(engineBlock(failed)).toBeTruthy();
  const report = engineReport(failed);
  for (const value of [
    "27064872",
    "27064903",
    "steam_appid.txt",
    "262060",
    "fmod.dll",
    "abc",
    "def",
  ]) {
    expect(report).toContain(value);
  }
  expect(report).not.toMatch(/private|[\u3400-\u9fff]/);
});
