import { tr, language } from "./i18n";
import React, { useState } from "react";
import {
  LockKeyhole,
  LockKeyholeOpen,
  Plus,
  Trash2,
  Search,
} from "lucide-react";
import { Dialog } from "./ui";
import {
  blocked,
  quirkName,
  counts,
  kindLabel,
  type Quirks,
  type QuirkBook,
} from "./quirks";
import "./quirks.css";

type Props = {
  book: QuirkBook;
  current: Quirks;
  others: Set<string>;
  change: (next: Quirks) => void;
};
export function QuirkEditor({ book, current, others, change }: Props) {
  const [open, setOpen] = useState(false);
  const [query, search] = useState("");
  const [filter, pick] = useState("全部");
  const groups = ["positive", "negative"] as const;
  const { entries } = book;
  const owned = Object.keys(current).sort(
    (a, b) =>
      Number(entries[b]?.kind === "positive") -
      Number(entries[a]?.kind === "positive"),
  );
  const results = open
    ? Object.keys(entries)
        .filter((id) => {
          const q = entries[id];
          if (q.kind === "disease") return false;
          if (
            filter === "模组" &&
            ["原版", "猩红庭院", "疯狂之色"].includes(q.source)
          )
            return false;
          if (
            filter !== "全部" &&
            filter !== "模组" &&
            kindLabel[q.kind] !== filter
          )
            return false;
          return [id, q.name, q.effect, q.source].some((s) =>
            s.toLowerCase().includes(query.trim().toLowerCase()),
          );
        })
        .sort((a, b) =>
          entries[a].name.localeCompare(entries[b].name, language()),
        )
    : [];
  const row = (id: string, adding = false) => {
    const q = entries[id];
    const name = quirkName(book, id);
    const reason = blocked(book, current, id, others, !adding);
    return (
      <div className="quirkRow" key={id}>
        <div className="quirkInfo">
          <div className="quirkHeading">
            <strong className={q?.kind} title={id}>
              {name}
            </strong>
            {q && (
              <small>
                {tr(kindLabel[q.kind])}
                {q.unique ? tr(" · 唯一") : ""}
                {q.cantLock ? tr(" · 不可锁定") : ""}
                {q.slots !== undefined && q.slots !== 1
                  ? tr(" · 占 ") + q.slots + tr(" 格")
                  : ""}
                {q.duration ? tr(" · 会进化") : ""}
              </small>
            )}
            {q && q.source !== "原版" && (
              <small className="quirkSource" title={tr(q.source)}>
                {tr(q.source)}
              </small>
            )}
            {q && name === id && <small>{tr("暂无译名")}</small>}
          </div>
          <div className="quirkEffect">
            {q?.effect ?? tr("未找到定义，检查此战役的模组是否仍已安装。")}
          </div>
          {adding && reason && reason !== tr("已拥有") && (
            <small className="quirkReason">{reason}</small>
          )}
        </div>
        {adding ? (
          <button
            disabled={!!reason}
            aria-label={tr("添加 ") + name}
            onClick={() => {
              change({ ...current, [id]: false });
              setOpen(false);
            }}
          >
            {reason === tr("已拥有") ? (
              tr("已拥有")
            ) : (
              <>
                <Plus />
                {tr("添加")}
              </>
            )}
          </button>
        ) : q?.kind === "disease" ? (
          <small>{tr("只读")}</small>
        ) : (
          <div className="quirkActions">
            <button
              className={current[id] ? "lockedQuirk" : ""}
              aria-label={(current[id] ? tr("解锁 ") : tr("锁定 ")) + name}
              disabled={!!reason}
              title={reason || (current[id] ? tr("解锁") : tr("锁定"))}
              onClick={() => change({ ...current, [id]: !current[id] })}
            >
              {current[id] ? <LockKeyhole /> : <LockKeyholeOpen />}
              {current[id] ? tr("已锁定") : tr("锁定")}
            </button>
            <button
              className="icon"
              aria-label={tr("删除 ") + name}
              title={tr("删除怪癖")}
              onClick={() => {
                const next = { ...current };
                delete next[id];
                change(next);
              }}
            >
              <Trash2 />
            </button>
          </div>
        )}
      </div>
    );
  };
  return (
    <div className="quirkEditor">
      <div className="flex">
        <h3>{tr("怪癖")}</h3>
        <button
          className="push"
          onClick={() => {
            search("");
            pick("全部");
            setOpen(true);
          }}
        >
          <Plus />
          {tr("添加怪癖")}
        </button>
      </div>
      <div className="quirkCounts">
        {groups.map((k) => {
          const n = counts(book, current, k);
          return (
            <span key={k}>
              <b className={k}>
                {tr(kindLabel[k])} {n.total}/{n.max}
              </b>
              　
              <span>
                {tr("锁定")} {n.locked}/{n.lockMax}
              </span>
            </span>
          );
        })}
      </div>
      {owned.length ? (
        owned.map((id) => row(id))
      ) : (
        <p>{tr("该英雄还没有怪癖。")}</p>
      )}
      {open && (
        <Dialog title={tr("添加怪癖")} close={() => setOpen(false)}>
          <div className="quirkPicker">
            <div className="quirkSearch">
              <Search />
              <input
                autoFocus
                value={query}
                aria-label={tr("搜索怪癖")}
                placeholder={tr("搜索名称、效果、模组或 ID")}
                onChange={(e) => search(e.target.value)}
              />
            </div>
            <div className="quirkFilters flex">
              {["全部", "正面", "负面", "模组"].map((k) => (
                <button
                  key={k}
                  aria-pressed={k === filter}
                  onClick={() => pick(k)}
                >
                  {tr(k)}
                </button>
              ))}
              <small className="push">
                {results.length} {tr("项")}
              </small>
            </div>
            <div className="quirkResults" key={filter + query}>
              {results.length ? (
                results.map((id) => row(id, true))
              ) : (
                <p>{tr("未找到匹配的怪癖。这里只列出当前存档启用的内容。")}</p>
              )}
            </div>
            <small>
              {tr(
                "按存档中的模组顺序读取。模组专属怪癖的职业和脚本要求请参考作者说明。",
              )}
            </small>
          </div>
        </Dialog>
      )}
    </div>
  );
}
