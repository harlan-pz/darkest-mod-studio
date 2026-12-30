import React, { useEffect, useState, useMemo, useRef } from "react";
import {
  ChevronLeft,
  ChevronRight,
  Skull,
  Crown,
  Search,
  RotateCcw,
  X,
} from "lucide-react";
import { Dropdown } from "./Dropdown";
import { invoke } from "./bridge";
import { language } from "./i18n";
import type { Scan } from "./model";
import { CopyValue } from "./TrinketCodex";
import { l, label, sourceName } from "./trinkets";
import "./monsters.css";
import { SkillEffects, skillNotes, type Skill } from "./MonsterSkill";

import { Bookmark, DestinationContext } from "./CodexSearch";
import { readLocal, writeLocal } from "./workflow";
export type Monster = {
  key: string;
  name: string;
  id: string;
  family: string;
  source: string;
  modded: boolean;
  boss: boolean;
  support: boolean;
  icon: boolean;
  crop?: { x: number; y: number; w: number; h: number; rotate: boolean };
  types: string[];
  areas: string[];
  tags: string[];
  stats: Record<string, string>;
  skills: Skill[];
  loot: { code: string; count: string }[];
  size?: string;
  turns?: string;
  brain?: string;
  link?: string;
};
const terms: Record<string, [string, string]> = {
  man: ["人类", "Human"],
  unholy: ["邪秽", "Unholy"],
  beast: ["野兽", "Beast"],
  eldritch: ["异魔", "Eldritch"],
  cosmic: ["宇宙", "Cosmic"],
  vampire: ["嗜血者", "Bloodsucker"],
  husk: ["躯壳", "Husk"],
  stonework: ["石造物", "Stonework"],
  ironwork: ["铁制品", "Ironwork"],
  carpentry: ["木制品", "Carpentry"],
  thatchery: ["草编物", "Thatchery"],
  cauldron: ["大锅", "Cauldron"],
  pyre: ["火刑架", "Pyre"],
  body: ["躯体", "Body"],
  vegetation: ["植物", "Vegetation"],
  unfortunate_soul: ["不幸的灵魂", "Unfortunate soul"],
  corpse_crystal: ["水晶尸体", "Crystal corpse"],
  farm: ["农庄", "Farmstead"],
  _shared: ["共享遭遇", "Shared"],
  melee: ["近战", "Melee"],
  ranged: ["远程", "Ranged"],
  hp: ["生命", "HP"],
  def: ["闪避", "Dodge"],
  prot: ["防御", "PROT"],
  spd: ["速度", "Speed"],
  stun_resist: ["眩晕", "Stun"],
  poison_resist: ["腐蚀", "Blight"],
  bleed_resist: ["流血", "Bleed"],
  debuff_resist: ["减益", "Debuff"],
  move_resist: ["位移", "Move"],
};
function term(id: string) {
  return Object.hasOwn(terms, id) ? l(...terms[id]) : label(id);
}
function tier(m: Monster) {
  return m.id.startsWith(m.family + "_")
    ? m.id.slice(m.family.length + 1)
    : m.id;
}
const size = 16;
const featured = [
  "necromancer",
  "prophet",
  "swine_prince",
  "hag",
  "siren",
  "collector",
  "shambler",
  "brigand_cannon",
  "skeleton_common",
  "skeleton_arbalist",
  "skeleton_courtier",
  "skeleton_captain",
  "cultist_brawler",
  "cultist_harpy",
  "brigand_blood",
  "swine_reaver",
  "fishman_harpoon",
  "unclean_giant",
];
function order(row: Monster) {
  const i = featured.indexOf(row.family);
  return i < 0 ? featured.length : i;
}
function Portrait({ m, icons }: { m: Monster; icons: Record<string, string> }) {
  const [broken, fail] = useState(false);
  const canvas = useRef<HTMLCanvasElement>(null);
  const crop = m.crop,
    url = icons[m.key];
  useEffect(() => {
    const c = canvas.current;
    if (!url || !c || !crop) return;
    const image = new Image();
    image.onload = () => {
      const { x, y, w, h, rotate } = crop;
      const sw = rotate ? h : w,
        sh = rotate ? w : h;
      if (x + sw > image.width || y + sh > image.height) {
        fail(true);
        return;
      }
      const scale = Math.min(1, 450 / Math.max(w, h));
      c.width = Math.ceil(w * scale);
      c.height = Math.ceil(h * scale);
      const context = c.getContext("2d");
      if (!context) return;
      context.scale(scale, scale);
      if (rotate) {
        context.translate(w, 0);
        context.rotate(Math.PI / 2);
      }
      context.drawImage(image, x, y, sw, sh, 0, 0, sw, sh);
    };
    image.onerror = () => fail(true);
    image.src = url;
    return () => {
      image.onload = null;
      image.onerror = null;
    };
  }, [crop, url]);
  return (
    <span className="tcImage mcPortrait">
      {icons[m.key] && !broken ? (
        crop ? (
          <canvas ref={canvas} role="img" aria-label={m.name} />
        ) : (
          <img src={icons[m.key]} alt={m.name} onError={() => fail(true)} />
        )
      ) : (
        <Skull />
      )}
    </span>
  );
}
function Details({
  m,
  data,
  variants,
  select,
  icons,
}: {
  m: Monster;
  data: Scan;
  variants: Monster[];
  select: (id: string) => void;
  icons: Record<string, string>;
}) {
  const [tab, open] = useState(0);
  const stat = (key: string) => {
    let val = m.stats[key];
    if (key === "prot" && val && Number.isFinite(Number(val)))
      val = Math.round(Number(val) * 10000) / 100 + "%";
    if (key === "def") val = val?.replace("%", "");
    return (
      <div key={key}>
        <small>{term(key)}</small>
        <b>{val || "—"}</b>
      </div>
    );
  };
  return (
    <section className="tcDetail">
      <div className="tcTitle">
        <Portrait key={m.key} m={m} icons={icons} />
        <div>
          <small>
            {m.types.map(term).join(" · ") || l("未分类", "Untyped")}
          </small>
          <h2>
            {m.name}
            <Bookmark
              page={m.boss ? "Boss 图鉴" : "怪物图鉴"}
              itemKey={m.key}
              id={m.id}
            />
          </h2>
          <CopyValue value={m.id} />
          <div className="mcVersions">
            {variants.map((v) => (
              <button
                key={v.id}
                title={v.name + " · " + v.id}
                aria-pressed={m.id === v.id}
                onClick={() => select(v.id)}
              >
                {tier(v)}
              </button>
            ))}
          </div>
        </div>
      </div>
      <div className="tabs">
        {[
          l("属性与抗性", "Stats"),
          l("技能", "Skills") + " " + m.skills.length,
          l("遭遇与掉落", "Encounters"),
        ].map((title, i) => (
          <button
            key={i}
            className={tab === i ? "chosen" : ""}
            onClick={() => open(i)}
          >
            {title}
          </button>
        ))}
      </div>
      <div className="tcScroll" key={m.key + m.id + tab}>
        {tab === 0 ? (
          <>
            <h4>{l("基础属性", "Base stats")}</h4>
            <div className="mcStats">
              {["hp", "def", "prot", "spd"].map(stat)}
            </div>
            <div className="mcMeta">
              {l("占位 ", "Size ")}
              {m.size || "—"}　·　{l("每回合行动 ", "Turns per round ")}
              {m.turns || "—"}
            </div>
            <h4>{l("状态抗性", "Resistances")}</h4>
            {[
              "stun_resist",
              "poison_resist",
              "bleed_resist",
              "debuff_resist",
              "move_resist",
            ].map((k) => (
              <div className="mcRes" key={k}>
                <span>{term(k)}</span>
                <i>
                  <i
                    style={{
                      width:
                        Math.min(
                          100,
                          Math.max(0, parseFloat(m.stats[k]) || 0),
                        ) + "%",
                    }}
                  />
                </i>
                <b>{m.stats[k] || "—"}</b>
              </div>
            ))}
            <h4>{l("定义来源", "Source")}</h4>
            {sourceName(data, m.source)}
            <p>
              <small>
                {l(
                  "字母对应游戏文件中的版本，可能代表难度或战斗形态。",
                  "Letters denote file variants, including difficulty and combat forms.",
                )}
              </small>
            </p>
          </>
        ) : tab === 1 ? (
          <>
            {!m.skills.length && (
              <p>{l("未定义主动技能", "No active skills defined")}</p>
            )}
            {m.skills.length > 0 && (
              <small className="mcExplanation">
                {l(
                  "效果概率为基础值，实际成功率还受抗性等因素影响。",
                  "Effect chances are base values, before resistances and other modifiers.",
                )}
              </small>
            )}
            {m.skills.map((s, i) => (
              <div className="tcRule mcSkill" key={i}>
                <SkillEffects skill={s} />
                <CopyValue value={s.id} />
              </div>
            ))}
          </>
        ) : (
          <>
            <h4>{l("遭遇区域", "Regions")}</h4>
            {m.areas.map(term).join(" · ") ||
              l("未列入常规遭遇表", "No regular encounter entry")}
            <p>
              <small>
                {l(
                  "区域参考编队文件与特定剧情战，实际出现受任务和事件限制。",
                  "Regions reference encounter tables and scripted battles. Quests and events may limit spawns.",
                )}
              </small>
            </p>
            <h4>{l("掉落表与抽取次数", "Loot tables and rolls")}</h4>
            {m.loot.length
              ? m.loot.map((d, i) => (
                  <div className="tcRule" key={i}>
                    {label(d.code)} × {d.count || "—"}
                    <CopyValue value={d.code} />
                  </div>
                ))
              : l("未配置个体掉落表", "No individual loot table")}
            <h4>{l("怪物类别", "Monster class")}</h4>
            <CopyValue value={m.family} />
            {m.brain && (
              <>
                <h4>{l("行动逻辑", "Brain")}</h4>
                <CopyValue value={m.brain} />
              </>
            )}
            {m.link && (
              <>
                <h4>{l("生命关联", "Life link")}</h4>
                <CopyValue value={m.link} />
              </>
            )}
          </>
        )}
      </div>
    </section>
  );
}
export function MonsterCodex({ data, boss }: { data: Scan; boss: boolean }) {
  const [rows, set] = useState<Monster[]>(),
    [retry, again] = useState(0),
    [error, fail] = useState("");
  const english = language() === "en";
  useEffect(() => {
    let live = true;
    set(undefined);
    fail("");
    invoke<Monster[]>("monsters", { english })
      .then((list) => {
        if (live) set(list);
      })
      .catch((e) => {
        if (live) fail(String(e));
      });
    return () => {
      live = false;
    };
  }, [data.items, english, retry]);
  if (!rows)
    return (
      <div className="tcEmpty">
        <Skull />
        <p>
          {error ||
            l("正在读取怪物与遭遇表…", "Reading monsters and encounters…")}
        </p>
        {error && (
          <button onClick={() => again(retry + 1)}>{l("重试", "Retry")}</button>
        )}
      </div>
    );
  return <Shelf key={String(boss)} {...{ data, boss, rows }} />;
}
function Shelf({
  data,
  boss,
  rows,
}: {
  data: Scan;
  boss: boolean;
  rows: Monster[];
}) {
  const dest = React.useContext(DestinationContext);
  const [saved] = useState(() =>
    readLocal("enemy.filters", {
      scope: "official",
      q: "",
      area: "",
      type: "",
      version: "",
    }),
  );
  const [scope, setScope] = useState(dest ? "all" : saved.scope),
    [support, part] = useState(!!dest?.support),
    [q, query] = useState(dest ? "" : saved.q),
    [area, region] = useState(dest ? "" : saved.area),
    [type, kind] = useState(dest ? "" : saved.type),
    [version, level] = useState(dest ? "" : saved.version),
    [page, go] = useState(0),
    [key, pick] = useState(""),
    [id, select] = useState(""),
    [icons, images] = useState<Record<string, string>>({});
  const list = useRef<HTMLDivElement>(null);
  const base = useMemo(
    () => rows.filter((m) => m.boss === boss && m.support === support),
    [rows, boss, support],
  );
  const pool = useMemo(
    () =>
      base
        .filter(
          (m) =>
            scope === "all" ||
            (scope === "official"
              ? !m.modded
              : scope === "mods"
                ? m.modded
                : m.source === scope),
        )
        .sort((a, b) => order(a) - order(b)),
    [base, scope],
  );
  const groups = useMemo(() => {
    const map = new Map<string, Monster[]>(),
      words = q.trim().toLowerCase().split(/\s+/);
    for (const m of pool) {
      if (
        (area && !m.areas.includes(area)) ||
        (type && !m.types.includes(type)) ||
        (version && tier(m) !== version)
      )
        continue;
      if (q) {
        const text = [
          m.name,
          m.id,
          m.family,
          ...m.types.map(term),
          ...m.areas.map(term),
          ...m.skills.flatMap((s) => [
            s.name,
            s.id,
            ...skillNotes(s),
            ...s.details.flatMap((e) => [e.id, e.text, e.note]),
          ]),
        ]
          .join(" ")
          .toLowerCase();
        if (!words.every((w) => text.includes(w))) continue;
      }
      const group = map.get(m.key) ?? [];
      group.push(m);
      map.set(m.key, group);
    }
    return [...map.values()];
  }, [pool, area, type, version, q]);
  React.useLayoutEffect(() => {
    if (!dest) return;
    const index = groups.findIndex((g) => g[0].key === dest.key);
    if (index >= 0) {
      go(Math.floor(index / size));
      pick(dest.key);
      select(dest.id);
    }
  }, [dest]);
  useEffect(() => {
    writeLocal("enemy.filters", { scope, q, area, type, version });
  }, [scope, q, area, type, version]);
  const [previous, remember] = useState(() =>
    readLocal<string[]>("enemy.history", []),
  );
  function rememberQuery() {
    const text = q.trim();
    if (!text) return;
    const list = [text, ...previous.filter((x) => x !== text)].slice(0, 15);
    remember(list);
    writeLocal("enemy.history", list);
  }
  const visible = groups.slice(page * size, page * size + size),
    selected = visible.find((g) => g[0].key === key) ?? visible[0],
    current = selected?.find((m) => m.id === id) ?? selected?.[0];
  const request = JSON.stringify(
    visible.filter((g) => g[0].icon).map((g) => g[0].key),
  );
  useEffect(() => {
    let live = true;
    const keys = JSON.parse(request);
    if (keys.length)
      invoke<Record<string, string>>("monster_icons", { keys })
        .then((v) => {
          if (live) images(v);
        })
        .catch(() => {
          if (live) images({});
        });
    return () => {
      live = false;
    };
  }, [request]);
  useEffect(() => {
    if (list.current) list.current.scrollTop = 0;
  }, [page, q, area, type, version, scope, support]);
  function reset() {
    go(0);
    pick("");
    select("");
  }
  function clear() {
    reset();
    query("");
    region("");
    kind("");
    level("");
  }
  function filter(
    title: string,
    options: string[],
    value: string,
    change: (s: string) => void,
  ) {
    return (
      <Dropdown
        label={title}
        value={value}
        options={[
          { value: "", label: title },
          ...[...new Set(options)]
            .sort()
            .map((v) => ({ value: v, label: term(v) })),
        ]}
        onChange={(v) => {
          change(v);
          reset();
        }}
      />
    );
  }
  const pages = Math.ceil(groups.length / size);
  return (
    <div className="tc mc">
      <div className="tcNav flex">
        {boss ? (
          <div className="tabs">
            {[l("首领", "Bosses"), l("随从与部件", "Support")].map(
              (title, i) => (
                <button
                  key={i}
                  className={support === !!i ? "chosen" : ""}
                  onClick={() => {
                    part(!!i);
                    reset();
                  }}
                >
                  {i ? <Skull /> : <Crown />}
                  {title}
                </button>
              ),
            )}
          </div>
        ) : (
          <div className="flex mcCount">
            <Skull />
            {groups.length} {l("种怪物", "families")}
          </div>
        )}
        <div className="push" />
        <Dropdown
          label={l("内容范围", "Content scope")}
          value={scope}
          options={[
            { value: "official", label: l("本体 + DLC", "Base + DLC") },
            { value: "mods", label: l("已安装模组", "Installed mods") },
            { value: "all", label: l("全部来源", "All content") },
            ...[...new Set(rows.map((m) => m.source))].map((v) => ({
              value: v,
              label: sourceName(data, v),
            })),
          ]}
          onChange={(v) => {
            setScope(v);
            clear();
          }}
        />
        <label className="search">
          <Search />
          <input
            list="enemyHistory"
            onBlur={rememberQuery}
            onKeyDown={(e) => {
              if (e.key === "Enter") rememberQuery();
            }}
            aria-label={l("搜索敌人", "Search enemies")}
            placeholder={l(
              "名称、技能、效果或 ID",
              "Name, skill, effect or ID",
            )}
            value={q}
            onChange={(e) => {
              query(e.target.value);
              reset();
            }}
          />
          <datalist id="enemyHistory">
            {previous.map((p) => (
              <option key={p} value={p} />
            ))}
          </datalist>
          {q && (
            <button
              className="icon"
              aria-label={l("清空", "Clear")}
              onClick={() => {
                query("");
                reset();
              }}
            >
              <X />
            </button>
          )}
        </label>
      </div>
      <div className="tcBody">
        <section className="tcShelf">
          <div className="tcFilters">
            {filter(
              l("全部区域", "All regions"),
              pool.flatMap((m) => m.areas),
              area,
              region,
            )}
            {filter(
              l("全部类型", "All types"),
              pool.flatMap((m) => m.types),
              type,
              kind,
            )}
            {filter(
              l("全部版本", "All variants"),
              pool.map(tier),
              version,
              level,
            )}
            <button
              className="icon"
              title={l("重置筛选", "Reset filters")}
              onClick={clear}
            >
              <RotateCcw />
            </button>
          </div>
          <div className="tcList" ref={list}>
            {current ? (
              <div className="tcGrid">
                {visible.map((group) => {
                  const m = current.key === group[0].key ? current : group[0];
                  return (
                    <button
                      key={m.key}
                      className="tcCard"
                      title={m.id + " · " + sourceName(data, m.source)}
                      aria-pressed={current.key === m.key}
                      onClick={() => {
                        pick(m.key);
                        select(m.id);
                      }}
                    >
                      <Portrait m={m} icons={icons} />
                      <b>{m.name}</b>
                      <small>
                        {m.modded
                          ? sourceName(data, m.source)
                          : m.types.map(term).join(" · ") || m.family}
                      </small>
                    </button>
                  );
                })}
              </div>
            ) : (
              <div className="tcEmpty">
                <Skull />
                <p>{l("当前范围没有匹配项", "No matches")}</p>
                <button
                  onClick={() => {
                    clear();
                    setScope("official");
                  }}
                >
                  {l("返回本体与 DLC", "Show base + DLC")}
                </button>
              </div>
            )}
          </div>
          <div className="tcPager flex">
            <small>
              {groups.reduce((n, g) => n + g.length, 0)}{" "}
              {l("条记录", "entries")}
            </small>
            {pages > 0 && (
              <>
                <button
                  className="icon push"
                  aria-label={l("上一页", "Previous page")}
                  disabled={!page}
                  onClick={() => go(page - 1)}
                >
                  <ChevronLeft />
                </button>
                {page + 1} / {pages}
                <button
                  className="icon"
                  aria-label={l("下一页", "Next page")}
                  disabled={page + 1 >= pages}
                  onClick={() => go(page + 1)}
                >
                  <ChevronRight />
                </button>
              </>
            )}
          </div>
        </section>
        {current && (
          <Details
            m={current}
            data={data}
            variants={selected}
            {...{ select, icons }}
          />
        )}
      </div>
    </div>
  );
}
