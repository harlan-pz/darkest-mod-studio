import React, { useState } from "react";
import {
  CheckCircle2,
  TriangleAlert,
  ChevronRight,
  Layers3,
  Archive,
  Activity,
  Package,
  Library,
} from "lucide-react";
import type { Mod, Profile, Slot } from "./model";
import { tr, language } from "./i18n";
import { loadoutDiff } from "./workflow";
import { journalLabel, type Entry } from "./Diagnostics";
export function CampaignOverview({
  x,
  plan,
  bound,
  once,
  summary,
  warning,
  open,
  last,
  diagnose,
  edited,
  link,
  missing,
}: {
  x: Slot;
  plan: Profile;
  bound: string;
  once: boolean;
  summary: string;
  warning: boolean;
  open: (tab: string, target?: string) => void;
  last?: Entry;
  diagnose: (time?: number) => void;
  edited: string;
  link: boolean;
  missing: string[];
}) {
  const backup = x.backups[0];
  const row = (
    Icon: typeof Archive,
    label: string,
    value: string,
    go: () => void,
  ) => (
    <button className="overviewLine" onClick={go}>
      <Icon />
      <span>{tr(label)}</span>
      <b title={value}>{value}</b>
      <ChevronRight />
    </button>
  );
  return (
    <div className="overview">
      <div className={"statusLine " + (warning ? "caution" : "")}>
        {warning ? <TriangleAlert /> : <CheckCircle2 />}
        {summary}
      </div>
      {row(
        Layers3,
        once ? (link ? "本次启动" : "仅本次使用") : "关联方案",
        once ? plan.name : bound || tr("沿用存档模组"),
        () => open("模组配置"),
      )}
      {once && (
        <small>
          {tr("关联方案")} · {bound || tr("沿用存档模组")}
        </small>
      )}
      <small>
        {tr("当前编辑方案")} · {edited}
      </small>
      {row(Library, "本次启用", plan.ids.length + tr(" 个模组"), () =>
        open("模组配置", ".changes"),
      )}
      {row(
        Package,
        "DLC",
        x.rules ? x.rules.dlc.length + tr(" 项 DLC") : tr("无法读取"),
        () => open("模组配置", ".dlcPanel"),
      )}
      {missing.length ? (
        <div className="warning">
          {tr("缺少指定前置")}
          {missing.map((name) => (
            <span key={name}> · {name}</span>
          ))}
        </div>
      ) : (
        <small className="manualCheck">
          <CheckCircle2 />
          {tr("已满足指定前置，启动时另行检查文件")}
        </small>
      )}
      {row(
        Archive,
        "最近备份",
        backup
          ? new Date(backup.key).toLocaleString(language())
          : tr("暂无备份"),
        () => open("备份恢复"),
      )}
      {last &&
        row(Activity, "上次启动", journalLabel(last), () =>
          diagnose(last.time),
        )}
    </div>
  );
}
export function ModChanges({
  x,
  plan,
  map,
  visit,
}: {
  x: Slot;
  plan: Profile;
  map: Map<string, Mod>;
  visit: (id: string) => void;
}) {
  const groups = loadoutDiff(x, plan, map);
  const [view, set] = useState<keyof typeof groups>("planned");
  const options: (keyof typeof groups)[] = x.empty
    ? ["planned", "missing"]
    : ["planned", "originals", "added", "removed", "moved", "missing"];
  const labels = {
    planned: "本次启用",
    originals: "存档模组",
    added: "新增",
    removed: "移除",
    moved: "顺序变化",
    missing: "缺失",
  };
  return (
    <div className="changes">
      <div className="subTabs">
        {options.map((k) => (
          <button key={k} aria-pressed={view === k} onClick={() => set(k)}>
            {tr(labels[k])} {groups[k].length}
          </button>
        ))}
      </div>
      {!groups[view].length && <p className="muted">{tr("暂无条目")}</p>}
      {groups[view].map(({ id, name, n, was }, i) => (
        <button
          className="modLink"
          disabled={!id}
          key={i}
          onClick={() => id && visit(id)}
        >
          <small>
            {view === "moved" ? was + " → " : null}
            {n || "—"}
          </small>
          {name}
          {id && <ChevronRight />}
        </button>
      ))}
    </div>
  );
}
const startingLabels: Record<string, string> = {
  "persist.roster.json": "初始名册",
  "persist.raid.json": "老路任务",
  "persist.estate.json": "庄园资源",
  "persist.upgrades.json": "初始升级",
  "persist.map.json": "老路地图",
  "persist.game.json": "战役设置",
  "persist.loading_screen.json": "加载画面",
};

export function StartingProviders({
  plan,
  map,
}: {
  plan: Profile;
  map: Map<string, Mod>;
}) {
  const providers = new Map<string, string[]>();
  for (const id of plan.ids) {
    const item = map.get(id);
    for (const file of item?.startingFiles ?? []) {
      if (!providers.has(file)) providers.set(file, []);
      providers.get(file)!.push(item!.title);
    }
  }
  if (!providers.size) return null;
  return (
    <details className="providers" open>
      <summary>
        {tr("自定义开局")} · {providers.size}
      </summary>
      <small>
        {tr(
          "同名文件采用方案中排在最前的模组。跳过老路时，仅出战英雄获得经验。",
        )}
      </small>
      {[...providers].map(([file, titles]) => (
        <div key={file}>
          {startingLabels[file] && <span>{tr(startingLabels[file])}</span>}
          <strong>{titles[0]}</strong>
          <small>{file}</small>
          {titles.length > 1 && (
            <small>
              {tr("覆盖")} · {titles.slice(1).join(" / ")}
            </small>
          )}
        </div>
      ))}
    </details>
  );
}
