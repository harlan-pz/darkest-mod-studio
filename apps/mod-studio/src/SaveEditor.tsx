import { tr, language } from "./i18n";
import React, { useEffect, useState } from "react";
import { Coins, Users, Save, ShieldCheck } from "lucide-react";
import { Dialog } from "./ui";
import { Dropdown } from "./Dropdown";
import { invoke } from "./bridge";
import { resolveLevel } from "./model";
import type { Slot } from "./model";
import { QuirkEditor } from "./QuirkEditor";
import { quirkDiff, type Quirks, type QuirkBook } from "./quirks";
import "./saveEditor.css";

const professions: Record<string, string> = {
  crusader: "十字军",
  highwayman: "强盗",
  vestal: "修女",
  plague_doctor: "瘟疫医生",
  abomination: "咒缚者",
  antiquarian: "古董商人",
  arbalest: "弩手",
  bounty_hunter: "赏金猎人",
  grave_robber: "盗墓贼",
  hellion: "蛮族战士",
  houndmaster: "驯犬师",
  jester: "小丑",
  leper: "麻风剑客",
  man_at_arms: "老兵",
  occultist: "神秘学者",
  musketeer: "火枪手",
  shieldbreaker: "破盾者",
  flagellant: "苦修者",
  duelist: "决斗家",
  runaway: "逃离者",
};
const currency: Record<string, string> = {
  gold: "金币",
  bust: "雕像",
  portrait: "画像",
  deed: "地契",
  crest: "纹章",
  blueprint: "蓝图",
  shard: "水晶碎片",
  comet_shard: "水晶碎片",
  blood: "鲜血",
  memory: "记忆",
};
const virtues: Record<string, string> = {
  "": "无",
  stalwart: "坚毅",
  courageous: "勇敢",
  focused: "专注",
  powerful: "强力",
  vigorous: "活力",
};
const fields = {
  xp: ["决心经验", 0, 9999],
  stress: ["压力", 0, 99],
  hp: ["当前生命", 1, 9999],
  weapon: ["武器等级", 0, 4],
  armor: ["防具等级", 0, 4],
} as const;
type Stat = keyof typeof fields;
type Hero = Record<Stat, number> & {
  name: string;
  class: string;
  portraitKey: string;
  affliction: string;
  virtue: string;
  quirks: Quirks;
};
type Snapshot = {
  quirkBook: QuirkBook;
  thresholds: number[];
  portraits: Record<string, string | null>;
  wallet: Record<string, { type: string; amount: number }>;
  heroes: Record<string, Hero>;
};
export type SavePatch = {
  wallet: Record<string, number>;
  heroes: Record<string, Record<string, string | number | Quirks>>;
};
import { RegisterChanges, type Guard } from "./LeaveGuard";
type Props = {
  guard: Guard;
  slot: Slot;
  account: number;
  busy: boolean;
  save: (slot: Slot, patch: SavePatch) => Promise<void>;
};
function heroName(name: string) {
  return name === "hero_name_reynauld"
    ? tr("雷纳德")
    : name === "hero_name_dismas"
      ? tr("迪斯马")
      : name;
}

export function SaveEditor({ slot, account, busy, save, guard }: Props) {
  const afterSave = React.useRef<() => void>(undefined);
  const [section, sectionTo] = useState("庄园资源");
  const [data, setData] = useState<Snapshot>();
  const [values, setValues] = useState<Record<string, string>>({});
  const [drafts, setDrafts] = useState<Record<string, Quirks>>({});
  const [selected, select] = useState("");
  const [error, fail] = useState("");
  const [confirm, ask] = useState(false);
  const [retry, reload] = useState(0);
  const locale = language();
  useEffect(() => {
    if (slot.inRaid !== false) return;
    let current = true;
    fail("");
    invoke<Snapshot>("operate", {
      req: {
        action: "inspect_save",
        english: locale === "en",
        steam: slot.steam,
        index: slot.index,
        token: slot.token,
        account,
        ids: [],
      },
    })
      .then((result) => {
        if (current) {
          // The campaign is keyed by slot and save token. A language switch
          // only replaces quirk text, keeping the baseline for pending edits.
          setData((prev) =>
            prev ? { ...prev, quirkBook: result.quirkBook } : result,
          );
          select((id) => id || Object.keys(result.heroes)[0] || "");
        }
      })
      .catch((e) => {
        if (current) fail(String(e));
      });
    return () => {
      current = false;
    };
  }, [slot.token, slot.index, slot.steam, account, slot.inRaid, retry, locale]);

  if (slot.inRaid !== false)
    return (
      <div className="campaignContent">
        <p className="warning">
          {tr("仅支持城镇存档。请先回到城镇，正常退出游戏后重新扫描。")}
        </p>
      </div>
    );
  if (!data)
    return (
      <div className="campaignContent">
        {error ? (
          <>
            <p className="warning">{error}</p>
            <button onClick={() => reload(retry + 1)}>{tr("重试")}</button>
          </>
        ) : (
          <p>{tr("正在读取庄园和英雄名册…")}</p>
        )}
      </div>
    );

  const keys = Object.keys(data.heroes);
  const h = data.heroes[selected];
  const patch: SavePatch = { wallet: {}, heroes: {} };
  const diffs: { label: string; from: string; to: string }[] = [];
  const errors: string[] = [];
  const controls: Record<string, React.ReactNode> = {};
  const change = (key: string, val: string) =>
    setValues((prev) => ({ ...prev, [key]: val }));
  function numeric(
    key: string,
    label: string,
    prev: number,
    min: number,
    max: number,
    apply: (n: number) => void,
    owner = "",
  ) {
    const value = values[key] ?? String(prev);
    const changed = value !== String(prev);
    const invalid =
      changed &&
      (!/^\d+$/.test(value) || Number(value) < min || Number(value) > max);
    if (invalid)
      errors.push(
        owner + label + tr(" 请输入 ") + min + "–" + max + tr(" 之间的整数"),
      );
    else if (Number(value) !== prev) {
      apply(Number(value));
      diffs.push({ label: owner + label, from: String(prev), to: value });
    }
    controls[key] = (
      <label key={key} className={changed ? "changed" : ""}>
        {label}
        <input
          type="number"
          min={min}
          max={max}
          step="1"
          value={value}
          aria-invalid={invalid}
          onChange={(e) => change(key, e.target.value)}
        />
      </label>
    );
  }
  for (const [id, w] of Object.entries(data.wallet))
    numeric(
      "w" + id,
      tr(currency[w.type] ?? w.type),
      w.amount,
      0,
      999999999,
      (n) => (patch.wallet[id] = n),
    );
  for (const id of keys) {
    const hero = data.heroes[id];
    const prefix = heroName(hero.name) + " · ";
    const set = (k: string, n: string | number) =>
      ((patch.heroes[id] ??= {})[k] = n);
    if (drafts[id]) {
      const edits = quirkDiff(data.quirkBook, hero.quirks, drafts[id], prefix);
      if (edits.length) {
        (patch.heroes[id] ??= {}).quirks = drafts[id];
        diffs.push(...edits);
      }
    }
    for (const stat of Object.keys(fields) as Stat[]) {
      const [label, min, max] = fields[stat];
      numeric(
        id + stat,
        tr(label),
        hero[stat],
        min,
        max,
        (n) => set(stat, n),
        prefix,
      );
    }
    for (const k of ["name", "virtue"] as const) {
      const value = values[id + k];
      if (value === undefined || value === hero[k]) continue;
      if (
        k === "name" &&
        (!value.trim() || new TextEncoder().encode(value).length > 48)
      ) {
        errors.push(prefix + tr("姓名不能为空，最多 48 字节"));
        continue;
      }
      set(k, value);
      const display = (v: string) =>
        k === "name" ? heroName(v) : tr(virtues[v] ?? v);
      diffs.push({
        label: prefix + (k === "name" ? tr("姓名") : tr("美德")),
        from: display(hero[k]),
        to: display(value),
      });
    }
  }
  const commit = async () => {
    if (busy || errors.length || !diffs.length) return;
    try {
      await save(slot, patch);
      afterSave.current?.();
    } catch (e) {
      fail(String(e));
      afterSave.current = undefined;
      ask(false);
    }
  };
  const protectedTrait =
    h && (!!h.affliction || !Object.hasOwn(virtues, h.virtue));
  return (
    <>
      <RegisterChanges
        guard={guard}
        changes={
          diffs.length || errors.length
            ? {
                description: tr("庄园资源、英雄或怪癖有未保存的更改。"),
                invalid: !!errors.length,
                review: (done) => {
                  afterSave.current = done;
                  ask(true);
                },
                discard: () => {
                  setValues({});
                  setDrafts({});
                },
              }
            : null
        }
      />
      <div className="campaignContent saveContent">
        <div className="subTabs">
          {["庄园资源", "英雄管理", "怪癖管理"].map((name) => (
            <button
              disabled={busy}
              key={name}
              aria-pressed={section === name}
              onClick={() => sectionTo(name)}
            >
              {tr(name)}
            </button>
          ))}
        </div>
        <fieldset className="rulesField" disabled={busy}>
          {section === "庄园资源" ? (
            <>
              <h3>
                <Coins />
                {tr("庄园资源")}
              </h3>
              <div className="walletGrid">
                {Object.keys(data.wallet).map((id) => controls["w" + id])}
              </div>
            </>
          ) : (
            <>
              <h3>
                <Users />
                {tr("英雄名册")}{" "}
                <small>
                  {keys.length} {tr("人")}
                </small>
              </h3>
              {h ? (
                <div className="heroGrid">
                  <label>
                    {tr("选择英雄")}
                    <Dropdown
                      label={tr("选择英雄")}
                      value={selected}
                      onChange={select}
                      options={keys.map((id) => {
                        const hero = data.heroes[id];
                        const portrait = data.portraits[hero.portraitKey];
                        const profession = Object.hasOwn(
                          professions,
                          hero.class,
                        )
                          ? tr(professions[hero.class])
                          : hero.class;
                        const level = resolveLevel(
                          Number(patch.heroes[id]?.xp ?? hero.xp),
                          data.thresholds,
                        );
                        const name = heroName(
                          String(patch.heroes[id]?.name ?? hero.name),
                        );
                        return {
                          value: id,
                          label: (
                            <span className="heroIdentity">
                              <span className="rosterAvatar" aria-hidden="true">
                                {profession.slice(0, 1)}
                                {portrait && (
                                  <img
                                    src={portrait}
                                    alt=""
                                    onError={(e) => {
                                      e.currentTarget.hidden = true;
                                    }}
                                  />
                                )}
                              </span>
                              <span className="heroTitle" title={name}>
                                {name}
                                {patch.heroes[id] ? " *" : ""}
                              </span>
                              <span
                                className="heroProfession"
                                title={hero.class}
                              >
                                {profession}
                              </span>
                              <b>
                                {tr("决心")} {level} {tr("级")}
                              </b>
                            </span>
                          ),
                        };
                      })}
                    />
                  </label>
                  {section === "英雄管理" && (
                    <>
                      <label>
                        {tr("英雄姓名")}
                        <input
                          value={values[selected + "name"] ?? heroName(h.name)}
                          onChange={(e) =>
                            change(selected + "name", e.target.value)
                          }
                        />
                      </label>
                      <label>
                        {tr("当前美德")}
                        <Dropdown
                          label={tr("当前美德")}
                          value={values[selected + "virtue"] ?? h.virtue}
                          onChange={(val) => change(selected + "virtue", val)}
                          disabled={protectedTrait}
                          options={
                            protectedTrait
                              ? [
                                  {
                                    value: h.virtue,
                                    label: h.affliction || h.virtue,
                                  },
                                ]
                              : Object.entries(virtues).map(
                                  ([value, label]) => ({
                                    value,
                                    label: tr(label),
                                  }),
                                )
                          }
                        />
                      </label>
                      {Object.keys(fields).map((k) => controls[selected + k])}
                    </>
                  )}
                </div>
              ) : (
                <p>{tr("没有可编辑的英雄。")}</p>
              )}
              {h && (
                <>
                  {section === "怪癖管理" ? (
                    <QuirkEditor
                      key={selected}
                      book={data.quirkBook}
                      current={drafts[selected] ?? h.quirks}
                      others={
                        new Set(
                          keys
                            .filter((id) => id !== selected)
                            .flatMap((id) =>
                              Object.keys(drafts[id] ?? data.heroes[id].quirks),
                            ),
                        )
                      }
                      change={(next) =>
                        setDrafts((prev) => ({ ...prev, [selected]: next }))
                      }
                    />
                  ) : (
                    <small>
                      {protectedTrait
                        ? tr("该英雄有折磨或自定义状态，美德已锁定。")
                        : tr("美德为当前状态，游戏可能在结算时重置。")}{" "}
                      {tr("装备等级为 0–4，实际效果还受职业和升级影响。")}
                    </small>
                  )}
                </>
              )}
            </>
          )}
          {errors.length > 0 && <p className="warning">{errors[0]}</p>}
          {error && <p className="warning">{error}</p>}
        </fieldset>
      </div>
      <div className="launchBar flex">
        <span>
          {diffs.length || errors.length
            ? tr("有尚未保存的修改")
            : tr("保存前自动备份整槽")}
        </span>
        <button
          className="flat push"
          disabled={
            busy || (!Object.keys(values).length && !Object.keys(drafts).length)
          }
          onClick={() => {
            setValues({});
            setDrafts({});
            fail("");
          }}
        >
          {tr("重置")}
        </button>
        <button
          className="primary"
          disabled={busy || !!errors.length || !diffs.length}
          onClick={() => ask(true)}
        >
          <Save />
          {tr("保存修改")}
          {diffs.length ? " · " + diffs.length : ""}
        </button>
      </div>
      {confirm && (
        <Dialog
          title={tr("确认修改存档")}
          close={() => {
            if (!busy) {
              afterSave.current = undefined;
              ask(false);
            }
          }}
        >
          <p>
            Steam · {slot.index + 1}　{slot.estate}　{tr("共")} {diffs.length}{" "}
            {tr("项更改")}
          </p>
          <div className="saveDiff">
            {diffs.map((d, i) => (
              <div key={i}>
                <span>{d.label}</span>
                <b>
                  {d.from} → {d.to}
                </b>
              </div>
            ))}
          </div>
          <p>
            {tr(
              "请保持游戏关闭。保存后可从「备份恢复」恢复原档，Steam 可能同步修改。",
            )}
          </p>
          <div className="dialogFoot flex">
            <button
              disabled={busy}
              onClick={() => {
                afterSave.current = undefined;
                ask(false);
              }}
            >
              {tr("取消")}
            </button>
            <button disabled={busy} className="primary" onClick={commit}>
              <ShieldCheck />
              {tr("备份并保存")}
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
