import React, { useState, useRef } from "react";
import { invoke } from "./bridge";
import { t } from "./impact";
import { loadAlert, skippedIds, type Snapshot } from "./health";
import {
  Copy,
  Check,
  Activity,
  ChevronRight,
  Download,
  ExternalLink,
} from "lucide-react";
import { language, tr, diagnostic } from "./i18n";
import type { Mod } from "./model";
import {
  Checks,
  LaunchDetails,
  skippedReason,
  exitCodeText,
  exitNotice,
  summary,
  mountPendingText,
  workshopInitLines,
  type Issue,
  type Report,
} from "./LaunchChecks";
import { readLocal, writeLocal } from "./workflow";
export type Entry = {
  account: number;
  index: number;
  time: number;
  estate: string;
  plan: string;
  ids: string[];
  dlc?: string[];
  issues: Issue[];
  revisions?: Snapshot;
  report?: Report;
  error?: string;
  blocked?: boolean;
};
export function journalLabel(entry: Entry) {
  return entry.error
    ? diagnostic(entry.error)
    : entry.blocked
      ? tr("请先处理启动问题")
      : entry.report
        ? summary(entry.report)
        : tr("尚未收到游戏记录");
}
export function useJournal(account: number) {
  const [history, replace] = useState<Entry[]>(() =>
    readLocal<Entry[]>("journal", []).filter(
      (x) => x && Array.isArray(x.ids) && Array.isArray(x.issues),
    ),
  );
  const [persisted, persist] = useState(true);
  const active = useRef<Entry>(undefined);
  const cache = useRef(history);
  function record(entry: Entry) {
    const next = [
      entry,
      ...cache.current.filter((x) => x.time !== entry.time),
    ].slice(0, 30);
    if (JSON.stringify(cache.current[0]) === JSON.stringify(entry)) return;
    cache.current = next;
    replace(next);
    persist(writeLocal("journal", next));
  }
  function receive({ slot, previousToken, ...report }: Report) {
    if (active.current) record({ ...active.current, report });
    if (report.finished) active.current = undefined;
  }
  return {
    history: history.filter((x) => x.account === account),
    record,
    active,
    receive,
    persisted,
  };
}
export function reportText(entry: Entry, items: Mod[]) {
  const names = new Map(items.map((m) => [m.id, m.title]));
  const report = entry.report;
  const notice = report && exitNotice(report);
  const comparison = (name: string, c: Report["actual"]) =>
    name +
    " · " +
    (c
      ? [
          c.count + "/" + entry.ids.length,
          c.matched ? tr("顺序一致") : tr("列表或顺序不一致"),
          ...c.missing.map((m) => "- " + m.source + " " + m.name),
          ...c.extra.map((m) => "+ " + m.source + " " + m.name),
        ].join("  ")
      : tr("未取得本次记录"));
  return [
    "Darkest Mod Studio · " + new Date(entry.time).toISOString(),
    "Steam " + (entry.index + 1) + " · " + entry.estate + " · " + entry.plan,
    journalLabel(entry),
    ...(report ? workshopInitLines(report) : []),
    ...(report?.workshopRetry?.length
      ? [
          tr("首次加载跳过工坊项目，已自动重试一次") +
            " · " +
            report.workshopRetry.join(", "),
        ]
      : []),
    ...(notice ? [notice.hint] : []),
    ...(report?.elapsedSeconds != null
      ? [tr("运行时长") + " · " + report.elapsedSeconds + tr(" 秒")]
      : []),
    ...(report?.exitCode != null
      ? [tr("游戏退出码") + " · " + exitCodeText(report.exitCode)]
      : []),
    "DLC · " + (entry.dlc?.join(", ") ?? "—"),
    ...entry.issues.map(
      (i) =>
        (i.block ? "! " : "? ") +
        (names.get(i.owner ?? "") ?? i.owner ?? "") +
        " " +
        i.kind +
        " " +
        (i.source ?? "") +
        " " +
        diagnostic(i.detail),
    ),
    ...(report
      ? [
          report.actual || report.mountPendingCount == null
            ? comparison(tr("实际挂载 · DME"), report.actual)
            : tr("实际挂载 · DME") + " · " + mountPendingText(report),
          comparison(tr("存档记录"), report.persisted),
          ...(report.profile
            ? [
                tr("游戏应用清单") +
                  " " +
                  report.profile.applied +
                  "/" +
                  entry.ids.length,
                ...report.profile.skipped.map(
                  (s) => s + " · " + skippedReason(s),
                ),
              ]
            : []),
          ...Object.entries(report.errors.messages).map(
            ([label, n]) => "× " + n + " " + label,
          ),
        ]
      : []),
    ...entry.ids.map((id, i) =>
      [i + 1, id, names.get(id), entry.revisions?.[id]?.version]
        .filter(Boolean)
        .join("  "),
    ),
  ].join("\n");
}
export function diagnosticFile(entry: Entry, items: Mod[]) {
  const safe = { ...entry, estate: "—", plan: "—" };
  return reportText(safe, items).replace(
    /(?:[A-Za-z]:[\\/]|\\\\)[^\r\n]*/g,
    "[path]",
  );
}
export function Diagnostics({
  retry,
  history,
  items,
  visit,
  focus,
  persisted,
}: {
  history: Entry[];
  retry?: () => void;
  items: Mod[];
  visit: (id: string) => void;
  focus?: number;
  persisted: boolean;
}) {
  const [selected, pick] = useState(focus);
  const [copied, mark] = useState<number>();
  const [manual, manualCopy] = useState("");
  const [result, setResult] = useState("");
  const [file, setFile] = useState("");
  const entry = history.find((x) => x.time === selected) ?? history[0];
  if (!entry)
    return (
      <div className="empty">
        <Activity />
        <b>{tr("还没有启动记录")}</b>
        <p>{tr("在战役大厅启动后，可在这里核对实际挂载和游戏日志。")}</p>
      </div>
    );
  const alert = entry.report && loadAlert(entry.report);
  const map = new Map(items.map((m) => [m.id, m]));
  return (
    <div className="journal">
      <div className="journalList">
        <h3>
          {tr("最近启动")} · {history.length}
        </h3>
        {history.map((x) => (
          <button
            key={x.time}
            aria-pressed={x === entry}
            onClick={() => {
              pick(x.time);
              manualCopy("");
              setResult("");
              setFile("");
            }}
          >
            <strong>
              {x.index + 1} · {x.estate}
            </strong>
            <small>{new Date(x.time).toLocaleString(language())}</small>
            <span>{journalLabel(x)}</span>
          </button>
        ))}
      </div>
      <section className="journalBody">
        <div className="flex wrap">
          <h2>{entry.estate}</h2>
          <button
            className="push"
            onClick={async () => {
              setResult("");
              setFile("");
              try {
                setFile(
                  await invoke<string>("export_diagnostic", {
                    text: diagnosticFile(entry, items),
                  }),
                );
              } catch (e) {
                setResult(String(e));
              }
            }}
          >
            <Download />
            {t("导出诊断报告", "Export diagnostics")}
          </button>
          <button
            onClick={async () => {
              const text = reportText(entry, items);
              try {
                await navigator.clipboard.writeText(text);
                mark(entry.time);
                setTimeout(() => mark(undefined), 2200);
              } catch {
                manualCopy(text);
              }
            }}
          >
            {copied === entry.time ? <Check /> : <Copy />}
            {copied === entry.time ? tr("已复制") : tr("复制诊断报告")}
          </button>
        </div>
        {result && <p className="warning">{result}</p>}
        {file && (
          <p>
            {file}{" "}
            <button
              onClick={() =>
                invoke("reveal", { id: "@exports", workshop: false }).catch(
                  (e) => setResult(String(e)),
                )
              }
            >
              {t("打开目录", "Open folder")}
            </button>
          </p>
        )}
        {!persisted && <p className="warning">{tr("本地记录未能持久保存")}</p>}
        {manual && (
          <textarea
            readOnly
            autoFocus
            onFocus={(e) => e.target.select()}
            value={manual}
          />
        )}
        <p>
          {entry.plan} · {entry.ids.length}
          {tr(" 个模组")} · {new Date(entry.time).toLocaleString(language())}
        </p>
        <h3>{journalLabel(entry)}</h3>
        {alert && entry.report && (
          <section className="downloadCenter">
            <b>{alert}</b>
            <p>
              {t(
                "请先核对 Steam 订阅和本地文件，再检查下方挂载顺序。",
                "Check subscriptions and local files, then compare mount order below.",
              )}
            </p>
            <div className="downloadRows">
              {skippedIds(entry.report).map((id) => (
                <button
                  key={id}
                  onClick={() =>
                    invoke("transfer", {
                      action: "workshop",
                      request: { id: id.slice(2) },
                    }).catch((e) => setResult(String(e)))
                  }
                >
                  <ExternalLink />
                  {map.get(id)?.title ?? id.slice(2)} · Steam
                </button>
              ))}
            </div>
            {retry && <button onClick={retry}>{tr("重新扫描")}</button>}
          </section>
        )}
        {entry.report && (
          <LaunchDetails r={entry.report} items={items} visit={visit} />
        )}
        {!!entry.issues.length && (
          <>
            <h3>{tr("启动检查")}</h3>
            <Checks issues={entry.issues} map={map} visit={visit} />
          </>
        )}
        <details>
          <summary>
            {tr("本次启用")} · {entry.ids.length}
          </summary>
          {entry.ids.map((id, i) => (
            <button
              className="modLink"
              key={id}
              onClick={() => visit(id)}
              disabled={!map.has(id)}
            >
              {i + 1}　{map.get(id)?.title ?? id}
              <ChevronRight />
            </button>
          ))}
        </details>
        <p className="muted">
          {tr(
            "本机保留最近 30 条记录。分享前请检查庄园名、方案名和日志中的路径。",
          )}
        </p>
      </section>
    </div>
  );
}
