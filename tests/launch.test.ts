import { expect, it } from "vitest";
import {
  summary,
  skippedReason,
  workshopInitLines,
  type Report,
} from "../apps/mod-studio/src/LaunchChecks";
import { loadAlert, skippedIds } from "../apps/mod-studio/src/health";
import { diagnosticFile } from "../apps/mod-studio/src/Diagnostics";
import { setLanguage } from "../apps/mod-studio/src/i18n";

it("跳过说明区分本地目录和工坊订阅", () => {
  expect(skippedReason("' Hero ' (mod_local_source)")).toContain("project.xml");
  expect(skippedReason("'123' (Steam)")).toContain("订阅");
  try {
    setLanguage("en");
    expect(skippedReason("' Hero ' (mod_local_source)")).toContain(
      "folder name",
    );
    expect(skippedReason("'123' (Steam)")).toContain("subscribed");
  } finally {
    setLanguage("zh-CN");
  }
});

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

const failed: Report = {
  expected: 0,
  finished: true,
  failed: true,
  exitCode: -1073740940,
  elapsedSeconds: 8,
  incomplete: false,
  actual: null,
  persisted: null,
  profile: null,
  errors: { count: 0, messages: {} },
};

it("Steam 初始化诊断区分 375 项订阅未同步、下载缺项和成功重试", () => {
  const ids = Array.from({ length: 375 }, (_, i) => i + 1);
  const report: Report = {
    ...failed,
    workshopInit: [
      {
        selected: 375,
        visible: 0,
        complete: false,
        ready: [],
        pending: [],
        unresolved: ids,
        timedOut: true,
        waitMs: 30000,
      },
      {
        selected: 375,
        visible: 375,
        complete: true,
        ready: ids.slice(0, 374),
        pending: [375],
        unresolved: [],
        timedOut: false,
        waitMs: 1500,
      },
    ],
  };
  const lines = workshopInitLines(report).join("\n");
  expect(lines).toContain("订阅列表可见 0 / 375 · 列表未完整返回");
  expect(lines).toContain("Steam 状态未核实 · 375");
  expect(lines).toContain("Steam 确认可用 374 / 375");
  expect(lines).toContain("已知未就绪 · 1 · 375");
  try {
    setLanguage("en");
    expect(workshopInitLines(report).join("\n")).toContain(
      "Ready according to Steam 374 / 375",
    );
  } finally {
    setLanguage("zh-CN");
  }
});

it("384 项慢加载的部分挂载只显示进度，完成后才报告真实缺项", () => {
  const report: Report = {
    ...failed,
    expected: 384,
    failed: false,
    finished: false,
    mountPendingCount: 9,
    exitCode: null,
  };
  expect(summary(report)).toContain("待核实 · 9 / 384");
  expect(loadAlert(report)).toBe("");
  expect(skippedIds(report)).toEqual([]);
  expect(summary({ ...report, finished: true })).toContain("未核实 · 9 / 384");
  const missing = Array.from({ length: 375 }, (_, i) => ({
    name: String(i + 10),
    source: "Steam" as const,
  }));
  expect(
    loadAlert({
      ...report,
      mountPendingCount: null,
      actual: { matched: false, count: 9, missing, extra: [] },
    }),
  ).toContain("缺少 375");
  expect(
    summary({
      ...report,
      mountPendingCount: null,
      actual: { matched: true, count: 384, missing: [], extra: [] },
    }),
  ).toContain("已核对 · 384 / 384");
});

it("相同退出码和时长按日志区分启动、进入游戏和退出阶段", () => {
  expect(summary({ ...failed, exitPhase: "startup" })).toContain("启动时闪退");
  expect(summary({ ...failed, exitPhase: "gameplay" })).toContain("进入游戏后");
  expect(summary({ ...failed, exitPhase: "shutdown" })).toBe(
    "游戏退出时发生异常",
  );
  expect(summary({ ...failed, elapsedSeconds: 7200 })).toBe("游戏异常退出");
  expect(summary({ ...failed, elapsedSeconds: undefined })).toBe(
    "游戏异常退出",
  );
  expect(
    summary({ ...failed, failed: false, exitCode: 0, exitPhase: "shutdown" }),
  ).not.toContain("异常");
  expect(
    summary({ ...failed, exitPhase: "startup", incomplete: true }),
  ).toMatch(/启动时闪退.*开局未完成/);
  expect(
    summary({
      ...failed,
      exitPhase: "startup",
      profile: { applied: 1, skipped: [] },
    }),
  ).toMatch(/启动时闪退.*清单未完整应用/);
});

it("中英文诊断保留退出建议、时长和 Windows 错误码", () => {
  const file = () =>
    diagnosticFile(
      {
        account: 1,
        index: 1,
        time: 1,
        estate: "",
        plan: "",
        ids: [],
        issues: [],
        report: { ...failed, exitPhase: "shutdown" },
      },
      [],
    );
  expect(file()).toContain("下次读档时请核对进度");
  expect(file()).toContain("运行时长 · 8 秒");
  expect(file()).toContain(
    "-1073740940 (0xC0000374) · Windows 检测到堆内存损坏",
  );
  try {
    setLanguage("en");
    expect(file()).toContain("during shutdown");
    expect(file()).toContain("check your progress");
    expect(file()).toContain("Windows detected heap corruption");
    expect(summary({ ...failed, exitPhase: "startup" })).toContain(
      "during startup",
    );
  } finally {
    setLanguage("zh-CN");
  }
});
