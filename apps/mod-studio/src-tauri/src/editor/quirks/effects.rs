use super::*;
macro_rules! local_format {
    ($lang:expr, $zh:literal, $en:literal $(,$arg:expr)* $(,)?)=>{
        if $lang==Language::English { format!($en $(,$arg)*) } else { format!($zh $(,$arg)*) }
    }
}
fn word(lang: Language, s: &str) -> &str {
    match s {
        "bleed" | "bleeding" => lang.pick("流血", "Bleed"),
        "poison" | "poisoned" => lang.pick("腐蚀", "Blight"),
        "disease" => lang.pick("疾病", "Disease"),
        "debuff" => lang.pick("减益", "Debuff"),
        "stun" => lang.pick("眩晕", "Stun"),
        "death_blow" => lang.pick("致死", "Death Blow"),
        "move" => lang.pick("位移", "Move"),
        "trap" => lang.pick("陷阱", "Trap"),
        "cove" => lang.pick("海湾", "Cove"),
        "crypts" => lang.pick("遗迹", "Ruins"),
        "warrens" => lang.pick("兽窟", "Warrens"),
        "weald" => lang.pick("荒野", "Weald"),
        "beast" => lang.pick("野兽", "Beast"),
        "eldritch" => lang.pick("异魔", "Eldritch"),
        "man" => lang.pick("人类", "Human"),
        "unholy" | "Unholy" => lang.pick("邪秽", "Unholy"),
        "husk" => lang.pick("空壳", "Husk"),
        "gambling" => lang.pick("赌博", "Gambling"),
        "brothel" => lang.pick("妓院", "Brothel"),
        "meditation" => lang.pick("冥想", "Meditation"),
        "Treasure" => lang.pick("财宝", "Treasure"),
        "Haunted" => lang.pick("闹鬼", "Haunted"),
        "Reflective" => lang.pick("反光", "Reflective"),
        "Body" => lang.pick("尸体", "Body"),
        "Food" => lang.pick("食物", "Food"),
        "Drink" => lang.pick("饮品", "Drink"),
        "Fountain" => lang.pick("喷泉", "Fountain"),
        "Worship" => lang.pick("崇拜", "Worship"),
        "Torture" => lang.pick("拷问", "Torture"),
        "All" => lang.pick("所有", "all"),
        "add_currency" => lang.pick("获得金币", "gain gold"),
        "remove_currency" => lang.pick("损失金币", "lose gold"),
        "add_trinket" => lang.pick("获得饰品", "gain trinket"),
        "remove_trinket" => lang.pick("失去饰品", "lose trinket"),
        "divine_grace" => lang.pick("神圣恩典", "Divine Grace"),
        "inspiring_tune" => lang.pick("振奋曲", "Inspiring Tune"),
        "wyrd_reconstruction" => lang.pick("怪异重构", "Wyrd Reconstruction"),
        "gods_comfort" => lang.pick("神之慰藉", "God's Comfort"),
        _ => s,
    }
}
fn num(n: f64) -> String {
    format!("{}", (n * 100.0).round() / 100.0)
}
fn condition(lang: Language, b: &Value) -> String {
    let f = b["rule_data"]["float"].as_f64().unwrap_or_default();
    let s = word(lang, b["rule_data"]["string"].as_str().unwrap_or(""));
    let rule = match b["rule_type"].as_str().unwrap_or("always") {
        "always" => return String::new(),
        "lightabove" => local_format!(lang, "火光 > {}", "Torch > {}", num(f)),
        "lightbelow" => local_format!(lang, "火光 < {}", "Torch < {}", num(f)),
        "hpbelow" => local_format!(lang, "生命 < {}%", "HP < {}%", num(f * 100.0)),
        "hpabove" => local_format!(lang, "生命 > {}%", "HP > {}%", num(f * 100.0)),
        "stress_above" => local_format!(lang, "压力 > {}", "Stress > {}", num(f)),
        "in_dungeon" | "in_activity" => local_format!(lang, "在{s}", "In {s}"),
        "monsterType" | "attacking_monster_type" => local_format!(lang, "对{s}", "Vs. {s}"),
        "in_mode" => local_format!(lang, "处于 {s} 模式", "In {s} mode"),
        "target_is_stealthed" => lang.pick("目标潜行", "Stealthed target").into(),
        "monster_type_count_min" => local_format!(
            lang,
            "敌方至少有 {} 个{s}",
            "Enemy count ({s}) ≥ {}",
            num(f)
        ),
        "firstroundonly" => lang.pick("首回合", "First round").into(),
        "meleeonly" => lang.pick("近战", "Melee").into(),
        "rangedonly" => lang.pick("远程", "Ranged").into(),
        "in_camp" => lang.pick("扎营时", "Camping").into(),
        "in_corridor" => lang.pick("走廊中", "In corridors").into(),
        "walking_backwards" => lang.pick("后退时", "Walking backwards").into(),
        "no_trinkets" => lang.pick("未装备饰品", "No trinkets").into(),
        "skill" => local_format!(lang, "使用{s}", "Using {s}"),
        "actorStatus" | "is_actor_status" => local_format!(lang, "处于{s}状态", "While {s}"),
        rule => format!("{rule} {s} {}", num(f)),
    };
    if b["is_false_rule"] == true {
        local_format!(lang, "不满足「{rule}」时，", "Unless {rule}, ")
    } else {
        if lang == Language::English {
            format!("{rule}, ")
        } else {
            format!("{}时，", rule.trim_end_matches('时'))
        }
    }
}
pub(super) fn tooltip(b: &Value) -> String {
    format!(
        "buff_stat_tooltip_{}_{}",
        b["stat_type"].as_str().unwrap_or(""),
        b["stat_sub_type"].as_str().unwrap_or("")
    )
}
fn buff(lang: Language, b: &Value, strings: &BTreeMap<u32, String>, paired: bool) -> String {
    let kind = b["stat_type"].as_str().unwrap_or("");
    let sub = b["stat_sub_type"].as_str().unwrap_or("");
    let n = b["amount"].as_f64().unwrap_or(0.);
    let value = |x: f64| format!("{}{}", if x > 0.0 { "+" } else { "" }, num(x));
    let percent = format!("{}%", value(n * 100.));
    let label = match kind {
        "combat_stat_add" | "combat_stat_multiply" => {
            let stat = match sub {
                "damage_low" | "damage_high" if paired => lang.pick("伤害", "DMG"),
                "damage_low" => lang.pick("最低伤害", "Min DMG"),
                "damage_high" => lang.pick("最高伤害", "Max DMG"),
                "attack_rating" => lang.pick("精准", "ACC"),
                "defense_rating" => lang.pick("闪避", "DODGE"),
                "speed_rating" => lang.pick("速度", "SPD"),
                "crit_chance" => lang.pick("暴击率", "CRIT"),
                "protection_rating" => lang.pick("防御", "PROT"),
                "max_hp" => lang.pick("最大生命", "Max HP"),
                "riposte_on_hit_chance" => lang.pick("命中时反击概率", "Riposte on hit"),
                "riposte_on_miss_chance" => lang.pick("未命中时反击概率", "Riposte on miss"),
                _ => sub,
            };
            let amount = match (kind, sub) {
                ("combat_stat_add", "attack_rating" | "defense_rating") => value(n * 100.),
                ("combat_stat_add", "speed_rating" | "max_hp" | "damage_low" | "damage_high") => {
                    value(n)
                }
                _ => percent,
            };
            return format!("{}{stat} {amount}", condition(lang, b));
        }
        "resistance" => {
            return local_format!(
                lang,
                "{}{}抗性 {percent}",
                "{}{} Resist {percent}",
                condition(lang, b),
                word(lang, sub)
            )
        }
        "resolve_check_percent" => lang.pick("美德概率", "Virtue chance"),
        "scouting_chance" => lang.pick("侦察概率", "Scouting chance"),
        "food_consumption_percent" => lang.pick("食物消耗", "Food consumption"),
        "stress_dmg_received_percent" => lang.pick("受到的压力", "Stress received"),
        "stress_heal_received_percent" => lang.pick("受到的压力治疗", "Stress healing received"),
        "hp_heal_percent" => lang.pick("治疗技能效果", "Healing skills"),
        "hp_heal_received_percent" => lang.pick("受到的治疗", "Healing received"),
        "damage_received_percent" => lang.pick("受到的伤害", "Damage taken"),
        "crit_received_chance" => lang.pick("被暴击概率", "Chance to be crit"),
        "party_surprise_chance" => lang.pick("我方惊慌概率", "Party surprised"),
        "monsters_surprise_chance" => lang.pick("敌方惊慌概率", "Enemies surprised"),
        "upgrade_discount" if sub == "armour" => {
            lang.pick("防具升级折扣", "Armor upgrade discount")
        }
        "upgrade_discount" if sub == "weapon" => {
            lang.pick("武器升级折扣", "Weapon upgrade discount")
        }
        "ignore_stealth" => {
            return local_format!(lang, "{}无视潜行", "{}Ignore stealth", condition(lang, b))
        }
        "stress_on_miss" | "stress_from_idle_in_town" => {
            return local_format!(
                lang,
                "{}{}压力 {}",
                "{}{}Stress {}",
                condition(lang, b),
                if kind == "stress_on_miss" {
                    lang.pick("失手时", "On miss, ")
                } else {
                    lang.pick("城镇闲置时", "While idle in town, ")
                },
                value(n)
            )
        }
        "activity_side_effect_chance" => {
            return local_format!(
                lang,
                "{}{}事件权重 {}",
                "{}{} event weight {}",
                condition(lang, b),
                word(lang, sub),
                value(n)
            )
        }
        "shard_consume_percent" => lang.pick("碎片消耗", "Shard consumption"),
        "bleed_chance" => lang.pick("流血概率", "Bleed chance"),
        "poison_chance" => lang.pick("腐蚀概率", "Blight chance"),
        "debuff_chance" => lang.pick("减益概率", "Debuff chance"),
        "move_chance" => lang.pick("位移概率", "Move chance"),
        "stun_chance" => lang.pick("眩晕概率", "Stun chance"),
        "ambush_chance" => lang.pick("夜袭概率", "Ambush chance"),
        "stress_heal_percent" => lang.pick("压力治疗效果", "Stress healing"),
        "starving_damage_percent" => lang.pick("饥饿伤害", "Hunger damage"),
        "damage_reflect_percent" => lang.pick("伤害反弹", "Damage reflection"),
        "hp_dot_poison_amount_percent" => lang.pick("腐蚀伤害", "Blight damage"),
        "hp_dot_heal_duration_received_percent" => {
            lang.pick("受到的持续治疗时长", "Healing over time duration received")
        }
        "hp_dot_bleed_duration_received_percent" => {
            lang.pick("受到的流血时长", "Bleed duration received")
        }
        "hp_dot_poison_duration_received_percent" => {
            lang.pick("受到的腐蚀时长", "Blight duration received")
        }
        "hp_dot_bleed_amount_received_percent" => {
            lang.pick("受到的流血伤害", "Bleed damage received")
        }
        "hp_dot_poison_amount_received_percent" => {
            lang.pick("受到的腐蚀伤害", "Blight damage received")
        }
        "hp_dot_heal" => {
            return local_format!(
                lang,
                "{}持续治疗 {}",
                "{}Healing per turn {}",
                condition(lang, b),
                value(n)
            )
        }
        "riposte" => return local_format!(lang, "{}反击", "{}Riposte", condition(lang, b)),
        "ignore_protection" => {
            return local_format!(lang, "{}无视防御", "{}Ignore PROT", condition(lang, b))
        }
        "disable_combat_skill_attribute" => {
            return local_format!(
                lang,
                "{}禁用{}类技能",
                "{}Disable {} skills",
                condition(lang, b),
                match sub {
                    "tag" => lang.pick("标记", "mark"),
                    "stress" => lang.pick("压力", "stress"),
                    "heal" => lang.pick("治疗", "heal"),
                    "daze" => lang.pick("迷乱", "daze"),
                    "guard" => lang.pick("守护", "guard"),
                    _ => word(lang, sub),
                }
            )
        }
        "quirk_tag_evolution_duration" => {
            return local_format!(
                lang,
                "怪癖 {sub} 进化时间 {}",
                "Quirk {sub} evolution time {}",
                value(n)
            )
        }
        _ => {
            return strings
                .get(&key_id(&tooltip(b)))
                .filter(|s| !["%s", "%d", "%f", "%+", "{?"].iter().any(|p| s.contains(p)))
                .cloned()
                .unwrap_or_else(|| format!("{}{} {} {}", condition(lang, b), kind, sub, value(n)))
        }
    };
    format!("{}{label} {percent}", condition(lang, b))
}

pub(super) fn describe(
    lang: Language,
    q: &Value,
    buffs: &BTreeMap<String, Value>,
    strings: &BTreeMap<u32, String>,
    description: Option<&String>,
) -> String {
    let mut parts = Vec::new();
    if let Some(text) = description {
        parts.push(text.clone());
    }
    if let (Some(tag), Some(chance)) = (q["curio_tag"].as_str(), q["curio_tag_chance"].as_f64()) {
        if !tag.is_empty() && chance > 0. {
            parts.push(local_format!(
                lang,
                "{}% 概率强制调查{}奇物{}",
                "{}% chance to inspect {} curios{}",
                num(chance * 100.),
                word(lang, tag),
                if q["keep_loot"] == true {
                    lang.pick("并私吞战利品", " and keep the loot")
                } else {
                    ""
                }
            ));
        }
    }
    let ids = list(&q["buffs"]);
    // Some mods encode formatted labels as zero-cost upgrade discounts.
    // Keep those labels apart from the actual modifiers so equivalent values
    // are not counted twice when an author presents the number first.
    let mut labels = Vec::new();
    let mut modes = BTreeMap::<String, Vec<String>>::new();
    for id in &ids {
        let Some(b) = buffs.get(*id) else {
            if description.is_none() {
                parts.push(local_format!(lang, "未解析增益 {id}", "Unknown buff {id}"))
            }
            continue;
        };
        let sub = b["stat_sub_type"].as_str().unwrap_or("");
        let paired = matches!(sub, "damage_low" | "damage_high")
            && ids.iter().filter_map(|k| buffs.get(*k)).any(|other| {
                other["stat_sub_type"]
                    == if sub == "damage_low" {
                        "damage_high"
                    } else {
                        "damage_low"
                    }
                    && [
                        "stat_type",
                        "rule_type",
                        "rule_data",
                        "amount",
                        "is_false_rule",
                    ]
                    .iter()
                    .all(|k| other[*k] == b[*k])
            });
        if b["stat_type"] == "disable_combat_skill_attribute"
            && b["rule_type"] == "in_mode"
            && b["is_false_rule"] != true
        {
            if let Some(mode) = b["rule_data"]["string"].as_str() {
                let mut action = b.clone();
                action["rule_type"] = json!("always");
                modes
                    .entry(buff(lang, &action, strings, false))
                    .or_default()
                    .push(mode.to_owned());
                continue;
            }
        }
        let text = buff(lang, b, strings, paired);
        if b["stat_type"] == "upgrade_discount" && !matches!(sub, "weapon" | "armour") {
            labels.push(text);
            continue;
        }
        if !parts.contains(&text)
            && (description.is_none() || q["show_explicit_buff_description"] == true)
        {
            parts.push(text);
        }
    }
    for (action, states) in modes {
        parts.push(local_format!(
            lang,
            "{} 模式下，{action}",
            "In mode {}, {action}",
            states.join(lang.pick("、", ", "))
        ));
    }
    for label in labels {
        let canonical = |s: &str| s.replace("所受压力伤害", "受到的压力").replace(" ", "");
        let duplicate = parts.iter().any(|p| {
            if p == &label {
                return true;
            }
            if let Some((stat, value)) = p.rsplit_once(' ') {
                if value.starts_with(['+', '-']) {
                    return canonical(&label) == canonical(&format!("{value}{stat}"));
                }
            }
            false
        });
        if !duplicate {
            parts.push(label);
        }
    }
    if parts.is_empty() {
        lang.pick(
            "未找到效果说明，可能由模组脚本控制",
            "No effect description available. This may be controlled by a mod script.",
        )
        .into()
    } else {
        parts.join(" · ")
    }
}
#[test]
fn combine_mod_labels_and_conditions() {
    let q = json!({"show_explicit_buff_description":true,"buffs":["normal","label","one","two"]});
    let buffs=serde_json::from_value(json!({
 "normal":{"stat_type":"resolve_check_percent","amount":0.1},
 "label":{"stat_type":"upgrade_discount","stat_sub_type":"formatted"},
 "one":{"stat_type":"disable_combat_skill_attribute","stat_sub_type":"tag","rule_type":"in_mode","rule_data":{"string":"A"}},
 "two":{"stat_type":"disable_combat_skill_attribute","stat_sub_type":"tag","rule_type":"in_mode","rule_data":{"string":"B"}}
 })).unwrap();
    let translations = BTreeMap::from([(
        key_id("buff_stat_tooltip_upgrade_discount_formatted"),
        "+10%美德概率".into(),
    )]);
    assert_eq!(
        describe(Language::Chinese, &q, &buffs, &translations, None),
        "美德概率 +10% · A、B 模式下，禁用标记类技能"
    );
}
