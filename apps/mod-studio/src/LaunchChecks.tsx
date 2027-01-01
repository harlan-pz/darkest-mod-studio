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
  // Historical field name: red diagnostic severity only. Launch is a user decision.
  block: boolean;
};
type Comparison = {
  matched: boolean;
  count: number;
  missing: Launch[];
  extra: Launch[];
};
export type Report = {
  workshopRetry?: number[];
  workshopInit?: WorkshopReadiness[];
  workshopInitError?: string | null;
  account?: number;
  previousToken?: string;
  slot?: Slot;
  expected: number;
  finished: boolean;
  failed: boolean;
  exitCode?: number | null;
  exitPhase?: "startup" | "gameplay" | "shutdown" | null;
  elapsedSeconds?: number | null;
  incomplete: boolean;
  actual: Comparison | null;
  mountPendingCount?: number | null;
  persisted: Comparison | null;
  profile: { applied: number; skipped: string[] } | null;
  errors: { count: number; messages: Record<string, number> };
};
type WorkshopReadiness = {
  selected: number;
  visible: number;
  complete: boolean;
  ready: number[];
  pending: number[];
  unresolved: number[];
  timedOut: boolean;
  waitMs: number;
};
export function workshopInitLines(r: Report) {
  return [
    ...(r.workshopInit ?? []).flatMap((init, index) => [
      tr("Steam 工坊初始化") +
        " · " +
        (index + 1) +
        " · " +
        (init.timedOut ? tr("等待超时，已继续启动") : tr("启动前检查完成")) +
        " · " +
        (init.waitMs / 1000).toFixed(1) +
        tr(" 秒"),
      tr("订阅列表可见") +
        " " +
        init.visible +
        " / " +
        init.selected +
        " · " +
        (init.complete ? tr("已取得完整列表") : tr("列表未完整返回")),
      tr("Steam 确认可用") + " " + init.ready.length + " / " + init.selected,
      ...(init.pending.length
        ? [
            tr("已知未就绪") +
              " · " +
              init.pending.length +
              " · " +
              init.pending.join(", "),
          ]
        : []),
      ...(init.unresolved.length
        ? [
            tr("Steam 状态未核实") +
              " · " +
              init.unresolved.length +
              " · " +
              init.unresolved.join(", "),
          ]
        : []),
    ]),
    ...(r.workshopInitError
      ? [
          tr("Steam 工坊初始化未完成，已尝试继续启动") +
            " · " +
            diagnostic(r.workshopInitError),
        ]
      : []),
  ];
}
const names: Record<string, string> = {
  updated: "模组变动",
  launch: "无法启动战役",
  nested: "目录嵌套，游戏无法识别",
  folder: "目录名可能导致游戏跳过此模组，建议改为",
  duplicate: "本地标题重复，请修改其中一个标题",
  missing: "模组缺失",
  size: "清单记录的文件大小不一致",
  manifest: "文件清单异常",
  dlc: "检查 DLC",
  engine: "引擎扩展",
  required: "缺少指定前置",
  dependency: "未启用的模组中有同名定义，需核对",
  undefined: "未解析的引用",
  unverified: "部分文件无法读取，引用未核实",
  spelling: "引用与已启用定义的大小写或空格不同",
  partial: "未能检查的文件数",
  steam: "Steam 订阅",
  workshop_pending: "工坊下载或更新尚未完成",
  cache: "订阅状态未知",
  template: "开局模板",
  template_fallback: "由游戏创建战役",
};
export function Checks({
  issues,
  map,
  promote,
  repair,
  visit,
}: {
  issues: Issue[];
  map: Map<string, Mod>;
  promote?: (id: string) => void;
  repair?: (id: string, folder: string) => void;
  visit?: (id: string) => void;
}) {
  if (!issues.length)
    return <p className="checkOK">{tr("启动检查未发现异常")}</p>;
  const isHint = (i: Issue) =>
    !i.block &&
    ["undefined", "unverified", "dependency", "spelling"].includes(i.kind);
  const hints = issues.filter(isHint);
  const row = (i: Issue, n: number) => {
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
            <button className="flat locate" onClick={() => visit(owner.id)}>
              {owner.title} ↗
            </button>
          ) : (
            <b>{owner.title}</b>
          ))}
        <small>{diagnostic(i.detail)}</small>
        {repair && owner && i.kind === "folder" && (
          <button onClick={() => repair(owner.id, i.detail)}>
            {tr("修复目录名")}
          </button>
        )}
        {promote && i.kind === "nested" && i.owner && (
          <button onClick={() => promote(i.owner!)}>
            {tr("移至 mods 顶层")}
          </button>
        )}
      </div>
    );
  };
  return (
    <div className="launchChecks">
      {issues.some((i) => i.kind === "size") && (
        <small>
          {tr(
            "文件大小为 modfiles.txt 中的记录 → 磁盘实际大小。模组更新或修改后清单可能未同步，此提示不影响启动。",
          )}
        </small>
      )}
      {issues
        .filter((i) => !isHint(i))
        .sort((a, b) => Number(b.block) - Number(a.block))
        .map(row)}
      {!!hints.length && (
        <details>
          <summary>
            {tr("静态检查线索，不阻止启动")} ·{" "}
            {hints.reduce((count, i) => count + (i.count ?? 1), 0)}
          </summary>
          <small>
            {tr(
              "引用未匹配可能与版本、拼写或解析范围有关，不能据此认定文件缺失。请勿仅凭提示同时启用两个版本。",
            )}
          </small>
          {hints.map(row)}
        </details>
      )}
    </div>
  );
}
export function skippedReason(line: string) {
  return line.endsWith("(mod_local_source)")
    ? tr(
        "本次未应用。游戏未识别本地模组，请核对目录名和 project.xml 标题，重新扫描。",
      )
    : tr("本次未应用。游戏未识别工坊项目，请核对订阅、下载和启用状态。");
}
export function exitNotice(r: Report) {
  if (!r.failed || r.exitCode === 1) return;
  switch (r.exitPhase) {
    case "shutdown":
      return {
        title: tr("游戏退出时发生异常"),
        hint: tr(
          "日志显示游戏已开始清理资源。如果你刚刚主动退出，下次读档时请核对进度。",
        ),
      };
    case "startup":
      return {
        title: tr("游戏疑似在启动时闪退"),
        hint: tr(
          "游戏启动后很快结束，日志中未见进入城镇或地牢的记录。请先查看启动检查和游戏日志。",
        ),
      };
    case "gameplay":
      return {
        title: tr("进入游戏后异常退出"),
        hint: tr(
          "游戏已进入城镇或地牢，日志中未见完整的退出记录。请保留 app.log，并记录退出前的操作。",
        ),
      };
    default:
      return {
        title: tr("游戏异常退出"),
        hint: tr(
          "现有记录无法判断异常发生在哪个阶段。请在再次启动前保留 app.log。",
        ),
      };
  }
}

export function exitCodeText(code: number) {
  if (code >= 0) return String(code);
  const hex = (code >>> 0).toString(16).toUpperCase().padStart(8, "0");
  const meaning =
    hex === "C0000374" ? " · " + tr("Windows 检测到堆内存损坏") : "";
  return `${code} (0x${hex})${meaning}`;
}

export function summary(r: Report) {
  const notice = exitNotice(r);
  const warning = (text: string) =>
    notice ? notice.title + " · " + text : text;
  if (r.incomplete) return warning(tr("开局未完成，请重新扫描并检查备份"));

  if (r.actual && !r.actual.matched) return warning(tr("实际挂载与方案不一致"));
  if (r.persisted && !r.persisted.matched)
    return warning(tr("存档列表与方案不一致"));
  if (r.profile && r.profile.applied !== r.expected)
    return warning(tr("清单未完整应用"));
  if (notice) return notice.title;
  if (r.failed && r.exitCode === 1)
    return (
      tr("游戏退出码") +
      " 1 · " +
      (r.actual?.matched
        ? tr("实际挂载已核对") + " " + r.actual.count + " / " + r.expected
        : tr("实际挂载未核实"))
    );
  if (r.mountPendingCount != null && !r.finished) return mountPendingText(r);
  if (r.errors.count) return tr("游戏报错") + " × " + r.errors.count;
  if (r.actual)
    return tr("实际挂载已核对") + " · " + r.actual.count + " / " + r.expected;
  if (r.mountPendingCount != null) return mountPendingText(r);
  if (r.finished) return tr("游戏已退出，实际挂载未核实");
  if (r.profile) return tr("清单已应用，实际挂载未核实");
  return tr("实际挂载未核实");
}
export function mountPendingText(r: Report) {
  return (
    tr(
      r.finished
        ? "游戏已退出，实际挂载未核实"
        : "等待游戏加载完成，实际挂载待核实",
    ) +
    " · " +
    r.mountPendingCount +
    " / " +
    r.expected
  );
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
  const notice = exitNotice(r);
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
      {notice && (
        <div>
          <small>{notice.hint}</small>
        </div>
      )}
      {!!r.workshopRetry?.length && (
        <div>
          <strong>{tr("首次加载跳过工坊项目，已自动重试一次")}</strong>
          <small>{r.workshopRetry.join(", ")}</small>
        </div>
      )}
      {!!workshopInitLines(r).length && (
        <div>
          {workshopInitLines(r).map((line, index) => (
            <small key={index}>{line}</small>
          ))}
        </div>
      )}
      {r.elapsedSeconds != null && (
        <div>
          <strong>{tr("运行时长")}</strong>
          <b>
            {r.elapsedSeconds}
            {tr(" 秒")}
          </b>
        </div>
      )}
      {r.exitCode != null && (
        <div>
          <strong>{tr("游戏退出码")}</strong>
          <b>{exitCodeText(r.exitCode)}</b>
        </div>
      )}
      {r.actual || r.mountPendingCount == null ? (
        row("实际挂载 · DME", r.actual)
      ) : (
        <div>
          <strong>{tr("实际挂载 · DME")}</strong>
          <small>{mountPendingText(r)}</small>
        </div>
      )}
      {!r.actual && r.mountPendingCount == null && r.finished && (
        <small>{tr("需安装新版 DME 才能核实实际挂载。")}</small>
      )}
      {r.profile && (
        <div>
          <strong>{tr("游戏应用清单")}</strong>
          <b>
            {r.profile.applied} / {r.expected}
          </b>
          {r.profile.skipped.map((s, n) => (
            <small key={n}>
              {tr("跳过")}　<code style={{ whiteSpace: "pre-wrap" }}>{s}</code>{" "}
              {locate(s)}　{skippedReason(s)}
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
