import React from "react";
import { tr, diagnostic } from "./i18n";
import { contentNames } from "./rules";
import { findDiagnosticOwner } from "./workflow";
import type { Mod, Launch, Slot } from "./model";

export type Issue = {
  kind: string;
  owner?: string;
  detail: string;
  source?: string;
  count?: number;
  block: boolean;
};
type Comparison = {
  matched: boolean;
  count: number;
  missing: Launch[];
  extra: Launch[];
};
export type Report = {
  account?: number;
  previousToken?: string;
  slot?: Slot;
  expected: number;
  finished: boolean;
  failed: boolean;
  exitCode?: number | null;
  incomplete: boolean;
  actual: Comparison | null;
  persisted: Comparison | null;
  profile: { applied: number; skipped: string[] } | null;
  errors: { count: number; messages: Record<string, number> };
};
const names: Record<string, string> = {
  updated: "模组变动",
  launch: "无法启动战役",
  nested: "目录嵌套，游戏无法识别",
  duplicate: "本地标题重复，请修改其中一个标题",
  missing: "模组缺失",
  size: "清单与文件大小不一致",
  manifest: "文件清单异常",
  dlc: "检查 DLC",
  dependency: "可能缺少前置模组",
  undefined: "未找到对应定义",
  partial: "未能检查的文件数",
  steam: "Steam 订阅",
  cache: "订阅状态未知",
  template: "开局模板",
};
export function Checks({
  issues,
  map,
  promote,
  visit,
}: {
  issues: Issue[];
  map: Map<string, Mod>;
  promote?: (id: string) => void;
  visit?: (id: string) => void;
}) {
  if (!issues.length)
    return <p className="checkOK">{tr("启动检查未发现异常")}</p>;
  return (
    <div className="launchChecks">
      {[...issues]
        .sort((a, b) => Number(b.block) - Number(a.block))
        .map((i, n) => {
          const owner = i.owner && map.get(i.owner);
          const source = i.source && tr(contentNames[i.source] ?? i.source);
          return (
            <div key={n} className={i.block ? "blocking" : ""}>
              <strong>
                {tr(
                  i.kind === "dependency" && i.block
                    ? "缺少指定前置"
                    : (names[i.kind] ?? i.kind),
                )}{" "}
                {source} {i.count ? "× " + i.count : ""}
              </strong>
              {owner &&
                (visit ? (
                  <button
                    className="flat locate"
                    onClick={() => visit(owner.id)}
                  >
                    {owner.title} ↗
                  </button>
                ) : (
                  <b>{owner.title}</b>
                ))}
              <small>{diagnostic(i.detail)}</small>
              {promote && i.kind === "nested" && i.owner && (
                <button onClick={() => promote(i.owner!)}>
                  {tr("移至 mods 顶层")}
                </button>
              )}
            </div>
          );
        })}
    </div>
  );
}
export function summary(r: Report) {
  if (r.incomplete) return tr("开局未完成，请重新扫描并检查备份");

  if (r.actual && !r.actual.matched) return tr("实际挂载与方案不一致");
  if (r.persisted && !r.persisted.matched) return tr("存档列表与方案不一致");
  if (r.profile && r.profile.applied !== r.expected)
    return tr("清单未完整应用");
  if (r.failed) {
    if (r.exitCode === 1)
      return (
        tr("游戏退出码") +
        " 1 · " +
        (r.actual?.matched
          ? tr("实际挂载已核对") + " " + r.actual.count + " / " + r.expected
          : tr("实际挂载未核实"))
      );
    return tr("游戏异常退出") + (r.exitCode != null ? " · " + r.exitCode : "");
  }
  if (r.errors.count) return tr("游戏报错") + " × " + r.errors.count;
  if (r.actual)
    return tr("实际挂载已核对") + " · " + r.actual.count + " / " + r.expected;
  if (r.finished) return tr("游戏已退出，实际挂载未核实");
  if (r.profile) return tr("清单已应用，实际挂载未核实");
  return tr("实际挂载未核实");
}
export function LaunchDetails({
  r,
  items,
  visit,
}: {
  r: Report;
  items: Mod[];
  visit?: (id: string) => void;
}) {
  function label(v: Launch) {
    const m = items.find(
      (m) => m.launch.source === v.source && m.launch.name === v.name,
    );
    const title = m?.steam ? m.title + " (" + v.name + ")" : v.name;
    return visit && m ? (
      <button key={m.id} className="flat locate" onClick={() => visit(m.id)}>
        {title} ↗
      </button>
    ) : (
      <span key={v.name}>{title} </span>
    );
  }
  function locate(text: string) {
    const owner = findDiagnosticOwner(text, items);
    return owner && visit ? (
      <button className="flat locate" onClick={() => visit(owner.id)}>
        {owner.title} ↗
      </button>
    ) : null;
  }
  const row = (title: string, result: Comparison | null) => (
    <div>
      <strong>{tr(title)}</strong>
      {result ? (
        <>
          <b>
            {result.count} / {r.expected} ·{" "}
            {result.matched ? tr("顺序一致") : tr("列表或顺序不一致")}
          </b>
          {!!result.missing.length && (
            <small>
              {tr("缺少")}　{result.missing.map(label)}
            </small>
          )}
          {!!result.extra.length && (
            <small>
              {tr("额外加载")}　{result.extra.map(label)}
            </small>
          )}
        </>
      ) : (
        <small>{tr("未取得本次记录")}</small>
      )}
    </div>
  );
  return (
    <div className="launchChecks">
      {r.exitCode != null && (
        <div>
          <strong>{tr("游戏退出码")}</strong>
          <b>{r.exitCode}</b>
        </div>
      )}
      {row("实际挂载 · DME", r.actual)}
      {!r.actual && <small>{tr("需安装新版 DME 才能核实实际挂载。")}</small>}
      {r.profile && (
        <div>
          <strong>{tr("游戏应用清单")}</strong>
          <b>
            {r.profile.applied} / {r.expected}
          </b>
          {r.profile.skipped.map((s, n) => (
            <small key={n}>
              {tr("跳过")}　{s} {locate(s)}
            </small>
          ))}
        </div>
      )}
      {row("存档记录", r.persisted)}
      <div>
        <strong>
          app.log · {tr("游戏报错")} × {r.errors.count}
        </strong>
        {Object.entries(r.errors.messages).map(([msg, n]) => (
          <small key={msg}>
            {n > 1 ? "× " + n + "　" : ""}
            {msg} {locate(msg)}
          </small>
        ))}
      </div>
    </div>
  );
}
