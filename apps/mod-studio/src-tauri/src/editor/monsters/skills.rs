//! Resolve each skill's references in its own content source before falling
//! back to official definitions. The displayed chance is the file's base roll.
use super::*;
use quirks::{definitions, effects, list};
type Names = BTreeMap<u32, String>;
#[derive(Default)]
pub(super) struct Library {
    effects: BTreeMap<String, Value>,
    buffs: BTreeMap<String, Value>,
}
fn get<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or_default()
}
fn enabled(v: &Value, k: &str) -> bool {
    matches!(get(v, k), "1" | "true" | "True")
}
fn signed(n: &str) -> String {
    if n.starts_with(['-', '+']) || n == "0" {
        n.to_owned()
    } else {
        format!("+{n}")
    }
}
fn percent(n: &str) -> String {
    if let Ok(x) = n.parse::<f64>() {
        format!("{}%", (x * 10000.).round() / 100.)
    } else {
        n.to_owned()
    }
}
fn name<'a>(names: &'a Names, prefix: &str, id: &'a str) -> &'a str {
    names
        .get(&key_id(&format!("{prefix}{id}")))
        .map(String::as_str)
        .unwrap_or(id)
}

impl Library {
    pub(super) fn load(
        roots: &[(PathBuf, String)],
        rows: &[Value],
        base: &Self,
        wanted: &mut BTreeSet<u32>,
    ) -> Self {
        let used: BTreeSet<_> = rows
            .iter()
            .flat_map(|m| m["skills"].as_array().unwrap())
            .flat_map(|s| list(&s["effect"]))
            .collect();
        let mut lib = Self::default();
        if used.is_empty() {
            return lib;
        }
        for (root, _) in roots {
            for p in files(root, "effects", ".effects.darkest") {
                let Ok(s) = fs::read_to_string(p) else {
                    continue;
                };
                for line in s.trim_start_matches('\u{feff}').lines() {
                    let Some(raw) = line.trim().strip_prefix("effect:") else {
                        continue;
                    };
                    let effect = fields(raw);
                    let id = get(&effect, "name");
                    if !id.is_empty() {
                        lib.effects.entry(id.to_owned()).or_insert(effect);
                    }
                }
            }
        }
        let mut buffs = definitions(roots, "shared/buffs", "buffs.json", "buffs");
        for id in used {
            if let Some(e) = base.effects.get(id) {
                lib.effects
                    .entry(id.to_owned())
                    .or_insert_with(|| e.clone());
            }
            let Some(e) = lib.effects.get(id) else {
                continue;
            };
            for field in [
                "summon_monsters",
                "set_monster_class_id",
                "set_monster_class_ids",
            ] {
                for class in get(e, field).split_whitespace() {
                    wanted.insert(key_id(&format!("str_monstername_{class}")));
                }
            }
            if let Some(s) = e["disease"].as_str().filter(|s| *s != "any") {
                wanted.insert(key_id(&format!("str_quirk_name_{s}")));
            }
            if let Some(k) = e["bark"].as_str() {
                wanted.insert(key_id(k));
            }
            for b in list(&e["buff_ids"]) {
                if lib.buffs.contains_key(b) {
                    continue;
                }
                if let Some(data) = buffs
                    .remove(b)
                    .map(|x| x.0)
                    .or_else(|| base.buffs.get(b).cloned())
                {
                    wanted.insert(key_id(&effects::tooltip(&data)));
                    lib.buffs.insert(b.to_owned(), data);
                }
            }
        }
        // Mods can reuse an official buff that no official enemy uses.
        if base.effects.is_empty() {
            lib.buffs
                .extend(buffs.into_iter().map(|(k, (v, _))| (k, v)));
        }
        lib
    }
    pub(super) fn describe(&self, skill: &Value, names: &Names, lang: Language) -> Value {
        let mut out = vec![];
        for id in list(&skill["effect"]) {
            let Some(e) = self.effects.get(id) else {
                out.push(json!({"id":id,"unknown":true}));
                continue;
            };
            let mut body = self.body(e, names, lang);
            // A few vanilla entries are hooks. Keep them separate from
            // numeric effects instead of inventing a bonus from the name.
            if body.is_empty() {
                body = match id {
                    "red seed attack heal"
                        if get(skill, "damage_heal_base_class_ids") == "spire" =>
                    {
                        lang.pick(
                            "造成伤害时为破裂水晶怪恢复生命",
                            "Damage dealt heals the Fracture",
                        )
                    }
                    "Tongue Hit" => lang.pick(
                        "舌击命中事件，未列出额外数值",
                        "Tongue hit event, no extra values listed",
                    ),
                    "Average Feed Debuff" => lang.pick(
                        "进食后的减益，未列出属性变化",
                        "Post-feeding debuff, no stat change listed",
                    ),
                    _ => "",
                }
                .into();
            }
            let who = match get(e, "target")
                .split_whitespace()
                .next()
                .unwrap_or("target")
            {
                "performer" => lang.pick("自身", "Self"),
                "performer_group_other" => lang.pick("其他友军", "Other allies"),
                "performer_group" => lang.pick("己方全体", "All allies"),
                "global" => lang.pick("全局", "Global"),
                "target" if get(skill, "target").contains('@') => lang.pick("友方目标", "Ally"),
                "target" => lang.pick("目标", "Target"),
                s => s,
            };
            let mut notes = Vec::new();
            if let Some(n) = e["virtue_blockable_chance"].as_str() {
                notes.push(format!(
                    "{} {n}",
                    lang.pick("美德抵挡率", "Virtue block chance")
                ));
            }
            if get(e, "buff_duration_type") == "combat_end" || get(e, "duration") == "-1" {
                notes.push(lang.pick("持续至战斗结束", "Until combat ends").into())
            } else if let Some(n) = e["duration"].as_str().filter(|s| *s != "0") {
                notes.push(format!(
                    "{n} {}",
                    lang.pick("回合", if n == "1" { "round" } else { "rounds" })
                ));
            }
            if enabled(e, "on_miss") {
                notes.push(
                    if get(e, "on_hit") == "false" {
                        lang.pick("仅未命中时", "On miss only")
                    } else {
                        lang.pick("未命中也触发", "Also on miss")
                    }
                    .into(),
                )
            }
            if enabled(e, "apply_once") && get(skill, "target").contains('~') {
                notes.push(lang.pick("只触发一次", "Once per use").into())
            }
            out.push(json!({"id":id,"who":who,"text":body,"unknown":body.is_empty(),"chance":e["chance"],"note":notes.join(" · ")}));
        }
        Value::Array(out)
    }
    fn body(&self, e: &Value, names: &Names, lang: Language) -> String {
        let l = |zh, en| lang.pick(zh, en);
        let v = |key: &str| get(e, key);
        let mut parts = vec![];
        for (key, zh, en) in [
            ("dotBleed", "流血，每回合伤害", "Bleed, damage per round"),
            ("dotPoison", "腐蚀，每回合伤害", "Blight, damage per round"),
            ("dotBurn", "灼烧，每回合伤害", "Burn, damage per round"),
            (
                "dotStress",
                "恐惧，每回合压力 +",
                "Horror, stress per round +",
            ),
            (
                "dotHpHeal",
                "再生，每回合恢复生命",
                "Restoration, HP per round",
            ),
            ("stress", "压力 +", "Stress +"),
            ("healstress", "压力 −", "Stress −"),
            ("heal", "恢复生命", "Restore HP"),
            ("health_damage", "失去生命", "Lose HP"),
            ("torch_decrease", "火把亮度 −", "Torchlight −"),
            ("torch_increase", "火把亮度 +", "Torchlight +"),
        ] {
            if let Some(n) = e[key].as_str() {
                let label = l(zh, en);
                let sep = if label.ends_with(['+', '−']) {
                    ""
                } else {
                    " "
                };
                parts.push(format!("{label}{sep}{n}"));
            }
        }
        for (key, zh, en) in [
            ("stun", "眩晕", "Stun"),
            ("control", "魅惑并控制", "Charm and control"),
            ("push", "击退", "Push back"),
            ("pull", "拉近", "Pull forward"),
        ] {
            if let Some(n) = e[key].as_str() {
                let unit = if matches!(key, "push" | "pull") {
                    l("格", if n == "1" { "rank" } else { "ranks" })
                } else {
                    l("回合", if n == "1" { "round" } else { "rounds" })
                };
                parts.push(format!("{} {n} {unit}", l(zh, en)));
            }
        }
        for (key, zh, en) in [
            ("tag", "标记", "Mark"),
            ("untag", "移除标记", "Remove mark"),
            ("shuffleparty", "打乱全队站位", "Shuffle party"),
            ("instant_shuffle", "立即打乱站位", "Shuffle immediately"),
            ("shuffletarget", "随机改变站位", "Shuffle position"),
            ("dotShuffle", "每回合打乱站位", "Shuffle each round"),
            ("kill", "立即死亡", "Instant death"),
            ("riposte", "开启反击", "Enable riposte"),
            ("clear_riposte", "解除反击", "Remove riposte"),
            ("stealth", "进入潜行", "Stealth"),
            ("unstealth", "解除潜行", "Reveal"),
            ("cure", "清除流血和腐蚀", "Cure bleed and blight"),
            ("clear_debuff", "清除减益", "Clear debuffs"),
            ("clearguarding", "解除守护", "Stop guarding"),
            (
                "clearguarded",
                "解除被守护状态",
                "Remove protection by guard",
            ),
            ("capture", "俘获", "Capture"),
            (
                "capture_remove_from_party",
                "暂时移出队伍",
                "Temporarily remove from party",
            ),
            ("set_monster_class_reset_hp", "重置生命", "Reset HP"),
            (
                "set_monster_class_reset_buffs",
                "重置增减益",
                "Reset buffs and debuffs",
            ),
        ] {
            if e.get(key).is_some() && (v(key).is_empty() || enabled(e, key)) {
                parts.push(l(zh, en).to_owned())
            }
        }
        if enabled(e, "guard") {
            parts.push(
                if enabled(e, "swap_source_and_target") {
                    l("目标守护施放者", "Target guards caster")
                } else {
                    l("守护目标", "Guard target")
                }
                .into(),
            )
        }
        if let Some(id) = e["disease"].as_str() {
            let disease = match id {
                "any" => l("随机疾病", "random disease"),
                "disease_vampire_passive" => l("猩红诅咒", "Crimson Curse"),
                _ => name(names, "str_quirk_name_", id),
            };
            parts.push(format!("{} {disease}", l("感染", "Inflict")));
        }
        if v("actor_dot") == "egg" {
            parts.push(l("植入寄生卵", "Implant a parasitic egg").into())
        }
        if v("steal_buff_stat_type") == "hp_dot_poison" {
            parts.push(l("吸收腐蚀", "Absorb blight").into())
        }
        if v("steal_buff_source_type") == "bsrc_skill" {
            parts.push(l("吸收技能增益", "Steal skill buffs").into())
        }
        if let Some(n) = e["performer_rank_target"].as_str() {
            parts.push(format!("{} {n}", l("锁定位置", "Lock rank")))
        }
        if e.get("clear_rank_target").is_some() {
            parts.push(l("清除位置锁定", "Clear rank targeting").into())
        }
        if let Some(s) = e["set_mode"].as_str() {
            let mode = match s {
                "beast" => l("野兽形态", "beast form"),
                "human" => l("人形", "human form"),
                "land" => l("上岸", "on land"),
                "submerged" => l("潜入水中", "submerged"),
                "onscreen" => l("入场", "onscreen"),
                "offscreen" => l("离场", "offscreen"),
                "normal" => l("普通形态", "normal form"),
                "pawing" => l("刨地蓄力", "pawing"),
                _ => s,
            };
            parts.push(format!("{} {mode}", l("切换状态", "Change mode")));
        }
        for k in [
            "summon_monsters",
            "set_monster_class_id",
            "set_monster_class_ids",
        ] {
            let ids: Vec<_> = v(k).split_whitespace().collect();
            if ids.is_empty() {
                continue;
            }
            let summon = k == "summon_monsters";
            let weights: Vec<_> = v(if summon {
                "summon_chances"
            } else {
                "set_monster_class_chances"
            })
            .split_whitespace()
            .collect();
            let targets = ids
                .iter()
                .map(|id| name(names, "str_monstername_", id))
                .collect::<Vec<_>>()
                .join(l("、", ", "));
            if summon {
                let count = v("summon_count");
                parts.push(if lang == Language::Chinese {
                    format!("召唤 {count} 个单位（{targets}）")
                } else {
                    format!("Summon ×{count} ({targets})")
                });
            } else {
                parts.push(format!("{} {targets}", l("变为", "Transform into")));
            }
            if weights.len() > 1 && weights.len() == ids.len() {
                parts.push(format!("{} {}", l("权重", "Weights"), weights.join("∶")))
            }
        }
        if v("buff_type") == "hp_heal_received_percent" {
            parts.push(format!(
                "{} {}",
                l("受到的治疗", "Healing received"),
                signed(v("buff_amount"))
            ))
        }
        if let Some(n) = e["damage_low_multiply"].as_str() {
            let bonus = signed(&percent(n));
            let kind = if v("keyStatus") == "tagged" {
                l("对标记目标伤害", "DMG vs marked")
            } else if enabled(e, "riposte") {
                l("反击伤害", "Riposte DMG")
            } else {
                l("伤害", "DMG")
            };
            if v("damage_high_multiply") == n {
                parts.push(format!("{kind} {bonus}"))
            } else {
                parts.push(format!("{} {bonus}", l("最低伤害", "Min DMG")))
            }
        }
        if !v("damage_high_multiply").is_empty()
            && v("damage_high_multiply") != v("damage_low_multiply")
        {
            parts.push(format!(
                "{} {}",
                l("最高伤害", "Max DMG"),
                signed(&percent(v("damage_high_multiply")))
            ))
        }
        for (key, zh, en) in [
            ("attack_rating_add", "精准", "ACC"),
            ("defense_rating_add", "闪避", "Dodge"),
            ("protection_rating_add", "防御", "PROT"),
            ("speed_rating_add", "速度", "SPD"),
            ("speed_rating", "速度", "SPD"),
            ("crit_chance_add", "暴击率", "CRIT"),
            ("critical_rating", "暴击率", "CRIT"),
            ("initiative_change", "行动次数", "Actions"),
        ] {
            if let Some(n) = e[key].as_str() {
                let n = if matches!(key, "attack_rating_add" | "defense_rating_add") {
                    n.trim_end_matches('%')
                } else {
                    n
                };
                parts.push(format!("{} {}", l(zh, en), signed(n)))
            }
        }
        if let Some(buffs) = e.get("buff_ids") {
            let detail = effects::describe(lang, &json!({"buffs":buffs}), &self.buffs, names, None);
            if !detail.is_empty() {
                parts.push(detail)
            }
        }
        if let Some(k) = e["bark"].as_str() {
            parts.push(
                names
                    .get(&key_id(k))
                    .map(|s| format!("“{s}”"))
                    .unwrap_or_else(|| l("触发战斗台词", "Trigger combat dialogue").into()),
            )
        }
        parts.join(" · ")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordered_effects_and_base_chances() {
        let mut lib = Library::default();
        for raw in [
            r#".name "Bleed A".target "target" .chance 125% .dotBleed 3 .duration 2 .on_hit true .on_miss false"#,
            r#".name "Summon A" .target performer .summon_count 1 .summon_monsters a b .summon_chances 1 3 .on_miss true .apply_once true"#,
            r#".name shift .target performer .shuffletarget .chance 75%"#,
        ] {
            let row = fields(raw);
            lib.effects.insert(get(&row, "name").into(), row);
        }
        let names = Names::from([
            (key_id("str_monstername_a"), "甲".into()),
            (key_id("str_monstername_b"), "乙".into()),
        ]);
        let skill = fields(r#".effect "Bleed A" "Summon A" shift other .target ~12"#);
        let details = lib.describe(&skill, &names, Language::Chinese);
        assert_eq!(details[0]["text"], "流血，每回合伤害 3");
        assert_eq!(details[0]["chance"], "125%");
        assert_eq!(details[0]["note"], "2 回合");
        assert_eq!(details[1]["who"], "自身");
        assert_eq!(details[1]["text"], "召唤 1 个单位（甲、乙） · 权重 1∶3");
        assert_eq!(details[1]["note"], "未命中也触发 · 只触发一次");
        assert_eq!(details[2]["chance"], "75%");
        assert_eq!(details[2]["text"], "随机改变站位");
        assert_eq!(details[3]["unknown"], true);
    }
    #[test]
    fn paired_damage_and_inline_buffs() {
        let mut lib = Library::default();
        lib.buffs.insert(
            "speed".into(),
            json!({"stat_type":"combat_stat_add","stat_sub_type":"speed_rating","amount":2}),
        );
        let effect = fields(
            r#".damage_low_multiply -33% .damage_high_multiply -33%.on_hit true .buff_ids "speed""#,
        );
        assert_eq!(
            lib.body(&effect, &Names::new(), Language::Chinese),
            "伤害 -33% · 速度 +2"
        );
    }
}
