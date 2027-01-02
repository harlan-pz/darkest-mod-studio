import { tr } from "./i18n";

export type EngineStatus = {
  previous: boolean;
  installed: boolean;
  compatible: boolean;
  valid: boolean;
  owned: boolean;
  bundled: boolean;
  backup: string;
  version: string;
  studioVersion: string;
  build: string;
  actualBuild: string | null;
  path: string;
  issues: {
    path: string;
    reason: string;
    expected?: string;
    actual?: string;
  }[];
};

export function installationState(info: EngineStatus) {
  return info.installed ? (info.valid ? "已安装" : "安装异常") : "未安装";
}

export function engineBlock(info: EngineStatus) {
  if (!info.owned) return "引擎目录或游戏文件已变更，已停止操作";
  if (!info.bundled) return "此安装包未包含 DME";
  if (!info.compatible) return "游戏文件与支持的 Steam 版本不符";
  if (info.installed && !info.valid) return "引擎文件校验失败，请卸载后重装";
  return "";
}

// Only include relative file names from the check, never local paths or file contents.
export function engineReport(info: EngineStatus) {
  const lines = [
    `Darkest Mod Studio v${info.studioVersion} · DME v${info.version} · Steam x64`,
    `${tr("本机 Build")}  ${info.actualBuild ?? tr("未识别")}`,
    `${tr("支持的 Build")}  ${info.build}`,
    tr(installationState(info)),
    tr(info.issues.length ? "文件校验失败" : "文件校验通过"),
  ];
  const blocked = engineBlock(info);
  if (blocked) lines.push(tr(blocked));
  for (const issue of info.issues) {
    lines.push(`${issue.path} · ${tr(issue.reason)}`);
    if (issue.expected)
      lines.push(`  ${tr("预期 SHA-256")}  ${issue.expected}`);
    if (issue.actual) lines.push(`  ${tr("实际 SHA-256")}  ${issue.actual}`);
  }
  return lines.join("\r\n");
}
