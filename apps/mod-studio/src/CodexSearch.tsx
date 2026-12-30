import React, { useState, useEffect, useRef } from "react";
import { Search, Star, ChevronRight } from "lucide-react";
import { language, tr } from "./i18n";
import { readLocal, writeLocal } from "./workflow";
import { Dialog } from "./ui";
import { invoke } from "./bridge";
import { sourceName, type Book } from "./trinkets";
import type { Monster } from "./MonsterCodex";
import type { Scan } from "./model";

export type Destination = {
  page: string;
  key: string;
  id: string;
  support?: boolean;
};
type Hit = Destination & { name: string; source: string; words: string };
export const DestinationContext = React.createContext<Destination | undefined>(
  undefined,
);
const code = (row: Destination) => JSON.stringify([row.page, row.key, row.id]);
const saved = (key: string) => readLocal<string[]>("codex." + key, []);
const put = (key: string, ids: string[]) => writeLocal("codex." + key, ids);
export function Bookmark({
  page,
  id,
  itemKey,
}: {
  page: string;
  id: string;
  itemKey: string;
}) {
  const key = code({ page, id, key: itemKey });
  const [star, mark] = useState(() => saved("stars").includes(key));
  useEffect(() => {
    mark(saved("stars").includes(key));
    const timer = setTimeout(
      () =>
        put(
          "recent",
          [key, ...saved("recent").filter((x) => x !== key)].slice(0, 60),
        ),
      600,
    );
    return () => clearTimeout(timer);
  }, [key]);
  return (
    <button
      className="icon bookmark"
      aria-pressed={star}
      title={star ? tr("取消收藏") : tr("收藏")}
      onClick={() => {
        const list = saved("stars").filter((x) => x !== key);
        if (put("stars", star ? list : [key, ...list])) mark(!star);
      }}
    >
      <Star fill={star ? "currentColor" : "none"} />
    </button>
  );
}
export function CodexSearch({
  data,
  open,
  close,
}: {
  data: Scan;
  open: (d: Destination) => void;
  close: () => void;
}) {
  const [hits, set] = useState<Hit[]>([]),
    [q, search] = useState(""),
    [tab, show] = useState("all"),
    [loaded, count] = useState(0),
    [errors, fail] = useState<string[]>([]);
  const [limit, more] = useState(60);
  const input = useRef<HTMLInputElement>(null);
  const english = language() === "en";
  useEffect(() => {
    let live = true;
    input.current?.focus();
    const add = (source: Promise<Hit[]>) =>
      source
        .then((rows) => {
          if (live) set((prev) => prev.concat(rows));
        })
        .catch((e) => {
          if (live) fail((prev) => [...prev, String(e)]);
        })
        .finally(() => {
          if (live) count((n) => n + 1);
        });
    add(
      import("./alchemy").then(({ affixes }) =>
        affixes.map((a) => ({
          page: "炼金词条",
          key: a.id,
          id: a.id,
          source: "Random Trinkets",
          name: english ? a.id.replaceAll("_", " ") : a.n,
          words: [a.n, a.tag, a.stat, a.when].join(" "),
        })),
      ),
    );
    add(
      invoke<Book>("trinkets", { english }).then((book) =>
        book.entries.map((x) => ({
          page: "饰品图鉴",
          key: x.key,
          id: x.raw.id,
          source: x.source,
          name: x.name,
          words: [x.effect, ...x.heroes, x.rarity].join(" "),
        })),
      ),
    );
    add(
      invoke<Monster[]>("monsters", { english }).then((rows) =>
        rows.map((x) => ({
          page: x.boss ? "Boss 图鉴" : "怪物图鉴",
          key: x.key,
          id: x.id,
          support: x.support,
          source: x.source,
          name: x.name,
          words: [
            x.family,
            ...x.skills.map((s) => s.name),
            ...x.areas,
            ...x.types,
          ].join(" "),
        })),
      ),
    );
    return () => {
      live = false;
    };
  }, [data.items, english]);
  const index = React.useMemo(
    () => new Map(hits.map((x) => [code(x), x])),
    [hits],
  );
  const list =
    tab === "all"
      ? hits
      : saved(tab)
          .map((k) => index.get(k))
          .filter((x): x is Hit => !!x);
  const words = q.toLowerCase().trim().split(/\s+/);
  const results = list.filter((x) => {
    const text = [x.name, x.id, x.words, tr(x.page), sourceName(data, x.source)]
      .join(" ")
      .toLowerCase();
    return words.every((w) => text.includes(w));
  });
  return (
    <Dialog title={tr("搜索图鉴")} close={close}>
      <div className="atlasSearch">
        <label className="search">
          <Search />
          <input
            ref={input}
            placeholder={tr("搜索饰品、词条、怪物和 Boss")}
            value={q}
            onChange={(e) => {
              search(e.target.value);
              more(60);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter" && !e.nativeEvent.isComposing && results[0])
                open(results[0]);
            }}
          />
        </label>
        <div className="subTabs">
          {[
            ["all", "全部"],
            ["stars", "收藏"],
            ["recent", "最近浏览"],
          ].map(([id, name]) => (
            <button
              key={id}
              aria-pressed={tab === id}
              onClick={() => {
                show(id);
                more(60);
              }}
            >
              {tr(name)}
            </button>
          ))}
          <small className="push">
            {loaded < 3 ? tr("正在读取…") : results.length + tr(" 项")}
          </small>
        </div>
        {errors.map((e, i) => (
          <p key={i} className="warning">
            {e}
          </p>
        ))}
        <div className="hitList" key={q + tab}>
          {results.slice(0, limit).map((x) => (
            <button className="modLink" key={code(x)} onClick={() => open(x)}>
              <small>{tr(x.page)}</small>
              <b>{x.name}</b>
              <small>{sourceName(data, x.source)}</small>
              <ChevronRight />
            </button>
          ))}
          {loaded === 3 && !results.length && <p>{tr("暂无条目")}</p>}
          {results.length > limit && (
            <button onClick={() => more(limit + 60)}>{tr("查看更多")}</button>
          )}
        </div>
      </div>
    </Dialog>
  );
}
