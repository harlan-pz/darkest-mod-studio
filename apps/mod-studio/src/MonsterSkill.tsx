import React from "react";
import { l } from "./trinkets";

type Effect = {
  id: string;
  who?: string;
  text?: string;
  chance?: string | null;
  note?: string;
  unknown: boolean;
};
export type Skill = {
  id: string;
  name: string;
  type: string;
  launch: string;
  target?: string;
  dmg?: string;
  atk?: string;
  crit?: string;
  heal?: string;
  is_crit_valid?: string;
  move?: string;
  ignore_stealth?: string;
  ignore_protection?: string;
  can_be_riposted?: string;
  valid_modes?: string;
  can_miss?: string;
  extra_targets_count?: string;
  extra_targets_chance?: string;
  rank_damage_modifiers?: string;
  starting_cooldown?: string;
  details: Effect[];
};
const pct = (v: string) => Math.round(Number(v) * 10000) / 100 + "%";
function range(v: string) {
  const [lo, hi] = v.split(" ");
  return !hi || lo === hi ? lo : lo + "–" + hi;
}
function places(v: string) {
  const digits = [...v].filter((c) => /[1-4]/.test(c)).sort();
  if (
    digits.length > 1 &&
    Number(digits.at(-1)) - Number(digits[0]) === digits.length - 1
  )
    return digits[0] + "–" + digits.at(-1);
  return digits.join(", ");
}
function targeting(s: Skill) {
  const raw = s.target || "",
    ranks = places(raw);
  const side = raw.includes("@") ? l("友方", "Ally ") : l("敌方", "Enemy ");
  const target = ranks
    ? side + (raw.includes("~") ? l("群体 ", "group ") : "") + ranks
    : l("自身", "Self");
  return [
    s.type === "melee"
      ? l("近战", "Melee")
      : s.type === "ranged"
        ? l("远程", "Ranged")
        : s.type === "teleport"
          ? l("传送", "Teleport")
          : "",
    s.launch && l("站位 ", "Rank ") + places(s.launch) + " → " + target,
  ]
    .filter(Boolean)
    .join(" · ");
}
const modes: Record<string, string> = {
  human: "人形",
  beast: "野兽",
  land: "陆地",
  submerged: "水下",
  normal: "普通",
  onscreen: "在场",
  offscreen: "离场",
  guard: "守护",
  pawing: "刨地",
};
export function skillNotes(s: Skill) {
  const notes: string[] = [];
  if (s.id === "light_fuse")
    notes.push(l("为火炮点火", "Light the cannon fuse"));
  if (s.type === "teleport")
    notes.push(l("触发队伍传送", "Trigger party teleportation"));
  if (s.move) {
    const [back, forward] = s.move.split(" ").map(Number);
    if (back > 0)
      notes.push(l("自身后退 ", "Move back ") + back + l(" 格", ""));
    if (forward > 0)
      notes.push(l("自身前进 ", "Move forward ") + forward + l(" 格", ""));
  }
  if (s.ignore_stealth?.toLowerCase() === "true")
    notes.push(l("无视潜行", "Ignores stealth"));
  if (s.ignore_protection?.toLowerCase() === "true")
    notes.push(l("无视防御", "Ignores PROT"));
  if (s.can_be_riposted?.toLowerCase() === "false")
    notes.push(l("不可反击", "Cannot be riposted"));
  if (s.can_miss?.toLowerCase() === "false")
    notes.push(l("必定命中", "Cannot miss"));
  if (
    s.extra_targets_count &&
    s.extra_targets_chance &&
    Number(s.extra_targets_chance) > 0
  )
    notes.push(
      pct(s.extra_targets_chance) +
        l(" 概率额外选中 ", " chance to target another ") +
        s.extra_targets_count +
        l(" 个目标", ""),
    );
  if (s.rank_damage_modifiers)
    notes.push(
      l("第 1–4 位伤害修正 ", "DMG by rank 1–4 ") +
        s.rank_damage_modifiers.split(" ").map(pct).join(" / "),
    );
  if (s.valid_modes)
    notes.push(
      l("限形态 ", "Mode ") +
        s.valid_modes
          .split(" ")
          .map((m) => (Object.hasOwn(modes, m) ? l(modes[m], m) : m))
          .join(" / "),
    );
  if (s.starting_cooldown && Number(s.starting_cooldown) > 0)
    notes.push(
      l("初始冷却 ", "Initial cooldown ") +
        s.starting_cooldown +
        l(" 回合", " rounds"),
    );
  return notes;
}
export function SkillEffects({ skill: s }: { skill: Skill }) {
  const notes = skillNotes(s);
  const damage = s.dmg && s.dmg !== "0 0",
    heal = s.heal && s.heal !== "0 0";
  const stats = [
    damage && s.dmg && l("伤害 ", "DMG ") + range(s.dmg),
    heal && s.heal && l("治疗 ", "Heal ") + range(s.heal),
    s.atk &&
      s.atk !== "0%" &&
      s.can_miss?.toLowerCase() !== "false" &&
      l("命中 ", "ACC ") + s.atk,
    s.crit &&
      s.is_crit_valid?.toLowerCase() !== "false" &&
      (damage || heal) &&
      l("暴击 ", "CRIT ") + s.crit,
  ]
    .filter(Boolean)
    .join(" · ");
  return (
    <>
      <b>{s.name}</b>
      <small>{targeting(s)}</small>
      {stats && <div className="mcHit">{stats}</div>}
      {s.details.map((e, i) => (
        <div className="mcEffect" key={i} title={e.id}>
          <div>
            {e.who && <span>{e.who}</span>}
            {e.unknown ? l("未解析效果 ", "Unresolved effect ") + e.id : e.text}
          </div>
          {(e.chance || e.note) && (
            <small>
              {[e.chance && l("基础概率 ", "Base chance ") + e.chance, e.note]
                .filter(Boolean)
                .join(" · ")}
            </small>
          )}
        </div>
      ))}
      {notes.length > 0 && <div className="mcExtra">{notes.join(" · ")}</div>}
      {s.details.length > 0 && (
        <details className="mcIds">
          <summary>{l("效果变量名", "Effect IDs")}</summary>
          {s.details.map((e, i) => (
            <code key={i}>{e.id}</code>
          ))}
        </details>
      )}
    </>
  );
}
