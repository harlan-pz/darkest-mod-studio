import React, { useState } from "react";
import {
  Search,
  FlaskConical,
  Sparkles,
  Sun,
  Crosshair,
  ChevronRight,
  X,
} from "lucide-react";
import { language } from "./i18n";
import {
  affixes,
  bases,
  tiers,
  costs,
  functionChance,
  version,
  eligibility,
  kind,
  gate,
  ranges,
  matches,
  type Affix,
  type Base,
} from "./alchemy";
import "./alchemy.css";
import { Bookmark, DestinationContext } from "./CodexSearch";

const t = (zh: string, en: string) => (language() === "en" ? en : zh);
const types = ["全部", "功能", "常驻", "条件"] as const;
const icons = { 功能: Sparkles, 常驻: Sun, 条件: Crosshair };
const typeNames = {
  全部: "All",
  功能: "Special",
  常驻: "Passive",
  条件: "Conditional",
};
const tiersEn = ["Cursed", "Common", "Fine", "Rare", "Epic", "Legendary"];
const entries = [...affixes].sort(
  (a, b) => types.indexOf(kind(a)) - types.indexOf(kind(b)),
);
const label = (a: Affix) => t(a.n, a.id.replaceAll("_", " "));
const title = (b: Base) => t(b.n, b.id.replaceAll("_", " "));

export default function AlchemyCodex() {
  const [query, search] = useState("");
  const [mode, filter] = useState<(typeof types)[number]>("全部");
  const dest = React.useContext(DestinationContext);
  const [picked, select] = useState(
    entries.find((a) => a.id === dest?.id) ?? entries[0],
  );
  const [base, pin] = useState<Base>();
  const rows = entries.filter(
    (a) =>
      (mode === "全部" || kind(a) === mode) &&
      (!base || eligibility(a, base)) &&
      matches(query, a.n, a.id, a.tag, a.when, a.stat, gate(a) || ""),
  );
  const current = rows.includes(picked) ? picked : rows[0];
  function show(a: Affix, item?: Base) {
    search("");
    filter("全部");
    pin(item);
    select(a);
  }
  return (
    <div className="alchemy">
      <div className="alc-library">
        <div className="alc-controls">
          <label className="alc-search">
            <Search />
            <input
              type="search"
              aria-label={t("搜索词条", "Find affix")}
              placeholder={t(
                "搜索词条、触发条件或 ID",
                "Affix, condition or ID",
              )}
              value={query}
              onChange={(e) => search(e.target.value)}
            />
          </label>
          <div className="alc-tabs">
            {types.map((k) => (
              <button
                key={k}
                aria-pressed={mode === k}
                onClick={() => filter(k)}
              >
                {t(k, typeNames[k])}
              </button>
            ))}
          </div>
          {base && (
            <button
              className="alc-pin"
              onClick={() => pin(undefined)}
              title={t("取消基底筛选", "Clear base")}
            >
              <span>{title(base)}</span>
              <X />
            </button>
          )}
          <div className="alc-count">
            <span>
              {t("词条", "Affixes")}　{rows.length} / {affixes.length}
            </span>
            <span>Random Trinkets {version}</span>
          </div>
        </div>
        <div className="alc-results" key={mode + query + base?.id}>
          {rows.map((a) => {
            const Icon = icons[kind(a)];
            return (
              <button
                key={a.id}
                aria-pressed={a === current}
                onClick={() => select(a)}
              >
                <Icon />
                <span>{label(a)}</span>
                <small>{t(a.tag, typeNames[kind(a)])}</small>
                <ChevronRight />
              </button>
            );
          })}
          {!current && (
            <button onClick={() => show(picked)}>
              {t("无匹配，清空筛选", "No matches. Clear filters")}
            </button>
          )}
        </div>
      </div>
      {current ? (
        <Detail key={current.id} a={current} show={show} />
      ) : (
        <div className="alc-empty">
          {t("试试其他关键词或基底", "Try a different search or base")}
        </div>
      )}
    </div>
  );
}
function Detail({
  a,
  show,
}: {
  a: Affix;
  show: (a: Affix, item?: Base) => void;
}) {
  const [q, find] = useState("");
  const candidates = bases.filter((b) => eligibility(a, b));
  const filtered = candidates.filter((b) =>
    matches(q, b.n, b.id, b.hero, b.h, b.src, b.r),
  );
  const blocked = affixes.filter((v) => v !== a && v.family === a.family);
  const special = kind(a) === "功能";
  return (
    <div className="alc-detail">
      <div className="alc-heading">
        <FlaskConical />
        <h2>
          {label(a)}
          <Bookmark page="炼金词条" itemKey={a.id} id={a.id} />
        </h2>
        <span>
          {t(kind(a), typeNames[kind(a)])} · {a.tag}
        </span>
        <code>{a.id}</code>
      </div>
      <p>
        {a.when}
        {gate(a) && (
          <strong>
            　{t("适用条件", "Eligibility")} · {gate(a)}
          </strong>
        )}
      </p>
      <div className="alc-table">
        <div>
          {t("品质", "Quality")}
          {tiers.map((s, i) => (
            <b key={i}>
              T{i} {t(s, tiersEn[i])}
            </b>
          ))}
        </div>
        <div>
          {t("效果", "Effect")}
          {ranges(a).map((values, i) => (
            <b key={i}>
              {values.length
                ? values.map((v) => (v > 0 ? "+" : "") + v).join(" ~ ") + a.unit
                : "—"}
            </b>
          ))}
        </div>
        <div>
          {t("潜力消耗", "Cost")}
          {ranges(a).map((r, i) => (
            <span key={i}>{r.length ? costs[i] : "—"}</span>
          ))}
        </div>
      </div>
      {blocked.length > 0 && (
        <div className="alc-blocked">
          {t("同类互斥", "Conflicts with")}
          {blocked.map((other) => (
            <button key={other.id} onClick={() => show(other)}>
              {label(other)}
            </button>
          ))}
        </div>
      )}
      <div className="alc-rules">
        {t(
          "每件 3 条，潜力 6–15 点。同类互斥，腐化、功能各限 1 条。转移会消耗材料饰品，须满足基底的材料规则和剩余潜力。",
          "Three affixes with 6–15 capacity. One per family, at most one cursed and one special. Transfer consumes an eligible donor and must fit the capacity.",
        )}
        {special && (
          <div>
            {t("有候选时，每件有 ", "Eligible drops have a ")}
            {functionChance * 100}%
            {t(
              " 概率抽到一条功能词条，主题匹配时权重翻倍。双饰品同次触发同名效果取高档。",
              " chance of a special affix. Matching themes double its weight. Duplicate triggers use the higher tier.",
            )}
          </div>
        )}
      </div>
      <div className="alc-tools">
        <h3>
          {t("适用基底", "Eligible bases")}{" "}
          <small>
            {filtered.length} / {candidates.length}
          </small>
        </h3>
        <label className="alc-search">
          <Search />
          <input
            type="search"
            aria-label={t("搜索基底", "Find base")}
            value={q}
            onChange={(e) => find(e.target.value)}
            placeholder={t("饰品名、职业或 ID", "Trinket, class or ID")}
          />
        </label>
      </div>
      <div className="alc-note">
        {t(
          "点击饰品可反查可用词条。仅列内置基底，第三方饰品以游戏实际挂载为准。",
          "Select a base to filter affixes. Built-in bases only. Modded items depend on mounted content.",
        )}
      </div>
      <div className="alc-items">
        {filtered.map((b) => (
          <button
            key={b.id}
            title={b.id + " · " + b.rule}
            onClick={() => show(a, b)}
          >
            <span>
              {title(b)}
              <small>
                {b.hero} · {b.r}
              </small>
            </span>
            <small>{eligibility(a, b)}</small>
            <ChevronRight />
          </button>
        ))}
      </div>
      {!filtered.length && (
        <div className="alc-empty">
          {t("没有匹配的内置饰品", "No matching built-in trinkets")}
        </div>
      )}
    </div>
  );
}
