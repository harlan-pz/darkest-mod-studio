use crate::*;
use saves::number;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod stage_coach;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rules {
    mode: String,
    estate: String,
    pub dlc: Vec<String>,
    options: BTreeMap<String, Value>,
    pub skip_road: bool,
    #[serde(default)]
    pub unlock_buildings: bool,
}
const FLAGS: [&str; 10] = [
    "quest_select_warnings",
    "provision_warnings",
    "deck_based_stage_coach",
    "curio_tracker",
    "dd_mode",
    "corpses",
    "stall_penalty",
    "deaths_door_recovery_debuffs",
    "retreats_can_fail",
    "multiplied_enemy_crits",
];
const STANDARD: &str = "极暗地牢默认设置已锁定战斗规则";
const COURT: &str = "crimson_court";

pub(crate) fn dlc_paths(game: &Path) -> impl Iterator<Item = (&'static str, PathBuf)> + '_ {
    [
        ("musketeer", "445700_musketeer"),
        ("shieldbreaker", "702540_shieldbreaker"),
        ("color_of_madness", "735730_color_of_madness"),
        (
            "crimson_court",
            "580100_crimson_court/features/crimson_court",
        ),
        ("districts", "580100_crimson_court/features/districts"),
        ("flagellant", "580100_crimson_court/features/flagellant"),
        ("fires_edge", "4964110_fires_edge/features/fires_edge"),
        ("duelist", "4964110_fires_edge/features/duelist"),
        ("runaway", "4964110_fires_edge/features/runaway"),
        ("arena_mp", "1117860_arena_mp"),
    ]
    .into_iter()
    .map(|(id, path)| (id, game.join("dlc").join(path)))
    .filter(|(_, dir)| dir.is_dir())
}
pub fn installed(game: &Path) -> Vec<&'static str> {
    dlc_paths(game).map(|(id, _)| id).collect()
}
pub fn icons(game: &Path) -> BTreeMap<&'static str, String> {
    dlc_paths(game)
        .filter_map(|(id, path)| {
            catalog::png(&game.join("dlc"), &path.join("preview_icon.png"), 512_000)
                .ok()
                .map(|icon| (id, icon))
        })
        .collect()
}
impl Rules {
    fn validate(&self, old: Option<&Rules>, available: &[&str]) -> Result<(), String> {
        if !matches!(
            self.mode.as_str(),
            "base" | "radiant" | "new_game_plus" | "bloodmoon"
        ) {
            return Err("不支持该战役难度".into());
        }
        if let Some(prev) = old {
            if self.mode != prev.mode
                || self.estate != prev.estate
                || self.skip_road
                || self.unlock_buildings
            {
                return Err("已有战役不能重设难度、庄园名或跳过老路".into());
            }
            if !self.dlc.starts_with(&prev.dlc) {
                return Err("已启用的 DLC 不能关闭或重排".into());
            }
        } else if self.estate.trim().is_empty()
            || self.estate.chars().count() > 24
            || self.estate.chars().any(char::is_control)
        {
            return Err("请输入 1–24 个字符的庄园名".into());
        }
        let locked = matches!(self.mode.as_str(), "new_game_plus" | "bloodmoon");
        let has_court = self.dlc.iter().any(|x| x == COURT);
        if locked && has_court != (self.mode == "bloodmoon") {
            return Err("血月需要猩红庭院，狱火不能中途开启庭院".into());
        }
        let mut seen = BTreeSet::new();
        for id in &self.dlc {
            if !seen.insert(id)
                || (!available.contains(&id.as_str()) && !old.is_some_and(|p| p.dlc.contains(id)))
            {
                return Err(format!("DLC 重复或未安装：{id}"));
            }
        }
        let opt = &self.options;
        if opt.len() != 12
            || FLAGS
                .iter()
                .any(|k| !opt.get(*k).is_some_and(Value::is_boolean))
            || !matches!(
                opt.get("town_events").and_then(Value::as_str),
                Some("normal" | "off" | "plentiful")
            )
            || !matches!(
                opt.get("never_again").and_then(Value::as_str),
                Some("strict" | "permissive")
            )
        {
            return Err("战役规则不完整或值不支持".into());
        }
        if locked && old.is_some() {
            if opt.iter().any(|(k, v)| {
                !FLAGS[..4].contains(&k.as_str()) && old.unwrap().options.get(k) != Some(v)
            }) {
                return Err("血月和狱火不能调整高级规则".into());
            }
        } else if (locked && opt["dd_mode"] != true)
            || (opt["dd_mode"] == true
                && (FLAGS[5..].iter().any(|k| opt[*k] != true)
                    || opt["town_events"] != "normal"
                    || opt["never_again"] != "strict"))
        {
            return Err(STANDARD.into());
        }
        Ok(())
    }
}

const TEMPLATE_ERROR: &str = "开局模板不兼容，请在「开局设置」核对提供此文件的模组版本与优先级。";

fn read_template(file: &str, path: &Path) -> Result<Value, String> {
    let bad = || format!("{file} · {TEMPLATE_ERROR}");
    saves::plain(path).map_err(|_| bad())?;
    let template = catalog::resource_json(path).ok_or_else(bad)?;
    let data = &template["data"];
    let valid = match file {
        "persist.game.json" => {
            template["version"] == 2
                && data["inraid"] == true
                && data["raiddungeon"] == "tutorial"
                && data.get("applied_ugcs_1_0").is_none()
        }
        "persist.map.json" => template["version"] == 5 && data["map"].is_object(),
        "persist.upgrades.json" => template["version"] == 1 && data["purchases"].is_object(),
        "persist.loading_screen.json" => {
            template["version"] == 3 && data["background_texture_path"].is_string()
        }
        "persist.roster.json" => template["version"] == 513 && data["heroes"].is_object(),
        "persist.estate.json" => template["version"] == 34 && data["wallet"].is_object(),
        "persist.raid.json" => {
            template["version"] == 40993 && data["raid_instance"]["id"] == "tutorial"
        }
        _ => false,
    };
    valid.then_some(template).ok_or_else(bad)
}

pub fn template_name(file: &str) -> Option<String> {
    let lower = file.replace('\\', "/").to_ascii_lowercase();
    let name = lower.strip_prefix("scripts/starting_save/")?;
    // Notes, editor backups and OS metadata are not save templates.
    (name.starts_with("persist.") && name.ends_with(".json")).then(|| name.to_owned())
}

#[derive(Debug)]
pub struct TemplateIssue {
    pub owner: Option<String>,
    pub detail: String,
    pub party_mismatch: bool,
}
impl TemplateIssue {
    fn at(item: &catalog::Entry, detail: String) -> Self {
        let name = item.record["title"].as_str().unwrap_or_default();
        Self {
            owner: item.record["id"].as_str().map(str::to_owned),
            party_mismatch: false,
            detail: if name.is_empty() {
                detail
            } else {
                format!("{name} · {detail}")
            },
        }
    }
}

struct Opening {
    files: BTreeMap<String, Value>,
    party: Vec<String>,
}

const PARTY_ERROR: &str = "老路出战名单与初始名册不匹配，请核对任务和名册的模组优先级。";
fn participants(raid: &Value, roster: &Value) -> Option<Vec<String>> {
    let heroes = roster["data"]["heroes"].as_object()?;
    let ids = raid["data"]["party"]["heroes"].as_array()?;
    if ids.is_empty() {
        return None;
    }
    let mut party = Vec::new();
    for raw in ids {
        let id = raw.as_u64()?.to_string();
        if party.contains(&id) || !heroes.get(&id)?.is_object() {
            return None;
        }
        party.push(id);
    }
    Some(party)
}

// A roster can select skills for additional heroes without supplying purchases.
// Only fill in initial, rank-zero selections absent from the vanilla unlocks.
fn add_starting_skills(roster: &Value, upgrades: &mut Value) -> Result<(), String> {
    let purchases = upgrades["data"]["purchases"]
        .as_object_mut()
        .ok_or(TEMPLATE_ERROR)?;
    let heroes = roster["data"]["heroes"].as_object().ok_or(TEMPLATE_ERROR)?;
    let existing: std::collections::HashSet<_> = purchases
        .values()
        .filter_map(|p| p["instance_number"].as_u64())
        .collect();
    for (id, hero) in heroes {
        let (Ok(instance), Some(class)) = (id.parse::<u32>(), hero["heroClass"].as_str()) else {
            continue;
        };
        if existing.contains(&u64::from(instance)) {
            continue;
        }
        unlock_skills(purchases, instance, class, hero);
    }
    Ok(())
}

fn unlock_skills(
    purchases: &mut serde_json::Map<String, Value>,
    instance: u32,
    class: &str,
    hero: &Value,
) {
    for group in ["selected_combat_skills", "selected_camping_skills"] {
        let Some(skills) = hero["skills"][group].as_object() else {
            continue;
        };
        for (skill, rank) in skills {
            if rank != 0 {
                continue;
            }
            let key = format!("{class}.{skill}");
            // The game identifies purchases by (tree_id, instance_number).
            // Two heroes of the same class can own the same skill.
            let tree = editor::key_id(&key);
            let key = if purchases.contains_key(&key) {
                format!("{key}.{instance}")
            } else {
                key
            };
            purchases.entry(key).or_insert_with(|| {
                json!({
                    "instance_number":instance, "tree_id":tree,
                    "requirement_code":"0", "is_purchased":true
                })
            });
        }
    }
}

// Only the top provider of each file contributes to the opening.
fn starting_files<'a>(
    game: &Path,
    mods: impl IntoIterator<Item = &'a catalog::Entry>,
    require_party: bool,
) -> Result<Opening, TemplateIssue> {
    let mut sources = BTreeMap::new();
    let mut files = BTreeMap::new();
    for item in mods {
        for file in &item.files {
            let Some(name) = template_name(file) else {
                continue;
            };
            if files.contains_key(&name) {
                continue;
            }
            let value = read_template(&name, &item.root.join(file))
                .map_err(|reason| TemplateIssue::at(item, reason))?;
            sources.insert(name.clone(), item);
            files.insert(name, value);
        }
    }
    let roster = "persist.roster.json";
    let raid = "persist.raid.json";
    let upgrades = "persist.upgrades.json";
    if let Some(provider) = sources
        .get(roster)
        .filter(|_| !files.contains_key(upgrades))
    {
        let mut base = read_template(upgrades, &game.join("scripts/starting_save").join(upgrades))
            .map_err(|detail| TemplateIssue {
                owner: None,
                party_mismatch: false,
                detail,
            })?;
        add_starting_skills(&files[roster], &mut base)
            .map_err(|reason| TemplateIssue::at(provider, reason))?;
        files.insert(upgrades.to_owned(), base);
    }
    for key in [roster, raid] {
        if !files.contains_key(key) {
            let value = catalog::json_file(&game.join("scripts/starting_save").join(key))
                .ok_or_else(|| TemplateIssue {
                    owner: None,
                    party_mismatch: false,
                    detail: format!("无法读取开局模板 {key}"),
                })?;
            files.insert(key.to_owned(), value);
        }
    }
    let party = if require_party {
        participants(&files[raid], &files[roster]).ok_or_else(|| {
            let labels = [raid, roster].map(|key| {
                let title = sources
                    .get(key)
                    .and_then(|e| e.record["title"].as_str())
                    .unwrap_or("Darkest Dungeon");
                format!("{key} ({title})")
            });
            TemplateIssue {
                owner: sources
                    .get(raid)
                    .or_else(|| sources.get(roster))
                    .and_then(|e| e.record["id"].as_str())
                    .map(str::to_owned),
                party_mismatch: true,
                detail: format!("{} · {PARTY_ERROR}", labels.join(" / ")),
            }
        })?
    } else {
        Vec::new()
    };
    Ok(Opening { files, party })
}

pub fn check_opening<'a>(
    game: &Path,
    mods: impl IntoIterator<Item = &'a catalog::Entry>,
) -> Result<(), TemplateIssue> {
    starting_files(game, mods, true).map(|_| ())
}

// The game can read its own JSON templates, then serializes them as DSON on save.
pub fn seed<'a>(
    l: &Locations,
    slot: &Path,
    c: &Rules,
    mods: impl IntoIterator<Item = &'a catalog::Entry>,
) -> Result<(), String> {
    c.validate(None, &installed(&l.game))?;
    let mods: Vec<_> = mods.into_iter().collect();
    let Opening {
        files: overrides,
        party,
    } = starting_files(&l.game, mods.iter().copied(), c.skip_road).map_err(|issue| issue.detail)?;
    let parent = slot.parent().ok_or("存档路径无效")?;
    fs::create_dir_all(parent).map_err(err)?;
    let stage = parent.join(format!(
        ".studio-start-{}-{}",
        std::process::id(),
        saves::now()
    ));
    fs::create_dir(&stage).map_err(err)?;
    let result = (|| -> Result<(), String> {
        let source = l.game.join("scripts/starting_save");
        let load = |file: &str| {
            if let Some(template) = overrides.get(file) {
                return Ok(template.clone());
            }
            catalog::json_file(&source.join(file)).ok_or_else(|| format!("无法读取开局模板 {file}"))
        };
        let write =
            |name: &str, file: &Value| fs::write(stage.join(name), file.to_string()).map_err(err);
        let mut game = load("persist.game.json")?;
        if game["version"] != 2 || game["data"]["raiddungeon"] != "tutorial" {
            return Err("开局模板版本不支持".into());
        }
        let data = &mut game["data"];
        data["estatename"] = json!(c.estate);
        data["game_mode"] = json!(c.mode);
        data["dd_options_altered"] = json!(c.options["dd_mode"] == false && c.mode != "radiant");
        let options: serde_json::Map<String, Value> = c
            .options
            .iter()
            .map(|(k, v)| {
                (
                    k.clone(),
                    if let Some(flag) = v.as_bool() {
                        json!([flag as u8])
                    } else {
                        v.clone()
                    },
                )
            })
            .collect();
        data["profile_options"] = json!({"values":options});
        data["dlc_init"] = json!(true);
        data["dlc"] = Value::Object(
            c.dlc
                .iter()
                .enumerate()
                .map(|(i, name)| (i.to_string(), json!({"name":name,"source":"dlc"})))
                .collect(),
        );
        let mut estate = load("persist.estate.json")?;
        let mut roster = load("persist.roster.json")?;
        let raid = load("persist.raid.json")?;
        if c.skip_road {
            data["inraid"] = json!(false);
            data["raiddungeon"] = json!("none");
            let reward = &raid["data"]["raid_instance"]["completion_reward"];
            let gold = &reward["items_definition"]["items"]["0"];
            let wallet = &mut estate["data"]["wallet"]["0"];
            let heroes = roster["data"]["heroes"]
                .as_object_mut()
                .ok_or("缺少初始英雄")?;
            if gold["type"] != "gold" || wallet["type"] != "gold" {
                return Err("老路奖励模板不兼容".into());
            }
            let reward_gold = gold["amount"].as_u64().ok_or("缺少老路金币奖励")?;
            wallet["amount"] = json!(wallet["amount"]
                .as_u64()
                .and_then(|n| n.checked_add(reward_gold))
                .ok_or("老路奖励模板不兼容")?);
            let xp = reward["resolve_xp"].as_u64().ok_or("缺少老路经验奖励")?;
            // Credit just the Old Road. The loader also expects the empty collections.
            write(
                "persist.progression.json",
                &json!({"version":2,"data":{
                    "dungeon":{}, "completed_plot_quests_data":{}, "total_recruited_stage_coach_heroes":0,
                    "total_quests_finished":1, "total_successful_quests_finished":1,
                    "last_quest_played_successfully":true, "last_quest_played_id":0, "last_quest_played_xp":xp,
                    "last_raid_success":true, "last_raid_was_a_plot_quest":true, "last_raid_quest_id":0,
                    "achievements":{}, "real_achievements":{}, "flashback_completion_counts":{}
                }}),
            )?;
            // Reserve heroes were not on the Old Road and earn no completion XP.
            for id in party {
                let hero = heroes.get_mut(&id).ok_or(PARTY_ERROR)?;
                hero["resolveXp"] = json!(hero["resolveXp"]
                    .as_u64()
                    .and_then(|n| n.checked_add(xp))
                    .ok_or("初始英雄格式不支持")?);
            }
            let mut upgrades = load("persist.upgrades.json")?;
            let town = stage_coach::first_visit(&l.game, c, &mods, &mut roster, &mut upgrades)?;
            write("persist.town.json", &town)?;
            write("persist.upgrades.json", &upgrades)?;
        }
        for name in [
            "persist.map.json",
            "persist.loading_screen.json",
            "persist.upgrades.json",
        ] {
            if c.skip_road && name == "persist.upgrades.json" {
                continue;
            }
            if overrides.contains_key(name) {
                write(name, &load(name)?)?;
                continue;
            }
            let path = if name == "persist.map.json" && c.mode == "bloodmoon" {
                l.game.join("dlc/580100_crimson_court/features/crimson_court/modes/bloodmoon/scripts/starting_save").join(name)
            } else if name == "persist.map.json" && c.mode == "new_game_plus" {
                l.game
                    .join("modes/new_game_plus/scripts/starting_save")
                    .join(name)
            } else {
                source.join(name)
            };
            fs::copy(path, stage.join(name)).map_err(err)?;
        }
        write("persist.estate.json", &estate)?;
        write("persist.raid.json", &raid)?;
        write("persist.roster.json", &roster)?;
        write("persist.game.json", &game)?;
        saves::verify(slot, "empty")?;
        if slot.exists() {
            fs::remove_dir(slot).map_err(err)?
        }
        fs::rename(&stage, slot).map_err(err)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}

#[derive(Clone, Copy)]
pub(crate) struct Field<'a> {
    pub key: &'a str,
    pub start: usize,
    pub payload: usize,
    pub stop: usize,
}
struct Layout<'a> {
    fields: Vec<Field<'a>>,
    table: usize,
    data: usize,
    dlc: usize,
    options: usize,
}
fn align(i: usize) -> usize {
    (i + 3) & !3
}
pub(crate) fn fields(b: &[u8]) -> Option<Vec<Field<'_>>> {
    let (count, table, data) = (number(b, 44)?, number(b, 48)?, number(b, 60)?);
    if number(b, 0)? != 0xb101
        || number(b, 8)? != 64
        || number(b, 24)? != 64
        || number(b, 16)? + 64 != table
        || number(b, 20)? * 16 + 64 != table
        || count > 150000
        || table + count * 12 != data
        || data + number(b, 56)? != b.len()
    {
        return None;
    }
    let mut fields = Vec::new();
    for n in 0..count {
        let entry = table + 12 * n;
        let start = data + number(b, entry + 4)?;
        let stop = if n + 1 == count {
            b.len()
        } else {
            data + number(b, entry + 16)?
        };
        let len = (number(b, entry + 8)? >> 2) & 511;
        let payload = start + len;
        if len == 0 || payload > stop || stop > b.len() || b[payload - 1] != 0 {
            return None;
        }
        let key = std::str::from_utf8(&b[start..payload - 1]).ok()?;
        fields.push(Field {
            key,
            start,
            payload,
            stop,
        });
    }
    Some(fields)
}
fn layout(b: &[u8]) -> Option<Layout<'_>> {
    let (table, data) = (number(b, 48)?, number(b, 60)?);
    let fields = fields(b)?;
    let options = fields
        .windows(2)
        .position(|p| p[0].key == "profile_options" && p[1].key == "values")?
        + 2;
    let dlc = fields
        .windows(2)
        .position(|p| p[0].key == "dlc_init" && p[1].key == "dlc")?
        + 1;
    if fields.get(1)?.key != "version"
        || number(b, align(fields[1].payload))? != 2
        || options + 12 > dlc
    {
        return None;
    }
    Some(Layout {
        fields,
        table,
        data,
        dlc,
        options,
    })
}
pub(crate) fn string(b: &[u8], f: Field) -> Option<String> {
    let i = align(f.payload);
    let size = number(b, i)?;
    if size == 0 || i + 4 + size != f.stop || b[f.stop - 1] != 0 {
        return None;
    }
    String::from_utf8(b[i + 4..f.stop - 1].to_vec()).ok()
}
pub fn inspect(b: &[u8]) -> Option<Rules> {
    let l = layout(b)?;
    let field = |k: &str| l.fields.iter().find(|f| f.key == k).copied();
    let mut options = BTreeMap::new();
    for &f in &l.fields[l.options..l.options + 12] {
        let value = if FLAGS.contains(&f.key) {
            let i = align(f.payload);
            if f.stop != i + 8 || number(b, i)? != 1 || number(b, i + 4)? > 1 {
                return None;
            }
            json!(number(b, i + 4)? == 1)
        } else if matches!(f.key, "town_events" | "never_again") {
            json!(string(b, f)?)
        } else {
            return None;
        };
        options.insert(f.key.to_string(), value);
    }
    if options.len() != 12 {
        return None;
    }
    let mut dlc = Vec::new();
    // presented_dlc is a separate list. Only the root-level dlc following dlc_init is active.
    let tail = &l.fields[l.dlc + 1..];
    if tail.len() % 3 != 0 {
        return None;
    }
    for group in tail.chunks_exact(3) {
        if group[0].key != dlc.len().to_string()
            || group[1].key != "name"
            || group[2].key != "source"
            || string(b, group[2])? != "dlc"
        {
            return None;
        }
        dlc.push(string(b, group[1])?);
    }
    Some(Rules {
        mode: string(b, field("game_mode")?)?,
        estate: string(b, field("estatename")?)?,
        options,
        dlc,
        skip_road: false,
        unlock_buildings: false,
    })
}

fn put(b: &mut [u8], i: usize, n: usize) {
    b[i..i + 4].copy_from_slice(&(n as u32).to_le_bytes())
}
fn push(b: &mut Vec<u8>, n: usize) {
    b.extend_from_slice(&(n as u32).to_le_bytes())
}
fn write_string(b: &mut Vec<u8>, s: &str) {
    b.resize(align(b.len()), 0);
    push(b, s.len() + 1);
    b.extend_from_slice(s.as_bytes());
    b.push(0)
}

// Copy opaque fields verbatim. Re-align the length-prefixed strings after a
// changed enum. The only supported tree extension is an append to the last DLC list.
fn patch(b: &[u8], old: &Rules, next: &Rules) -> Result<Vec<u8>, String> {
    let l = layout(b).ok_or("存档布局不兼容")?;
    let mut meta = b[..l.table].to_vec();
    let mut table = b[l.table..l.data].to_vec();
    let mut data = Vec::new();
    let mut altered = false;
    for (i, &f) in l.fields.iter().enumerate() {
        let offset = data.len();
        put(&mut table, i * 12 + 4, offset);
        data.extend_from_slice(&b[f.start..f.payload]);
        if (l.options..l.options + 12).contains(&i) {
            let val = &next.options[f.key];
            if let Some(flag) = val.as_bool() {
                data.resize(align(data.len()), 0);
                push(&mut data, 1);
                push(&mut data, flag as usize);
            } else {
                write_string(&mut data, val.as_str().ok_or("无效规则")?)
            }
        } else if f.key == "dd_options_altered" && f.stop == f.payload + 1 {
            altered = true;
            let changed = next
                .options
                .iter()
                .any(|(k, v)| !FLAGS[..4].contains(&k.as_str()) && old.options.get(k) != Some(v));
            data.push(if changed {
                (next.options["dd_mode"] == false) as u8
            } else {
                b[f.payload]
            });
        } else if f.stop > f.payload + 1 && (data.len() % 4 != f.payload % 4) {
            if !matches!(f.key, "name" | "source") {
                return Err(format!("存在未识别的变长字段 {0}，未修改存档", f.key));
            }
            write_string(&mut data, &string(b, f).ok_or("模组或 DLC 列表损坏")?);
        } else {
            data.extend_from_slice(&b[f.payload..f.stop]);
        }
    }
    if !altered {
        return Err("缺少战役选项状态".into());
    }
    let extra = next.dlc.len() - old.dlc.len();
    if extra > 0 {
        let objects = (meta.len() - 64) / 16;
        let parent = (number(&table, l.dlc * 12 + 8).unwrap() >> 11) & 0xfffff;
        let pos = 64 + parent * 16;
        if objects + extra > 0xfffff
            || parent + 1 + old.dlc.len() != objects
            || parent == 0
            || number(&meta, pos) != Some(0)
            || number(&meta, pos + 4) != Some(l.dlc)
            || number(&meta, pos + 8) != Some(old.dlc.len())
            || number(&meta, pos + 12) != Some(old.dlc.len() * 3)
            || number(&meta, 76) != Some(l.fields.len() - 1)
        {
            return Err("DLC 数据目录不兼容".into());
        }
        put(&mut meta, 76, l.fields.len() - 1 + extra * 3);
        put(&mut meta, pos + 8, next.dlc.len());
        put(&mut meta, pos + 12, next.dlc.len() * 3);
        for (i, id) in next.dlc.iter().enumerate().skip(old.dlc.len()) {
            let object = (meta.len() - 64) / 16;
            for n in [parent, table.len() / 12, 2, 2] {
                push(&mut meta, n)
            }
            for (key, value) in [
                (i.to_string(), None),
                ("name".into(), Some(id.as_str())),
                ("source".into(), Some("dlc")),
            ] {
                let field_id = key
                    .bytes()
                    .fold(0u32, |n, v| n.wrapping_mul(53).wrapping_add(v as u32));
                push(&mut table, field_id as usize);
                push(&mut table, data.len());
                push(
                    &mut table,
                    ((key.len() + 1) << 2)
                        | if value.is_none() {
                            (object << 11) | 1
                        } else {
                            0
                        },
                );
                data.extend_from_slice(key.as_bytes());
                data.push(0);
                if let Some(v) = value {
                    write_string(&mut data, v)
                }
            }
        }
    }
    let at = meta.len();
    for (i, n) in [
        (16, at - 64),
        (20, (at - 64) / 16),
        (44, table.len() / 12),
        (48, at),
        (56, data.len()),
        (60, at + table.len()),
    ] {
        put(&mut meta, i, n)
    }
    meta.extend(table);
    meta.extend(data);
    if inspect(&meta).as_ref() != Some(next) {
        return Err("新设置回读不一致".into());
    }
    let before = saves::read_dson(b).ok_or("无法验证原档")?;
    let after = saves::read_dson(&meta).ok_or("无法验证修改结果")?;
    if [
        "mods", "mode", "estate", "date", "elapsed", "inRaid", "dungeon",
    ]
    .iter()
    .any(|k| before[*k] != after[*k])
    {
        return Err("战役信息意外变化，已停止写入".into());
    }
    Ok(meta)
}
pub fn apply(l: &Locations, i: usize, token: &str, next: &Rules) -> Result<(), String> {
    let slot = saves::slot(l, i)?;
    saves::verify(&slot, token)?;
    if token == "empty" {
        return Err("空槽需在开局时设置".into());
    }
    let file = slot.join("persist.game.json");
    let bytes = fs::read(&file).map_err(err)?;
    let old = inspect(&bytes).ok_or("无法安全识别该存档的战役选项")?;
    next.validate(Some(&old), &installed(&l.game))?;
    if &old == next {
        return Ok(());
    }
    let output = patch(&bytes, &old, next)?;
    saves::automatic(l, i, token)?;
    let tmp = slot.parent().ok_or("槽位路径无效")?.join(format!(
        ".studio-options-{}-{}.tmp",
        std::process::id(),
        saves::now()
    ));
    let mut staged = fs::File::create_new(&tmp).map_err(err)?;
    let result = (|| -> Result<(), String> {
        use std::io::Write;
        staged.write_all(&output).map_err(err)?;
        staged.sync_all().map_err(err)?;
        drop(staged);
        if fs::read(&tmp).map_err(err)? != output {
            return Err("设置文件校验失败".into());
        }
        idle()?;
        saves::verify(&slot, token)?;
        fs::rename(&tmp, &file).map_err(err)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Rules {
        let mut options = BTreeMap::new();
        for k in FLAGS {
            options.insert(k.into(), json!(true));
        }
        options.insert("town_events".into(), json!("normal"));
        options.insert("never_again".into(), json!("strict"));
        Rules {
            mode: "base".into(),
            estate: "StudioTrial".into(),
            dlc: vec![],
            options,
            skip_road: false,
            unlock_buildings: false,
        }
    }
    #[test]
    fn enforce_difficulty_and_permanent_dlc() {
        let mut c = sample();
        let installed = ["crimson_court", "musketeer"];
        c.mode = "bloodmoon".into();
        assert!(c.validate(None, &installed).is_err());
        c.dlc.push(COURT.into());
        assert!(c.validate(None, &installed).is_ok());
        let mut next = c.clone();
        next.options
            .insert("quest_select_warnings".into(), json!(false));
        assert!(next.validate(Some(&c), &installed).is_ok());
        next.options.insert("corpses".into(), json!(false));
        assert!(next.validate(Some(&c), &installed).is_err());
        assert!(next.validate(None, &installed).is_err());
        let mut normal = sample();
        normal.dlc.push("musketeer".into());
        assert!(sample().validate(Some(&normal), &installed).is_err());
        assert!(c.validate(Some(&sample()), &installed).is_err());
        let mut skip = normal.clone();
        skip.skip_road = true;
        assert!(skip.validate(Some(&normal), &installed).is_err());
        skip.skip_road = false;
        skip.unlock_buildings = true;
        assert!(skip.validate(Some(&normal), &installed).is_err());
    }
    #[test]
    #[ignore = "requires an installed game"]
    fn local_openings() {
        let loc = catalog::locations().unwrap();
        let root = std::env::temp_dir().join(format!("dms-openings-{}", saves::now()));
        fs::create_dir(&root).unwrap();
        for road in [false, true] {
            let mut c = sample();
            c.skip_road = road;
            for unlock in [false, true] {
                c.unlock_buildings = unlock;
                let dir = root.join(format!("{road}-{unlock}"));
                seed(&loc, &dir, &c, []).unwrap();
                let game = catalog::json_file(&dir.join("persist.game.json")).unwrap();
                assert_eq!(game["data"]["inraid"], !road);
                assert_eq!(dir.join("persist.progression.json").is_file(), road);
                assert_eq!(dir.join("persist.town.json").is_file(), road);
                if road {
                    check_recruits(&dir);
                }
            }
        }
        let mut c = sample();
        c.skip_road = true;
        c.dlc = installed(&loc.game)
            .into_iter()
            .map(str::to_owned)
            .collect();
        for unlock in [false, true] {
            c.unlock_buildings = unlock;
            let dir = root.join(format!("dlc-{unlock}"));
            seed(&loc, &dir, &c, []).unwrap();
            check_recruits(&dir);
        }
        if std::env::var_os("DMS_KEEP_TEST_OPENINGS").is_some() {
            println!("Openings: {}", root.display());
        } else {
            fs::remove_dir_all(root).unwrap();
        }
    }
    fn check_recruits(dir: &Path) {
        let read = |name: &str| {
            catalog::json_file(&dir.join(format!("persist.{name}.json"))).unwrap()["data"].clone()
        };
        let roster = read("roster");
        let town = read("town");
        let upgrades = read("upgrades");
        let offers = town["buildings"]["stage_coach"]["store"]["hero_recruit"]["generated"]
            .as_object()
            .unwrap();
        assert_eq!(offers.len(), 2);
        assert_eq!(roster["heroes"].as_object().unwrap().len(), 2);
        for (class, skill) in [
            ("plague_doctor", "plague_grenade"),
            ("vestal", "divine_grace"),
        ] {
            let (id, hero) = offers
                .iter()
                .find(|(_, h)| h["heroClass"] == class)
                .unwrap();
            assert!(roster["heroes"].get(id).is_none());
            let guid = id.parse::<u64>().unwrap();
            assert!(guid < roster["nextGuid"].as_u64().unwrap());
            assert_eq!(hero["skills"]["selected_combat_skills"][skill], 0);
            for (key, n) in [
                ("selected_combat_skills", 4),
                ("selected_camping_skills", 3),
            ] {
                let skills = hero["skills"][key].as_object().unwrap();
                assert_eq!(skills.len(), n);
                for id in skills.keys() {
                    let tree = editor::key_id(&format!("{class}.{id}"));
                    assert!(upgrades["purchases"]
                        .as_object()
                        .unwrap()
                        .values()
                        .any(|p| p["instance_number"] == guid
                            && p["tree_id"] == tree
                            && p["is_purchased"] == true));
                }
            }
        }
    }
    #[test]
    #[ignore = "requires Strong Start and Sunward Isles in the installed Workshop library"]
    fn local_strong_start() {
        let loc = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&loc);
        let strong = &items["s:911382213"];
        let sunward = &items["s:1689234891"];
        assert!(!sunward.root.to_string_lossy().contains('/'));
        let root = std::env::temp_dir().join(format!("dms-strong-start-{}", saves::now()));
        let mut rules = sample();
        rules.dlc = installed(&loc.game)
            .into_iter()
            .map(str::to_owned)
            .collect();
        rules.estate = "DMS-QA".into();
        let file = "scripts/starting_save/persist.roster.json";
        let mut roster = catalog::json_file(&strong.root.join(file)).unwrap();
        for id in ["1", "2"] {
            roster["data"]["heroes"][id]["quirks"]["inner_peace"] =
                json!({"is_new":false,"is_locked":false,"mission_count":0});
        }
        let local = catalog::Entry {
            root: root.join("local"),
            files: vec![file.into()],
            ..Default::default()
        };
        fs::create_dir_all(local.root.join("scripts/starting_save")).unwrap();
        fs::write(local.root.join(file), roster.to_string()).unwrap();
        for skip in [false, true] {
            rules.skip_road = skip;
            let slot = root.join(if skip { "town" } else { "road" });
            seed(&loc, &slot, &rules, [&local, strong, sunward]).unwrap();
            let read = |name: &str| {
                catalog::json_file(&slot.join(format!("persist.{name}.json"))).unwrap()["data"]
                    .clone()
            };
            assert_eq!(
                read("game")["dlc"].as_object().unwrap().len(),
                rules.dlc.len()
            );
            assert!(rules.dlc.iter().any(|id| id == "color_of_madness"));
            assert_eq!(read("estate")["wallet"]["1"]["amount"], 10);
            assert_eq!(
                read("estate")["wallet"]["0"]["amount"],
                if skip { 5000 } else { 0 }
            );
            assert!(read("raid").to_string().contains("skeleton_key"));
            assert_eq!(
                read("upgrades")["purchases"].as_object().unwrap().len(),
                if skip { 28 } else { 14 }
            );
            for id in ["1", "2"] {
                let hero = &read("roster")["heroes"][id];
                assert!(hero["quirks"]["inner_peace"].is_object());
                assert_eq!(hero["resolveXp"], if skip { 2 } else { 0 });
            }
        }
        if std::env::var_os("DMS_KEEP_TEST_OPENINGS").is_some() {
            println!("Openings: {}", root.display());
        } else {
            fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn roster_supplements_only_missing_initial_skills() {
        let mut upgrades = json!({"data":{"purchases":{
            "crusader.smite":{"instance_number":1,"tree_id":151890549}
        }}});
        let roster = json!({"data":{"heroes":{
            "1":{"heroClass":"crusader","skills":{"selected_combat_skills":{"other":0}}},
            "3":{"heroClass":"crusader","skills":{"selected_combat_skills":{"smite":0}}},
            "184":{"heroClass":"vestal","skills":{
                "selected_combat_skills":{"divine_grace":0,"other":1},
                "selected_camping_skills":{"pray":0}
            }}
        }}});
        add_starting_skills(&roster, &mut upgrades).unwrap();
        let purchases = &upgrades["data"]["purchases"];
        assert_eq!(purchases.as_object().unwrap().len(), 4);
        assert_eq!(purchases["crusader.smite.3"]["instance_number"], 3);
        assert_eq!(purchases["crusader.smite"]["instance_number"], 1);
        assert_eq!(purchases["vestal.divine_grace"]["instance_number"], 184);
        assert_eq!(purchases["vestal.pray"]["requirement_code"], "0");
    }
    #[test]
    fn opening_recognizes_only_save_files_and_checks_participants() {
        for name in ["README.md", "persist.roster.json.bak", "Thumbs.db"] {
            assert!(template_name(&format!("scripts/starting_save/{name}")).is_none())
        }
        let roster = json!({"data":{"heroes":{"1":{},"2":{},"185":{}}}});
        for bad in [json!([]), json!([1, 1]), json!([1, 3]), json!([2, null])] {
            assert!(participants(&json!({"data":{"party":{"heroes":bad}}}), &roster).is_none())
        }
        assert_eq!(
            participants(&json!({"data":{"party":{"heroes":[185,1]}}}), &roster).unwrap(),
            ["185", "1"]
        );
    }
    #[test]
    fn opening_reads_legacy_chinese_roster() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("persist.roster.json");
        let roster = json!({"version":513,"data":{"heroes":{"1":{"actor":{"name":"雷纳德"}}}}});
        let text = roster.to_string();
        let (bytes, _, errors) = encoding_rs::GBK.encode(&text);
        assert!(!errors);
        assert!(serde_json::from_slice::<Value>(&bytes).is_err());
        fs::write(&path, bytes).unwrap();
        assert_eq!(read_template("persist.roster.json", &path).unwrap(), roster);
        fs::write(&path, b"invalid JSON").unwrap();
        let error = read_template("persist.roster.json", &path).unwrap_err();
        assert!(error.starts_with("persist.roster.json"));
        assert!(error.contains(TEMPLATE_ERROR));
    }
    #[test]
    #[ignore = "requires the installed Face Calamity Workshop mod"]
    fn local_legacy_chinese_opening() {
        let loc = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&loc);
        let item = &items["s:3024418766"];
        let dir = tempfile::tempdir().unwrap();
        let expected = read_template(
            "persist.roster.json",
            &item.root.join("scripts/starting_save/persist.roster.json"),
        )
        .unwrap();
        check_opening(&loc.game, [item]).unwrap();
        let slot = dir.path().join("road");
        seed(&loc, &slot, &sample(), [item]).unwrap();
        let actual = catalog::json_file(&slot.join("persist.roster.json")).unwrap();
        assert_eq!(actual, expected);
    }
    #[test]
    #[ignore = "uses downloaded Steam Workshop Full Roster Start 1.2"]
    fn full_roster_bloodmoon() {
        let loc = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&loc);
        let full = &items["s:1443310858"];
        let sunward = &items["s:1689234891"];
        assert_eq!(full.record["version"], "1.2");
        assert_eq!(full.record["startingFiles"].as_array().unwrap().len(), 2);
        let mut rules = sample();
        rules.mode = "bloodmoon".into();
        rules.estate = "回坑荡欲".into();
        rules.dlc = installed(&loc.game)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let root = std::env::temp_dir().join(format!("dms-roster-{}", saves::now()));
        for skip in [false, true] {
            rules.skip_road = skip;
            let slot = root.join(if skip { "town" } else { "road" });
            check_opening(&loc.game, [full, sunward]).unwrap();
            seed(&loc, &slot, &rules, [full, sunward]).unwrap();
            let read = |key: &str| {
                catalog::json_file(&slot.join(format!("persist.{key}.json"))).unwrap()["data"]
                    .clone()
            };
            let game = read("game");
            assert_eq!(game["game_mode"], "bloodmoon");
            assert_eq!(game["estatename"], rules.estate);
            assert_eq!(game["dlc"].as_object().unwrap().len(), rules.dlc.len());
            assert_eq!(game["inraid"], !skip);
            assert!(read("raid").to_string().contains("skeleton_key"));
            let upgrades = read("upgrades");
            let purchases = &upgrades["purchases"];
            assert_eq!(
                purchases.as_object().unwrap().len(),
                if skip { 143 } else { 129 }
            );
            assert_eq!(
                purchases["crusader.smite"]["tree_id"],
                editor::key_id("crusader.smite")
            );
            assert_eq!(purchases["vestal.divine_grace"]["instance_number"], 184);
            assert_eq!(purchases["shieldbreaker.way_of_sway"]["is_purchased"], true);
            let roster = read("roster");
            let heroes = roster["heroes"].as_object().unwrap();
            assert_eq!(heroes.len(), 18);
            for (id, h) in heroes {
                assert_eq!(
                    h["resolveXp"],
                    if skip && matches!(id.as_str(), "1" | "2") {
                        2
                    } else {
                        0
                    }
                )
            }
            assert_eq!(fs::read(slot.join("persist.map.json")).unwrap(),fs::read(loc.game.join("dlc/580100_crimson_court/features/crimson_court/modes/bloodmoon/scripts/starting_save/persist.map.json")).unwrap());
        }
        if std::env::var_os("DMS_KEEP_TEST_OPENINGS").is_some() {
            println!("Roster: {}", root.display())
        } else {
            fs::remove_dir_all(root).unwrap()
        }
    }
    #[test]
    fn skip_road_uses_template_rewards_only_in_empty_slots() {
        let game =
            std::env::temp_dir().join(format!("dms-seed-{}-{}", std::process::id(), saves::now()));
        let source = game.join("scripts/starting_save");
        fs::create_dir(&game).unwrap();
        fs::create_dir_all(&source).unwrap();
        let coach = game.join("campaign/town/buildings/stage_coach/stage_coach.building.json");
        fs::create_dir_all(coach.parent().unwrap()).unwrap();
        fs::write(&coach, r#"{"data":{"stores":[{"id":"hero_recruit","data":{"first_hero_classes":["vestal","plague_doctor"],"number_of_recruits_upgrades":[{"amount":2}]}}]}}"#).unwrap();
        fs::create_dir_all(game.join("raid/camping")).unwrap();
        fs::write(
            game.join("raid/camping/default.camping_skills.json"),
            r#"{"skills":[]}"#,
        )
        .unwrap();
        for class in ["vestal", "plague_doctor"] {
            let dir = game.join("heroes").join(class);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join(format!("{class}.info.darkest")),
                "armour: .hp 22\ncombat_skill: .id pray .level 0",
            )
            .unwrap();
        }
        for (key, data) in [
            ("game", json!({"raiddungeon":"tutorial","inraid":true})),
            ("estate", json!({"wallet":{"0":{"type":"gold","amount":0}}})),
            (
                "roster",
                json!({"heroes":{"1":{"resolveXp":0},"2":{"resolveXp":0}}}),
            ),
            (
                "raid",
                json!({"party":{"heroes":[1,2]},"raid_instance":{"completion_reward":{"items_definition":{"items":{"0":{"type":"gold","amount":1234}}},"resolve_xp":7}}}),
            ),
            ("map", json!({})),
            ("loading_screen", json!({})),
            ("upgrades", json!({"purchases":{}})),
        ] {
            fs::write(
                source.join(format!("persist.{key}.json")),
                json!({"version":if key == "upgrades" {1} else {2},"data":data}).to_string(),
            )
            .unwrap();
        }
        let loc = Locations {
            game: game.clone(),
            ..Default::default()
        };
        let slot = game.join("profile_0");
        let mut rules = sample();
        rules.skip_road = true;
        seed(&loc, &slot, &rules, []).unwrap();
        let read = |key: &str| {
            catalog::json_file(&slot.join(format!("persist.{key}.json"))).unwrap()["data"].clone()
        };
        assert_eq!(read("game")["inraid"], false);
        assert_eq!(read("game")["raiddungeon"], "none");
        assert_eq!(read("progression")["total_quests_finished"], 1);
        let town = read("town");
        let coach = &town["buildings"]["stage_coach"]["store"]["hero_recruit"];
        assert_eq!(coach["generated"]["3"]["heroClass"], "vestal");
        assert_eq!(coach["generated"]["4"]["heroClass"], "plague_doctor");
        assert_eq!(coach["deck_history_version_0"]["2916818447"]["count"], 1);
        assert_eq!(read("roster")["nextGuid"], 5);
        assert_eq!(read("estate")["wallet"]["0"]["amount"], 1234);
        for id in ["1", "2"] {
            assert_eq!(read("roster")["heroes"][id]["resolveXp"], 7);
        }
        rules.skip_road = false;
        assert!(seed(&loc, &slot, &rules, []).is_err());
        assert_eq!(read("game")["inraid"], false);
        let mut custom = catalog::Entry {
            root: game.join("Strong Start"),
            files: vec!["scripts/starting_save/persist.roster.json".into()],
            ..Default::default()
        };
        let path = custom.root.join(&custom.files[0]);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let next = game.join("profile_1");
        fs::write(&path, r#"{"version":1,"data":{}}"#).unwrap();
        assert!(seed(&loc, &next, &rules, [&custom]).is_err());
        assert!(!next.exists());
        let roster = json!({"version":513,"data":{"heroes":{
            "1":{"resolveXp":3,"quirks":{"inner_peace":{}}},
            "2":{"resolveXp":0},
            "184":{"resolveXp":9,"heroClass":"vestal","skills":{"selected_camping_skills":{"pray":0}}}
        }}});
        fs::write(&path, roster.to_string()).unwrap();
        rules.skip_road = true;
        rules
            .options
            .insert("deck_based_stage_coach".into(), json!(false));
        seed(&loc, &next, &rules, [&custom]).unwrap();
        let town = catalog::json_file(&next.join("persist.town.json")).unwrap();
        let store = &town["data"]["buildings"]["stage_coach"]["store"]["hero_recruit"];
        assert_eq!(store["deck_history_version_0"], json!({}));
        assert_eq!(store["generated"]["185"]["heroClass"], "vestal");
        let result = catalog::json_file(&next.join("persist.roster.json")).unwrap();
        assert_eq!(result["data"]["heroes"]["1"]["resolveXp"], 10);
        assert_eq!(result["data"]["heroes"]["184"]["resolveXp"], 9);
        assert_eq!(result["data"]["nextGuid"], 187);
        let upgrades = catalog::json_file(&next.join("persist.upgrades.json")).unwrap();
        assert_eq!(
            upgrades["data"]["purchases"]["vestal.pray.185"]["instance_number"],
            185
        );
        assert_eq!(
            upgrades["data"]["purchases"]["vestal.pray"]["instance_number"],
            184
        );
        assert!(result["data"]["heroes"]["1"]["quirks"]["inner_peace"].is_object());
        for (name, version, data) in [
            (
                "game",
                2,
                json!({"inraid":true,"raiddungeon":"tutorial","custom":123}),
            ),
            ("map", 5, json!({"map":{"custom":true}})),
            ("upgrades", 1, json!({"purchases":{}})),
            (
                "loading_screen",
                3,
                json!({"background_texture_path":"custom.png"}),
            ),
        ] {
            let file = format!("scripts/starting_save/persist.{name}.json");
            fs::write(
                custom.root.join(&file),
                json!({"version":version,"data":data}).to_string(),
            )
            .unwrap();
            custom.files.push(file);
        }
        let road = game.join("profile_2");
        rules.skip_road = false;
        seed(&loc, &road, &rules, [&custom]).unwrap();
        // A mod-supplied upgrade template takes precedence, even when empty.
        let upgrades = catalog::json_file(&road.join("persist.upgrades.json")).unwrap();
        assert_eq!(upgrades["data"]["purchases"], json!({}));
        assert_eq!(
            catalog::json_file(&road.join("persist.game.json")).unwrap()["data"]["custom"],
            123
        );
        assert_eq!(
            catalog::json_file(&road.join("persist.map.json")).unwrap()["data"]["map"]["custom"],
            true
        );
        assert_eq!(
            catalog::json_file(&road.join("persist.loading_screen.json")).unwrap()["data"]
                ["background_texture_path"],
            "custom.png"
        );
        let mut mismatched_roster = roster.clone();
        mismatched_roster["data"]["heroes"]
            .as_object_mut()
            .unwrap()
            .remove("2");
        fs::write(&path, mismatched_roster.to_string()).unwrap();
        let mismatch = check_opening(&game, [&custom]).unwrap_err();
        assert!(mismatch.party_mismatch);
        let ids = vec!["l:custom".to_owned()];
        let items = std::collections::BTreeMap::from([(ids[0].clone(), custom.clone())]);
        let warnings = crate::opening_issues(&loc, &items, &ids, &rules);
        assert_eq!(warnings[0]["kind"], "template");
        assert!(warnings.iter().all(|issue| issue["block"] == false));
        let normal = game.join("profile_3");
        seed(&loc, &normal, &rules, [&custom]).unwrap();
        assert_eq!(
            catalog::json_file(&normal.join("persist.roster.json")).unwrap(),
            mismatched_roster
        );
        rules.skip_road = true;
        let skipped = game.join("profile_4");
        assert!(seed(&loc, &skipped, &rules, [&custom]).is_err());
        assert!(!skipped.exists());
        let warnings = crate::opening_issues(&loc, &items, &ids, &rules);
        assert_eq!(warnings[0]["kind"], "template_fallback");
        assert_eq!(warnings[0]["block"], false);
        custom
            .files
            .push("scripts/starting_save/persist.unknown.json".into());
        assert!(check_opening(&game, [&custom])
            .unwrap_err()
            .detail
            .contains("开局模板不兼容"));
        let items = std::collections::BTreeMap::from([(ids[0].clone(), custom)]);
        let issues = crate::opening_issues(&loc, &items, &ids, &rules);
        assert_eq!(issues[0]["kind"], "template_fallback");
        assert_eq!(issues[0]["block"], false);
        fs::remove_dir_all(game).unwrap();
    }

    #[test]
    fn patch_preserves_mods_and_extends_only_active_dlc() {
        // Minimal DSON fixture with variable-length options and an existing mod.
        let mut meta = vec![0; 64];
        let mut table = vec![];
        let mut data = vec![];
        let old = sample();
        let mut add = |key: &str, value: Value| {
            let mut info = (key.len() + 1) << 2;
            push(
                &mut table,
                key.bytes()
                    .fold(0u32, |n, c| n.wrapping_mul(53).wrapping_add(c as u32))
                    as usize,
            );
            push(&mut table, data.len());
            data.extend_from_slice(key.as_bytes());
            data.push(0);
            if let Some(tree) = value.as_array() {
                info |= ((meta.len() - 64) / 16) << 11 | 1;
                for n in [
                    tree[0].as_u64().unwrap() as usize,
                    table.len() / 12,
                    tree[1].as_u64().unwrap() as usize,
                    tree[2].as_u64().unwrap() as usize,
                ] {
                    push(&mut meta, n);
                }
            } else if let Some(s) = value.as_str() {
                write_string(&mut data, s)
            } else if let Some(flag) = value.as_bool() {
                data.push(flag as u8)
            } else {
                data.resize(align(data.len()), 0);
                if FLAGS.contains(&key) {
                    push(&mut data, 1)
                }
                push(&mut data, value.as_u64().unwrap() as usize)
            }
            push(&mut table, info);
        };
        add("root", json!([u32::MAX, 9, 25]));
        add("version", json!(2));
        add("estatename", json!(old.estate));
        add("game_mode", json!(old.mode));
        add("dd_options_altered", json!(false));
        add("profile_options", json!([0, 1, 13]));
        add("values", json!([1, 12, 12]));
        for (key, v) in &old.options {
            add(
                key,
                v.as_bool()
                    .map(|b| json!(b as u8))
                    .unwrap_or_else(|| v.clone()),
            );
        }
        add("applied_ugcs_1_0", json!([0, 1, 3]));
        add("0", json!([3, 2, 2]));
        add("name", json!("示例"));
        add("source", json!("mod_local_source"));
        add("presented_dlc", json!([0, 0, 0]));
        add("dlc_init", json!(true));
        add("dlc", json!([0, 0, 0]));
        let at = meta.len();
        for (offset, n) in [
            (0, 0xb101),
            (8, 64),
            (16, at - 64),
            (20, (at - 64) / 16),
            (24, 64),
            (44, table.len() / 12),
            (48, at),
            (56, data.len()),
            (60, at + table.len()),
        ] {
            put(&mut meta, offset, n);
        }
        meta.extend(table);
        meta.extend(data);
        assert_eq!(inspect(&meta).unwrap(), old);
        let mut next = old.clone();
        next.options.insert("dd_mode".into(), json!(false));
        next.options
            .insert("town_events".into(), json!("plentiful"));
        next.options
            .insert("never_again".into(), json!("permissive"));
        next.dlc.push("districts".into());
        let updated = patch(&meta, &old, &next).unwrap();
        assert_eq!(inspect(&updated).unwrap(), next);
        assert_eq!(
            saves::read_dson(&updated).unwrap()["mods"][0]["name"],
            "示例"
        );
        let mut again = next.clone();
        again.dlc.push("flagellant".into());
        let mut result = patch(&updated, &next, &again).unwrap();
        assert_eq!(inspect(&result).unwrap(), again);
        result.pop();
        assert!(inspect(&result).is_none());
    }
}
