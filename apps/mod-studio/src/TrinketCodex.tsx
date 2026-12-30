import React, { useEffect, useState, useMemo, useRef } from "react";
import {
  BookOpen,
  Check,
  ChevronLeft,
  ChevronRight,
  Copy,
  Gem,
  RotateCcw,
  Search,
  Swords,
  X,
} from "lucide-react";
import { Dropdown } from "./Dropdown";
import { invoke } from "./bridge";
import { language } from "./i18n";
import type { Scan } from "./model";
import { builds } from "./trinketNotes";
import {
  changes,
  dropText,
  effects,
  inScope,
  l,
  label,
  matches,
  sourceName,
  type Book,
  type Drop,
  type Trinket,
} from "./trinkets";
import "./trinkets.css";
import { Bookmark, DestinationContext } from "./CodexSearch";

export function CopyValue({ value }: { value: string }) {
  const [status, set] = useState("");
  useEffect(() => {
    if (!status) return;
    const id = setTimeout(() => set(""), 1700);
    return () => clearTimeout(id);
  }, [status]);
  return (
    <button
      className="tcCopy"
      title={l("复制", "Copy") + " " + value}
      onClick={async () => {
        try {
          await navigator.clipboard.writeText(value);
          set("ok");
        } catch {
          set("error");
        }
      }}
    >
      <code>{value}</code>
      {status === "ok" ? <Check /> : <Copy />}
      {status === "error" && <small>{l("请手动复制", "Copy manually")}</small>}
    </button>
  );
}
function Picture({
  x,
  images,
}: {
  x: Trinket;
  images: Record<string, string>;
}) {
  const [broken, fail] = useState(false);
  return (
    <span
      className="tcImage"
      data-tier={x.raw.rarity}
      title={
        !x.icon || broken ? l("缺少可用图标", "No icon available") : undefined
      }
    >
      {images[x.key] && !broken ? (
        <img src={images[x.key]} alt={x.name} onError={() => fail(true)} />
      ) : (
        <Gem />
      )}
    </span>
  );
}
function Rules({
  x,
  drops,
  rows,
  data,
}: {
  x: Trinket;
  drops: Drop[];
  rows: Trinket[];
  data: Scan;
}) {
  const r = x.raw;
  const fixed = drops.filter((d) => d.item),
    pools = drops.filter((d) => !d.item);
  const other = changes(x, rows, true);
  if (r.shard)
    other.push(
      l("游牧民马车 · 碎片商店", "Nomad Wagon · Shard store") + " × " + r.shard,
    );
  if (r.rarity === "kickstarter")
    other.push(
      l(
        "众筹赞助者专属分类，不在常规战利品池内。",
        "Backer trinket, outside regular loot pools.",
      ),
    );
  if (r.id === "pile_of_ash" && !x.modded)
    other.push(
      l("装备一罐灰烬并取得战斗胜利", "Win a fight wearing Jar of Ash"),
    );
  const show = (d: Drop, i: number) => (
    <div className="tcRule" key={i}>
      {dropText(d)}
      <small title={d.file}>
        {d.code} · {sourceName(data, d.source)}
      </small>
    </div>
  );
  return (
    <div className="tcRules">
      {(!!fixed.length || !!other.length) && (
        <>
          <h4>{l("指定来源", "Specific sources")}</h4>
          {other.map((s) => (
            <div className="tcRule" key={s}>
              {s}
            </div>
          ))}
          {fixed.map(show)}
        </>
      )}
      {pools.length > 0 && (
        <>
          <h4>
            {l("品级抽取", "Rarity rolls")} · {x.rarity}
          </h4>
          <p>
            {l(
              "权重仅表示该表中抽到此品级的相对机会。职业、区域、限量和已拥有物品会影响最终结果。",
              "Weights describe a rarity within a table, not individual odds. Restrictions and owned items can affect the result.",
            )}
          </p>
          {pools.map(show)}
        </>
      )}
      {!other.length && !drops.length && (
        <p>
          {l(
            "未在已解析的战利品或奖励表中找到来源。可能由事件或模组脚本发放。",
            "No indexed reward or loot rule. This may come from a custom event or mod script.",
          )}
        </p>
      )}
      <h4>{l("获取限制", "Restrictions")}</h4>
      <div>
        {l("来源区域", "Origin")}　
        {r.origin_dungeon
          ? label(r.origin_dungeon)
          : l("未指定", "Unspecified")}
      </div>
      <div>
        {l("持有上限", "Limit")}　
        {r.limit || l("未设上限", "No configured limit")}
      </div>
      {r.price != null && r.price > 0 && (
        <div>
          {l("基础价格", "Base price")}　{r.price.toLocaleString()}
        </div>
      )}
    </div>
  );
}
function Detail({
  x,
  rows,
  images,
  data,
  drops,
  open,
}: {
  x: Trinket;
  rows: Trinket[];
  images: Record<string, string>;
  data: Scan;
  drops: Drop[];
  open: (x: Trinket) => void;
}) {
  const [view, setView] = useState(0);
  const r = x.raw;
  const pieces = r.set_id
    ? rows.filter(
        (y) =>
          y.key !== x.key && y.raw.set_id === r.set_id && y.source === x.source,
      )
    : [];
  const lines = [...effects(x), ...changes(x, rows)];
  const conflict = Object.keys(x.conflicts ?? {}).length > 0;
  const scripts = Object.entries(r)
    .filter(([k]) => k.endsWith("_additional_effects"))
    .flatMap(([, v]) => (Array.isArray(v) ? v : []));
  const main =
    drops.find((d) => d.item) ||
    drops.find((d) => d.kind === "quest") ||
    drops[0];
  const hint =
    changes(x, rows, true)[0] ||
    (r.shard
      ? l("碎片商店", "Shard store") + " × " + r.shard
      : main
        ? dropText(main)
        : r.rarity === "kickstarter"
          ? l("众筹赞助者", "Kickstarter")
          : l("查看获取限制", "See restrictions"));
  return (
    <section className="tcDetail">
      <div className="tcTitle" key={x.key}>
        <Picture x={x} images={images} />
        <div>
          <small>
            {x.rarity}　·　{x.heroes.join(" / ") || l("全职业", "All classes")}
          </small>
          <h2>
            {x.name}
            <Bookmark page="饰品图鉴" itemKey={x.key} id={x.raw.id} />
          </h2>
          <CopyValue value={r.id} />
          <small>
            {sourceName(data, x.source)}
            {x.visual ? " · " + l("外观 ", "Visual ") + x.visual : ""}
          </small>
        </div>
      </div>
      <div className="tabs">
        {[
          l("效果", "Effects"),
          l("掉落规则", "Sources"),
          l("变量名", "Variables"),
        ].map((s, i) => (
          <button
            key={i}
            onClick={() => setView(i)}
            className={view === i ? "chosen" : ""}
            aria-pressed={view === i}
          >
            {s}
          </button>
        ))}
      </div>
      <div className="tcScroll" key={x.key + view}>
        {view === 0 && (
          <>
            <h4>{l("佩戴效果", "Equipped effects")}</h4>
            {conflict && (
              <p className="yellow">
                {l(
                  "同一增益有多种定义。此处展示最后读取的定义，可在「变量名」中对照，游戏实际生效项未核实。",
                  "Conflicting buff definitions. Showing the last one read. Compare in Variables. In-game precedence is unverified.",
                )}
              </p>
            )}
            {lines.map((s, i) => (
              <div className="tcLine" key={i}>
                {s}
              </div>
            ))}
            {!lines.length && (
              <p>
                {l(
                  "未解析到文字说明，详见变量名。",
                  "No description found. See Variables.",
                )}
              </p>
            )}
            {!!scripts.length && x.modded && (
              <details>
                <summary>{l("附加效果 ID", "Additional effect IDs")}</summary>
                {scripts.map((v, i) => (
                  <code key={i}>{v}</code>
                ))}
              </details>
            )}
            {r.set_id && (
              <div className="tcBonus">
                <h4>{l("套装加成", "Set bonus")}</h4>
                {x.bonus || r.set_id}
                <div>
                  {pieces.map((y) => (
                    <button key={y.key} onClick={() => open(y)}>
                      {y.name}
                      <ChevronRight />
                    </button>
                  ))}
                </div>
              </div>
            )}
            <h4>{l("获取途径", "Acquisition")}</h4>
            <button className="tcHint" onClick={() => setView(1)}>
              {hint}
              <ChevronRight />
            </button>
          </>
        )}
        {view === 1 && <Rules x={x} data={data} drops={drops} rows={rows} />}
        {view === 2 && (
          <>
            <h4>{l("定义文件", "Definition file")}</h4>
            <CopyValue value={"trinkets/" + x.file} />
            <h4>{l("名称键", "Localization key")}</h4>
            <CopyValue value={"str_inventory_title_trinket" + r.id} />
            <h4>{l("稀有度 ID", "Rarity ID")}</h4>
            <CopyValue value={r.rarity} />
            {!!r.buffs?.length && (
              <>
                <h4>{l("增益 ID", "Buff IDs")}</h4>
                {r.buffs.map((v, i) => (
                  <CopyValue value={v} key={i} />
                ))}
              </>
            )}
            {r.set_id && (
              <>
                <h4>{l("套装 ID", "Set ID")}</h4>
                <CopyValue value={r.set_id} />
              </>
            )}
            {!!drops.length && (
              <>
                <h4>{l("来源文件", "Source files")}</h4>
                {[...new Set(drops.map((d) => d.file))].map((f) => (
                  <CopyValue key={f} value={f} />
                ))}
              </>
            )}
            <h4>{l("原始配置", "Raw definition")}</h4>
            {conflict && <pre>{JSON.stringify(x.conflicts, null, 2)}</pre>}
            <pre>{JSON.stringify(r, null, 2)}</pre>
            {x.set && <pre>{JSON.stringify(x.set, null, 2)}</pre>}
          </>
        )}
      </div>
    </section>
  );
}
const size = 30;
const featured = [
  "focus_ring",
  "ancestors_pen",
  "ancestors_candle",
  "blasphemous_vial",
  "demons_cauldron",
  "boss_prophet",
  "ancestors_map",
  "surgical_glove",
  "ancestors_pistol",
  "collector_1",
  "ancestors_scroll",
  "ancestors_coat",
];
function priority(x: Trinket) {
  const i = featured.indexOf(x.raw.id);
  return i < 0 ? featured.length : i;
}
function Catalog({ book, data }: { book: Book; data: Scan }) {
  const dest = React.useContext(DestinationContext);
  const [scope, setScope] = useState(dest ? "all" : "official"),
    [q, search] = useState(""),
    [hero, setHero] = useState(""),
    [tier, setTier] = useState(""),
    [source, setSource] = useState(""),
    [key, pick] = useState(""),
    [page, setPage] = useState(0),
    [plans, setPlans] = useState(false);
  const [images, setImages] = useState<Record<string, string>>({});
  const scroll = useRef<HTMLDivElement>(null);
  const allowed = useMemo(() => inScope(data, scope), [data, scope]);
  const entries = useMemo(
    () =>
      book.entries
        .filter(allowed.entry)
        .sort((a, b) => priority(a) - priority(b)),
    [book, allowed],
  );
  const rows = useMemo(
    () =>
      entries.filter(
        (x) =>
          (!hero ||
            (hero === "*" ? x.heroes.length === 0 : x.heroes.includes(hero))) &&
          (!source || source === x.source) &&
          (!tier || tier === x.raw.rarity) &&
          (!q || matches(x, q)),
      ),
    [entries, hero, source, tier, q],
  );
  React.useLayoutEffect(() => {
    if (!dest) return;
    const index = rows.findIndex((x) => x.key === dest.key);
    if (index >= 0) {
      setPage(Math.floor(index / size));
      pick(dest.key);
    }
  }, [dest]);
  const visible = rows.slice(page * size, page * size + size);
  const presets = useMemo(
    () =>
      builds.flatMap((b) => {
        // The Shieldbreaker uses two universal items, even in saves without her DLC.
        if (b.requires && !entries.some((x) => x.source === b.requires))
          return [];
        const find = (ids: string[]) =>
          ids
            .map((id) => entries.find((x) => x.raw.id === id))
            .filter((x): x is Trinket => !!x);
        const full = find(b.full),
          base = find(b.base);
        const pair = full.length === 2 ? full : base;
        const hero = l(...b.hero),
          role = l(...b.role),
          note =
            full.length !== 2 && language() !== "en" && b.baseNote
              ? b.baseNote
              : l(...b.note);
        const text = [
          hero,
          role,
          note,
          ...pair.map((x) => x.name + " " + x.raw.id),
        ]
          .join(" ")
          .toLowerCase();
        if (
          pair.length < 2 ||
          !q
            .trim()
            .toLowerCase()
            .split(/\s+/)
            .every((s) => text.includes(s))
        )
          return [];
        return [{ hero, role, note, pair }];
      }),
    [entries, q],
  );
  const shown = plans ? presets.flatMap((b) => b.pair) : visible;
  const current = shown.find((x) => x.key === key) ?? shown[0];
  const request = JSON.stringify([
    ...new Set(shown.filter((x) => x.icon).map((x) => x.key)),
  ]);
  useEffect(() => {
    const keys: string[] = JSON.parse(request);
    if (!keys.length) return;
    let live = true;
    invoke<Record<string, string>>("trinket_icons", { keys })
      .then((v) => {
        if (live) setImages(v);
      })
      .catch(() => {
        if (live) setImages({});
      });
    return () => {
      live = false;
    };
  }, [request]);
  useEffect(() => {
    if (scroll.current) scroll.current.scrollTop = 0;
  }, [page, hero, tier, q, source, scope, plans]);
  const reset = () => {
    setPage(0);
    pick("");
    setHero("");
    setTier("");
    setSource("");
    search("");
  };
  function open(y: Trinket) {
    const index = entries.indexOf(y);
    if (index < 0) return;
    reset();
    setPlans(false);
    setPage(Math.floor(index / size));
    pick(y.key);
    requestAnimationFrame(() =>
      scroll.current
        ?.querySelector('[aria-pressed="true"]')
        ?.scrollIntoView({ block: "nearest" }),
    );
  }
  const scopes = [
    { value: "official", label: l("本体 + DLC", "Base + DLC") },
    { value: "base", label: l("仅游戏本体", "Base only") },
    ...data.slots
      .filter((s) => s.steam && s.rules && !s.empty && !s.error)
      .map((s) => ({
        value: "slot" + s.index,
        label: l("战役 ", "Save ") + (s.index + 1) + " · " + s.estate,
      })),
    { value: "mods", label: l("已安装模组", "Installed mods") },
    { value: "backer", label: l("众筹饰品", "Backer items") },
    { value: "all", label: l("全部来源", "All content") },
  ];
  const filter = (
    title: string,
    value: string,
    values: Map<string, string>,
    set: (v: string) => void,
  ) => (
    <Dropdown
      label={title}
      value={value}
      options={[
        { value: "", label: title },
        ...Array.from(values, ([value, label]) => ({ value, label })),
      ]}
      onChange={(v) => {
        set(v);
        setPage(0);
        pick("");
      }}
    />
  );
  const card = (x: Trinket) => (
    <button
      key={x.key}
      className="tcCard"
      title={x.name + " · " + x.raw.id}
      aria-pressed={x.key === current?.key}
      onClick={() => pick(x.key)}
    >
      <Picture key={x.key} x={x} images={images} />
      <b>{x.name}</b>
      <small>{x.heroes.join(" / ") || x.rarity}</small>
    </button>
  );
  const total = Math.ceil(rows.length / size);
  return (
    <div className="tc">
      <div className="tcNav flex">
        <div className="tabs">
          {[l("饰品一览", "Collection"), l("毕业配装", "Loadouts")].map(
            (txt, i) => (
              <button
                key={i}
                onClick={() => {
                  if (!!i !== plans) {
                    reset();
                    setPlans(!!i);
                    if (i && ["mods", "backer"].includes(scope))
                      setScope("all");
                  }
                }}
                className={!!i === plans ? "chosen" : ""}
                aria-pressed={!!i === plans}
              >
                {i ? <Swords /> : <BookOpen />}
                {txt}
              </button>
            ),
          )}
        </div>
        <div className="push" />
        <Dropdown
          value={scope}
          label={l("内容范围", "Content scope")}
          options={scopes.filter(
            (o) => !plans || !["mods", "backer"].includes(o.value),
          )}
          onChange={(v) => {
            setScope(v);
            reset();
          }}
        />
        <label className="search">
          <Search size={16} />
          <input
            type="text"
            aria-label={l("搜索图鉴", "Search codex")}
            placeholder={
              plans
                ? l("职业、定位或饰品", "Hero, role or item")
                : l("名称、效果或变量名", "Name, effect or ID")
            }
            value={q}
            onChange={(e) => {
              search(e.target.value);
              setPage(0);
              pick("");
            }}
          />
          {q && (
            <button
              className="icon"
              aria-label={l("清空", "Clear")}
              onClick={() => {
                search("");
                setPage(0);
              }}
            >
              <X />
            </button>
          )}
        </label>
      </div>
      {book.warnings.length > 0 && (
        <small title={book.warnings.join("\n")}>
          {l("无法读取的定义文件", "Unreadable definition files")} ·{" "}
          {book.warnings.length}
        </small>
      )}
      <div className="tcBody">
        <section className="tcShelf">
          {plans ? (
            <div className="tcPlanIntro">
              {l(
                "高光双栏建议 · 按所选范围匹配装备，点击查看详情",
                "High light · Two slots · Available pairs for this scope",
              )}
            </div>
          ) : (
            <div className="tcFilters">
              {filter(
                l("全部职业", "All classes"),
                hero,
                new Map([
                  ["*", l("通用", "Universal")],
                  ...[...new Set(entries.flatMap((x) => x.heroes))]
                    .sort((a, b) => a.localeCompare(b, language()))
                    .map((v) => [v, v] as const),
                ]),
                setHero,
              )}
              {filter(
                l("全部品级", "All rarities"),
                tier,
                new Map(
                  entries.map((x) => [
                    x.raw.rarity,
                    x.rarity +
                      ([
                        "very_common",
                        "common",
                        "ancestral_shambler",
                        "collector",
                        "madman",
                        "courtier",
                      ].includes(x.raw.rarity)
                        ? " · " + x.raw.rarity
                        : ""),
                  ]),
                ),
                setTier,
              )}
              {filter(
                l("全部来源", "All sources"),
                source,
                new Map(
                  entries.map((x) => [x.source, sourceName(data, x.source)]),
                ),
                setSource,
              )}
              <button
                className="icon"
                onClick={reset}
                title={l("重置筛选", "Reset filters")}
              >
                <RotateCcw />
              </button>
            </div>
          )}
          <div className="tcList" ref={scroll}>
            {!shown.length ? (
              <div className="tcEmpty">
                <Gem />
                <p>{l("当前范围内没有匹配项", "No matches in this scope")}</p>
                <button
                  onClick={() => {
                    setScope("official");
                    reset();
                  }}
                >
                  {l("返回本体与 DLC", "Show base + DLC")}
                </button>
              </div>
            ) : plans ? (
              presets.map((p) => (
                <div className="tcPlan" key={p.hero}>
                  <div>
                    <h3>{p.hero}</h3>
                    <small>{p.role}</small>
                    <p>{p.note}</p>
                  </div>
                  {p.pair.map(card)}
                </div>
              ))
            ) : (
              <div className="tcGrid">{visible.map(card)}</div>
            )}
          </div>
          <div className="tcPager flex">
            <small aria-live="polite">
              {plans
                ? presets.length + l(" 套搭配", " builds")
                : rows.length + l(" 件饰品", " trinkets")}
            </small>
            {scope.startsWith("slot") && (
              <small>{l("按战役来源筛选", "By save sources")}</small>
            )}
            {!plans && total > 0 && (
              <>
                <button
                  className="icon push"
                  disabled={page === 0}
                  onClick={() => setPage(page - 1)}
                  aria-label={l("上一页", "Previous page")}
                >
                  <ChevronLeft />
                </button>
                {page + 1} / {total}
                <button
                  className="icon"
                  disabled={page + 1 >= total}
                  onClick={() => setPage(page + 1)}
                  aria-label={l("下一页", "Next page")}
                >
                  <ChevronRight />
                </button>
              </>
            )}
          </div>
        </section>
        {current ? (
          <Detail
            x={current}
            data={data}
            images={images}
            rows={entries}
            open={open}
            drops={book.drops.filter((d) => allowed.drop(current, d))}
          />
        ) : (
          <div className="tcEmpty">
            <BookOpen />
            <p>{l("选择饰品查看详情", "Select a trinket")}</p>
          </div>
        )}
      </div>
    </div>
  );
}

export function TrinketCodex({ data }: { data: Scan }) {
  const [book, setBook] = useState<Book>(),
    [error, setError] = useState(""),
    [retry, again] = useState(0);
  const english = language() === "en";
  useEffect(() => {
    let live = true;
    setBook(undefined);
    setError("");
    invoke<Book>("trinkets", { english })
      .then((v) => {
        if (live) setBook(v);
      })
      .catch((e) => {
        if (live) setError(String(e));
      });
    return () => {
      live = false;
    };
  }, [data.items, english, retry]);
  if (!book)
    return (
      <div className="tcEmpty">
        <BookOpen />
        <p role="status">
          {error ||
            l("正在读取饰品和掉落表…", "Reading trinkets and loot tables…")}
        </p>
        {error && (
          <button onClick={() => again(retry + 1)}>{l("重试", "Retry")}</button>
        )}
      </div>
    );
  return <Catalog data={data} book={book} />;
}
