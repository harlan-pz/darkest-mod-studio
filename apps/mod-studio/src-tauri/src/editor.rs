use crate::{saves, *};
use serde::Deserialize;
use std::collections::BTreeMap;
mod display;
mod dson;
pub(crate) mod impact;
pub(crate) mod monsters;
mod quirks;
pub(crate) mod trinkets;
pub(crate) fn key_id(key: &str) -> u32 {
    key.bytes()
        .fold(0u32, |n, b| n.wrapping_mul(53).wrapping_add(b as u32))
}
use dson::File;

const ESTATE: &str = "persist.estate.json";
const ROSTER: &str = "persist.roster.json";
const FORMAT: &str = "存档格式不兼容，未修改。请先回到城镇并正常退出游戏。";
const VIRTUES: [&str; 6] = [
    "",
    "stalwart",
    "courageous",
    "focused",
    "powerful",
    "vigorous",
];
type Patch = BTreeMap<String, Value>;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Changes {
    #[serde(default)]
    wallet: BTreeMap<String, u32>,
    #[serde(default)]
    heroes: BTreeMap<String, Patch>,
}

fn wallet(data: &[u8], patch: &BTreeMap<String, u32>) -> Option<(Value, Vec<u8>)> {
    let mut rows = serde_json::Map::new();
    let mut add = |id: &str, kind: &str, amount: u32| -> Option<u32> {
        let amount = patch.get(id).copied().unwrap_or(amount);
        if rows
            .insert(id.into(), json!({"type":kind,"amount":amount}))
            .is_some()
        {
            return None;
        }
        Some(amount)
    };
    let out = if data.starts_with(&[1, 177]) {
        let mut f = File::read(data)?;
        if f.num(f.get(0, "version")?)? != 34 {
            return None;
        }
        let entries = f.children(f.get(0, "wallet")?).collect::<Vec<_>>();
        for i in entries {
            let t = f.text(f.get(i, "type")?)?;
            let idx = f.get(i, "amount")?;
            let prev = f.num(idx)?;
            let amount = add(f.key(i), &t, prev)?;
            if amount != prev {
                f.set_num(idx, amount)?;
            }
        }
        f.finish()?
    } else {
        let mut obj: Value = serde_json::from_slice(data).ok()?;
        if obj["version"] != 34 {
            return None;
        }
        for (id, item) in obj["data"]["wallet"].as_object_mut()? {
            let n = add(
                id,
                item["type"].as_str()?,
                item["amount"].as_u64()?.try_into().ok()?,
            )?;
            item["amount"] = json!(n);
        }
        serde_json::to_vec(&obj).ok()?
    };
    if rows.is_empty() || patch.keys().any(|k| !rows.contains_key(k)) {
        return None;
    }
    Some((Value::Object(rows), out))
}

const NUMBERS: [(&str, &str); 5] = [
    ("xp", "resolveXp"),
    ("stress", "m_Stress"),
    ("hp", "current_hp"),
    ("weapon", "weapon_rank"),
    ("armor", "armour_rank"),
];

fn binary_hero(data: &[u8], change: Option<&Patch>, book: &Value) -> Option<(Value, Vec<u8>)> {
    let mut f = File::read(data)?;
    let actor = f.get(0, "actor")?;
    let class = f.text(f.get(0, "heroClass")?)?;
    let affliction = f.text(f.get(0, "affliction_type_id")?)?;
    let skin = f
        .get(actor, "colour_variation")
        .and_then(|i| f.num(i))
        .unwrap_or(0);
    let mut hero = json!({"class":class,"affliction":affliction,"skin":skin});
    for (key, idx) in [
        ("name", f.get(actor, "name")?),
        ("virtue", f.get(0, "virtue_type_id")?),
    ] {
        hero[key] = json!(f.text(idx)?);
        if let Some(value) = change.and_then(|p| p.get(key)) {
            f.set_text(idx, value.as_str()?)?;
            hero[key] = value.clone();
        }
    }
    for (key, field) in NUMBERS {
        let idx = f.get(if key == "hp" { actor } else { 0 }, field)?;
        let float = matches!(key, "stress" | "hp");
        let mut bits = f.num(idx)?;
        if let Some(value) = change.and_then(|p| p.get(key)) {
            let n = value.as_u64()? as u32;
            bits = if float { (n as f32).to_bits() } else { n };
            f.set_num(idx, bits)?;
        }
        hero[key] = if float {
            let n = f32::from_bits(bits);
            if !n.is_finite() {
                return None;
            }
            json!(n)
        } else {
            json!(bits)
        };
    }
    hero["quirks"] = f.quirks()?;
    let mut bytes = f.finish()?;
    if let Some(next) = change.and_then(|p| p.get("quirks")) {
        bytes = File::read(&bytes)?.with_quirks(next, book)?;
        hero["quirks"] = next.clone();
    }
    Some((hero, bytes))
}

fn json_hero(raw: &mut Value, change: Option<&Patch>, book: &Value) -> Option<Value> {
    let actor = raw.get_mut("actor")?;
    actor.as_object()?;
    if let Some(value) = change.and_then(|p| p.get("name")) {
        actor.as_object_mut()?.remove("name_id");
        actor["name"] = value.clone();
    }
    let name = actor["name"]
        .as_str()
        .or_else(|| actor["name_id"].as_str())?
        .to_owned();
    let rows = raw["quirks"].as_object_mut()?;
    if let Some(next) = change.and_then(|p| p.get("quirks")) {
        let next = next.as_object()?;
        rows.retain(|id, _| next.contains_key(id));
        for (id, flag) in next {
            let row = rows.entry(id.clone()).or_insert_with(|| {
                let mut row = json!({"is_new":false,"mission_count":0});
                let duration = book["entries"][id]["duration"].as_u64().unwrap_or(0);
                if duration > 0 {
                    row["evolution_duration_remaining"] = json!(duration);
                }
                row
            });
            row.as_object_mut()?
                .insert("is_locked".into(), json!(flag.as_bool()?));
        }
    }
    let mut quirks = serde_json::Map::new();
    for (id, row) in rows {
        quirks.insert(
            id.clone(),
            json!(row["is_locked"].as_bool().unwrap_or(false)),
        );
    }
    let mut hero = json!({"name":name,"class":raw["heroClass"].as_str()?,
        "skin":raw["actor"]["colour_variation"].as_u64().unwrap_or(0),
        "affliction":raw["affliction_type_id"].as_str().unwrap_or(""),
        "quirks":quirks});
    if let Some(value) = change.and_then(|p| p.get("virtue")) {
        raw["virtue_type_id"] = value.clone();
    }
    hero["virtue"] = json!(raw["virtue_type_id"].as_str().unwrap_or(""));
    for (key, field) in NUMBERS {
        let field = if key == "stress" && raw.get(field).is_none() {
            "stress"
        } else {
            field
        };
        let cell = if key == "hp" {
            &mut raw["actor"][field]
        } else {
            &mut raw[field]
        };
        if !cell.is_number() {
            return None;
        }
        if let Some(value) = change.and_then(|p| p.get(key)) {
            *cell = value.clone();
        }
        hero[key] = cell.clone();
    }
    Some(hero)
}

fn roster(data: &[u8], patch: &BTreeMap<String, Patch>, book: &Value) -> Option<(Value, Vec<u8>)> {
    let mut heroes = serde_json::Map::new();
    let out = if data.starts_with(&[1, 177]) {
        let mut f = File::read(data)?;
        if f.num(f.get(0, "version")?)? != 513 {
            return None;
        }
        let entries = f.children(f.get(0, "heroes")?).collect::<Vec<_>>();
        let mut highest = f
            .get(0, "highest_resolve_xp")
            .and_then(|idx| f.num(idx))
            .unwrap_or(0);
        for i in entries {
            let key = f.key(i).to_owned();
            let idx = f.get(f.get(i, "hero_file_data")?, "raw_data")?;
            let edit = patch.get(&key);
            let (hero, raw) = binary_hero(f.blob(idx)?, edit, book)?;
            if let Some(p) = edit {
                f.set_blob(idx, &raw)?;
                if p.contains_key("xp") {
                    highest = highest.max(hero["xp"].as_u64()? as u32);
                }
            }
            if heroes.insert(key, hero).is_some() {
                return None;
            }
        }
        if let Some(idx) = f.get(0, "highest_resolve_xp") {
            if f.num(idx)? < highest {
                f.set_num(idx, highest)?;
            }
        }
        f.finish()?
    } else {
        let mut obj: Value = serde_json::from_slice(data).ok()?;
        if obj["version"] != 513 {
            return None;
        }
        for (key, item) in obj["data"]["heroes"].as_object_mut()? {
            heroes.insert(key.clone(), json_hero(item, patch.get(key), book)?);
        }
        serde_json::to_vec(&obj).ok()?
    };
    if patch.keys().any(|id| !heroes.contains_key(id)) {
        return None;
    }
    Some((Value::Object(heroes), out))
}

fn validate(p: &Changes, before: &Value, book: &Value) -> Result<(), String> {
    if p.wallet.is_empty() && p.heroes.is_empty() {
        return Err("没有需要保存的更改".into());
    }
    for (id, n) in &p.wallet {
        if *n > 999_999_999 || before["wallet"].get(id).is_none() {
            return Err("资源不存在或数量超出范围".into());
        }
    }
    for (id, changes) in &p.heroes {
        let hero = before["heroes"].get(id).ok_or("英雄不在名册内")?;
        for (key, value) in changes {
            let valid = match key.as_str() {
                "name" => value.as_str().is_some_and(|s| {
                    !s.trim().is_empty() && s.len() <= 48 && !s.chars().any(char::is_control)
                }),
                "virtue" => {
                    hero["affliction"] == ""
                        && VIRTUES.contains(&hero["virtue"].as_str().unwrap_or("?"))
                        && value.as_str().is_some_and(|v| VIRTUES.contains(&v))
                }
                "quirks" => {
                    quirks::validate(book, &hero["quirks"], value)?;
                    true
                }
                "xp" => matches!(value.as_u64(), Some(0..=9999)),
                "hp" => matches!(value.as_u64(), Some(1..=9999)),
                "stress" => matches!(value.as_u64(), Some(0..=99)),
                "weapon" | "armor" => matches!(value.as_u64(), Some(0..=4)),
                _ => false,
            };
            if !valid {
                return Err(format!("英雄 {id} 的 {key} 不能这样修改"));
            }
        }
    }
    if !book.is_null() {
        quirks::unique(book, before, &p.heroes)?;
    }
    Ok(())
}

fn read(dir: &Path) -> Reply {
    let a = fs::read(dir.join(ESTATE)).map_err(err)?;
    let b = fs::read(dir.join(ROSTER)).map_err(err)?;
    let (wallet, _) = wallet(&a, &BTreeMap::new()).ok_or("无法识别庄园钱包，请先正常进镇存档")?;
    let (heroes, _) =
        roster(&b, &BTreeMap::new(), &Value::Null).ok_or("无法识别英雄名册，请先正常进镇存档")?;
    Ok(json!({"wallet":wallet,"heroes":heroes}))
}

fn town(loc: &Locations, index: usize, token: &str) -> Result<(PathBuf, Value, Value), String> {
    let path = saves::slot(loc, index)?;
    let meta = saves::verify(&path, token)?;
    if meta["inRaid"] != false {
        return Err("仅可修改已回到城镇的战役".into());
    }
    let before = read(&path)?;
    saves::verify(&path, token)?;
    Ok((path, meta, before))
}
pub fn inspect(
    loc: &Locations,
    index: usize,
    token: &str,
    items: &Catalog,
    english: bool,
) -> Reply {
    let (_, meta, mut view) = town(loc, index, token)?;
    display::enrich(&loc.game, items, &meta, &mut view);
    view["quirkBook"] = quirks::book(
        &loc.game,
        items,
        &meta,
        Some(if english {
            quirks::Language::English
        } else {
            quirks::Language::Chinese
        }),
    );
    Ok(view)
}
pub fn apply(loc: &Locations, index: usize, token: &str, p: &Changes, items: &Catalog) -> Reply {
    let (path, meta, before) = town(loc, index, token)?;
    let book = if p.heroes.values().any(|h| h.contains_key("quirks")) {
        quirks::book(&loc.game, items, &meta, None)
    } else {
        Value::Null
    };
    validate(p, &before, &book)?;
    saves::replace_slot(loc, index, token, &path, token, |stage| {
        let mut expected = before.clone();
        if !p.wallet.is_empty() {
            let dst = stage.join(ESTATE);
            let (view, data) = wallet(&fs::read(&dst).map_err(err)?, &p.wallet).ok_or(FORMAT)?;
            expected["wallet"] = view;
            fs::write(dst, data).map_err(err)?;
        }
        if !p.heroes.is_empty() {
            let dst = stage.join(ROSTER);
            let (view, data) =
                roster(&fs::read(&dst).map_err(err)?, &p.heroes, &book).ok_or(FORMAT)?;
            expected["heroes"] = view;
            fs::write(dst, data).map_err(err)?;
        }
        let checked = read(stage)?;
        if checked != expected {
            return Err("写入后回读不一致，原档未修改".into());
        }
        Ok(())
    })?;
    Ok(json!(saves::list(loc)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wallet_and_hero_json() {
        let src = json!({"version":34,"data":{
            "wallet":{"0":{"type":"gold","amount":41}},
            "trinkets":{"items":{"0":{"id":"focus_ring","added_buffs":[-12,34,56]}}},
            "keep":true
        }});
        let (_, written) = wallet(
            src.to_string().as_bytes(),
            &BTreeMap::from([("0".into(), 789)]),
        )
        .unwrap();
        let result: Value = serde_json::from_slice(&written).unwrap();
        assert_eq!(result["data"]["wallet"]["0"]["amount"], 789);
        assert_eq!(result["data"]["keep"], true);
        assert_eq!(result["data"]["trinkets"], src["data"]["trinkets"]);
        let mut h = json!({"actor":{"name_id":"hero_name_reynauld","current_hp":33},"heroClass":"crusader","resolveXp":0,"stress":10,"weapon_rank":0,"armour_rank":0,"quirks":{}});
        let edits =
            serde_json::from_value(json!({"name":"新名","virtue":"focused","stress":17})).unwrap();
        let updated = json_hero(&mut h, Some(&edits), &Value::Null).unwrap();
        assert_eq!(updated, json_hero(&mut h, None, &Value::Null).unwrap());
        assert_eq!(updated["name"], "新名");
        assert_eq!(updated["virtue"], "focused");
        assert_eq!(h["stress"], 17);
    }
    #[test]
    fn refuse_unsafe_changes() {
        assert!(serde_json::from_value::<Changes>(json!({
            "wallet":{"0":10}, "trinkets":{"=focus_ring":0}
        }))
        .is_err());
        let before =
            json!({"wallet":{"0":{}},"heroes":{"1":{"virtue":"","affliction":"paranoid"}}});
        for bad in [
            json!({"heroes":{"1":{"virtue":"stalwart"}}}),
            json!({"wallet":{"1":999}}),
            json!({"heroes":{"1":{"weapon":6}}}),
            json!({"heroes":{"1":{"stress":100}}}),
            json!({"heroes":{"2":{"xp":3}}}),
            json!({"heroes":{"1":{"heroClass":"crusader"}}}),
        ] {
            assert!(
                validate(&serde_json::from_value(bad).unwrap(), &before, &Value::Null).is_err()
            );
        }
        assert!(roster(&[1, 177, 0], &BTreeMap::new(), &Value::Null).is_none());
    }
    #[test]
    #[ignore = "optional fixture folder containing only copies of a town save"]
    fn town_copy() {
        let Some(src) = std::env::var_os("DMS_TOWN_FIXTURE") else {
            return;
        };
        let root = std::env::temp_dir().join(format!("dms-copy-{}", saves::now()));
        let loc = Locations {
            steam: root.clone(),
            game: root.join("game"),
            home: root.join("app"),
            account: 1,
            ..Default::default()
        };
        let dir = root.join("profile_0");
        let library = loc.game.join("shared/quirk");
        fs::create_dir_all(&library).unwrap();
        fs::write(library.join("quirk_library.json"),json!({"quirks":[
            {"id":"tough","is_positive":true},{"id":"evasive","is_positive":true},
            {"id":"warrior_of_light","is_positive":true},{"id":"god_fearing","is_positive":false}
        ]}).to_string()).unwrap();
        fs::create_dir_all(&dir).unwrap();
        for name in [ESTATE, ROSTER, "persist.game.json"] {
            fs::copy(Path::new(&src).join(name), dir.join(name)).unwrap();
        }
        fs::create_dir_all(dir.join("backup/autosave")).unwrap();
        fs::create_dir_all(dir.join("plot_crimson_court_1")).unwrap();
        fs::create_dir_all(dir.join("plot_crimson_court_2")).unwrap();
        let snapshot = dir.join("backup/autosave/persist.game.json");
        fs::write(&snapshot, b"older save").unwrap();
        let progress = dir.join("plot_crimson_court_1/persist.map.json");
        fs::write(&progress, b"courtyard").unwrap();
        let meta = saves::describe(&dir).unwrap();
        let token = meta["token"].as_str().unwrap();
        let view = inspect(&loc, 0, token, &Catalog::new(), false).unwrap();
        assert!(view.get("inventory").is_none());
        assert!(view.get("trinketRules").is_none());
        assert_eq!(view["wallet"]["0"]["type"], "gold");
        let original_estate = fs::read(dir.join(ESTATE)).unwrap();
        let edits=serde_json::from_value(json!({"wallet":{"0":6743,"2":23},"heroes":{
            "1":{"name":"初始骑士","virtue":"powerful","xp":6,"stress":42,"hp":30,"armor":1,"weapon":1,
             "quirks":{"warrior_of_light":true,"god_fearing":false,"tough":true,"evasive":false}},
            "2":{"name":"B","virtue":"focused","xp":8,"stress":16,"quirks":{}}}})).unwrap();
        let slots = apply(&loc, 0, token, &edits, &Catalog::new()).unwrap();
        let next = slots[0]["token"].as_str().unwrap();
        let changed = inspect(&loc, 0, next, &Catalog::new(), false).unwrap();
        assert_eq!(fs::read(snapshot).unwrap(), b"older save");
        assert_eq!(fs::read(progress).unwrap(), b"courtyard");
        assert!(dir.join("plot_crimson_court_2").is_dir());
        assert_eq!(changed["wallet"]["0"]["amount"], 6743);
        if original_estate.starts_with(&[1, 177]) {
            // Restoring just the edited wallet values must reproduce the entire
            // binary estate, including any trinkets and their custom effects.
            let undo = ["0", "2"].map(|id| {
                (
                    id.to_owned(),
                    view["wallet"][id]["amount"].as_u64().unwrap() as u32,
                )
            });
            let (_, restored) = wallet(&fs::read(dir.join(ESTATE)).unwrap(), &undo.into()).unwrap();
            assert_eq!(restored, original_estate);
        }
        assert_eq!(changed["heroes"]["2"]["name"], "B");
        assert_eq!(changed["heroes"]["1"]["virtue"], "powerful");
        assert_eq!(changed["heroes"]["1"]["stress"].as_f64(), Some(42.0));
        assert_eq!(
            changed["heroes"]["1"]["quirks"],
            json!({"warrior_of_light":true,"god_fearing":false,"tough":true,"evasive":false})
        );
        assert_eq!(changed["heroes"]["2"]["quirks"], json!({}));
        assert!(apply(&loc, 0, token, &edits, &Catalog::new()).is_err());
        if std::env::var_os("DMS_KEEP_TEST_OPENINGS").is_some() {
            let sample = root.join("sample");
            fs::create_dir(&sample).unwrap();
            for name in [ESTATE, ROSTER] {
                fs::copy(dir.join(name), sample.join(name)).unwrap();
            }
            println!("Sample: {}", sample.display());
        }
        saves::restore(
            &loc,
            0,
            next,
            slots[0]["backups"][0]["key"].as_u64().unwrap(),
        )
        .unwrap();
        saves::verify(&dir, token).unwrap();
        if std::env::var_os("DMS_KEEP_TEST_OPENINGS").is_none() {
            fs::remove_dir_all(root).unwrap();
        }
    }
}
