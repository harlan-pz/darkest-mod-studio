use super::*;
pub(super) mod effects;
pub(super) mod text;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Language {
    Chinese,
    English,
}
impl Language {
    pub(super) fn pick(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Chinese => zh,
            Self::English => en,
        }
    }
}

pub(super) fn files(root: &Path, folder: &str) -> Vec<(String, PathBuf)> {
    let mut paths = Vec::new();
    let dir = root.join(folder);
    if !dir.is_dir() || saves::plain(&dir).is_err() {
        return paths;
    }
    for f in fs::read_dir(dir).into_iter().flatten().flatten() {
        if !f.file_type().is_ok_and(|t| t.is_file())
            || !f.metadata().is_ok_and(|m| m.len() <= 16_000_000)
        {
            continue;
        }
        paths.push((
            f.file_name().to_string_lossy().to_ascii_lowercase(),
            f.path(),
        ));
    }
    paths.sort();
    paths
}

pub(super) fn list(v: &Value) -> Vec<&str> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}
fn roots(game: &Path, items: &Catalog, meta: &Value) -> Vec<(PathBuf, String)> {
    let mut all = Vec::new();
    for m in meta["mods"].as_array().into_iter().flatten() {
        if let Some(e) = items.values().find(|e| e.launch == *m) {
            all.push((
                e.root.clone(),
                e.record["title"].as_str().unwrap_or("模组").to_owned(),
            ));
        }
    }
    let enabled = list(&meta["rules"]["dlc"]);
    for (id, dir) in campaign::dlc_paths(game) {
        if enabled.contains(&id) && id != "arena_mp" {
            all.push((
                dir,
                match id {
                    "color_of_madness" => "疯狂之色",
                    "crimson_court" => "猩红庭院",
                    _ => id,
                }
                .into(),
            ));
        }
    }
    if !game.as_os_str().is_empty() {
        all.push((game.to_owned(), "原版".into()));
    }
    all
}

pub(super) fn definitions(
    roots: &[(PathBuf, String)],
    folder: &str,
    suffix: &str,
    kind: &str,
) -> BTreeMap<String, (Value, String)> {
    let mut out = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (root, title) in roots {
        for (name, path) in files(root, folder) {
            if !name.ends_with(suffix) || !seen.insert(name) {
                continue;
            }
            let Some(mut obj) = catalog::json_file(&path) else {
                continue;
            };
            let Some(rows) = obj[kind].as_array_mut() else {
                continue;
            };
            for row in rows.drain(..) {
                let Some(id) = row["id"].as_str() else {
                    continue;
                };
                if id.is_empty() || id.len() > 510 || id.chars().any(char::is_control) {
                    continue;
                }
                out.entry(id.to_owned())
                    .or_insert_with(|| (row, title.clone()));
            }
        }
    }
    out
}
pub(super) fn book(game: &Path, items: &Catalog, meta: &Value, labels: Option<Language>) -> Value {
    let roots = roots(game, items, meta);
    let rules = roots
        .iter()
        .find_map(|(dir, _)| catalog::json_file(&dir.join("shared/rules.json")))
        .unwrap_or_default();
    let mut limits = serde_json::Map::new();
    for k in ["positive", "negative", "locked_positive", "locked_negative"] {
        let fallback = if k.starts_with("locked") { 3 } else { 5 };
        limits.insert(
            k.into(),
            json!(rules[format!("quirks_max_{k}")]
                .as_u64()
                .unwrap_or(fallback)),
        );
    }
    let defs = definitions(&roots, "shared/quirk", "quirk_library.json", "quirks");
    let mut buffs = BTreeMap::new();
    let mut strings = BTreeMap::new();
    if let Some(lang) = labels.filter(|_| !defs.is_empty()) {
        let used: BTreeSet<_> = defs.values().flat_map(|(q, _)| list(&q["buffs"])).collect();
        buffs = definitions(&roots, "shared/buffs", "buffs.json", "buffs")
            .into_iter()
            .filter(|(id, _)| used.contains(id.as_str()))
            .map(|(id, (b, _))| (id, b))
            .collect();
        let mut wanted: BTreeSet<_> = buffs
            .values()
            .map(|b| key_id(&effects::tooltip(b)))
            .collect();
        for id in defs.keys() {
            for part in ["name", "description"] {
                wanted.insert(key_id(&format!("str_quirk_{part}_{id}")));
            }
        }
        strings = text::read(&roots, &wanted, lang);
    }
    let mut entries = serde_json::Map::new();
    for (id, (q, source)) in defs {
        let name = strings
            .get(&key_id(&format!("str_quirk_name_{id}")))
            .unwrap_or(&id);
        let description = strings.get(&key_id(&format!("str_quirk_description_{id}")));
        let effect = if let Some(lang) = labels {
            effects::describe(lang, &q, &buffs, &strings, description)
        } else {
            String::new()
        };
        let tags = list(&q["tags"]);
        let kind = if q["is_disease"] == true {
            "disease"
        } else if q["is_positive"] == true {
            "positive"
        } else {
            "negative"
        };
        let duration = if q["evolution_class_id"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
        {
            q["evolution_duration_min"]
                .as_u64()
                .unwrap_or(0)
                .min(i32::MAX as u64)
        } else {
            0
        };
        let slots = q["slot_size"].as_u64().unwrap_or(1).min(u32::MAX as u64);
        let entry = json!({"duration":duration,"slots":slots,"name":name,"source":source,"effect":effect,"kind":kind,
            "conflicts":list(&q["incompatible_quirks"]),"cantLock":tags.contains(&"cant_lock"),"unique":tags.contains(&"singleton")});
        entries.insert(id, entry);
    }
    json!({"entries":entries,"limits":limits})
}

pub(super) fn validate(book: &Value, old: &Value, new: &Value) -> Result<(), String> {
    let old = old.as_object().ok_or("存档怪癖数据异常")?;
    let next = new.as_object().ok_or("怪癖格式错误")?;
    let entries = &book["entries"];
    for (id, flag) in old {
        if next.get(id) != Some(flag) && entries[id]["kind"] == "disease" {
            return Err("不支持修改疾病状态".into());
        }
    }
    for (id, flag) in next {
        if !flag.is_boolean() {
            return Err("锁定状态无效".into());
        }
        if old.get(id) == Some(flag) {
            continue;
        }
        let q = &entries[id];
        if q.is_null() || q["kind"] == "disease" {
            return Err(format!("无法添加或锁定该怪癖：{id}"));
        }
        if flag == true && q["cantLock"] == true {
            return Err(format!("该怪癖无法锁定：{id}"));
        }
        if !old.contains_key(id) {
            for other in next.keys().filter(|k| *k != id) {
                if list(&q["conflicts"]).contains(&other.as_str())
                    || list(&entries[other]["conflicts"]).contains(&id.as_str())
                {
                    return Err(format!("互斥怪癖：{id}、{other}"));
                }
            }
        }
    }
    for group in ["positive", "negative"] {
        for lock in [false, true] {
            let k = if lock {
                format!("locked_{group}")
            } else {
                group.into()
            };
            let max = book["limits"][k].as_u64().ok_or("缺少怪癖上限")? as usize;
            let count = |map: &serde_json::Map<String, Value>| {
                map.iter()
                    .filter(|(id, v)| entries[*id]["kind"] == group && (!lock || **v == true))
                    .map(|(id, _)| {
                        if lock {
                            1
                        } else {
                            entries[id]["slots"].as_u64().unwrap_or(1) as usize
                        }
                    })
                    .sum::<usize>()
            };
            if count(next) > max.max(count(old)) {
                return Err("怪癖或锁定数量超过战役上限".into());
            }
        }
    }
    Ok(())
}

pub(super) fn unique(
    book: &Value,
    before: &Value,
    changes: &BTreeMap<String, Patch>,
) -> Result<(), String> {
    let heroes = before["heroes"].as_object().ok_or("缺少名册")?;
    for (id, patch) in changes {
        let Some(next) = patch.get("quirks").and_then(Value::as_object) else {
            continue;
        };
        for key in next.keys() {
            if book["entries"][key]["unique"] != true || heroes[id]["quirks"].get(key).is_some() {
                continue;
            }
            if heroes.iter().any(|(other, h)| {
                other != id
                    && changes
                        .get(other)
                        .and_then(|p| p.get("quirks"))
                        .unwrap_or(&h["quirks"])
                        .get(key)
                        .is_some()
            }) {
                return Err(format!("名册中已有唯一怪癖：{key}"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_conflicts_and_limits() {
        let book = json!({"limits":{"positive":2,"negative":1,"locked_positive":1,"locked_negative":1},
      "entries":{"p":{"kind":"positive","conflicts":["n"]},"s":{"kind":"positive","unique":true},
      "t":{"kind":"positive"},"n":{"kind":"negative","cantLock":true},"d":{"kind":"disease"}}});
        let old = json!({"p":true,"d":false});
        for bad in [
            json!({"p":true}),
            json!({"p":true,"d":false,"n":false}),
            json!({"d":false,"n":true}),
            json!({"d":false,"p":true,"s":true}),
            json!({"d":false,"p":true,"s":false,"t":false}),
            json!({"d":false,"z":false}),
            json!({"d":false,"p":2}),
        ] {
            assert!(validate(&book, &old, &bad).is_err(), "{bad}");
        }
        assert!(validate(&book, &old, &json!({"p":false,"d":false,"s":true})).is_ok());
        let before = json!({"heroes":{"1":{"quirks":{"s":false}},"2":{"quirks":{}}}});
        let edits = serde_json::from_value(json!({"2":{"quirks":{"s":true}}})).unwrap();
        assert!(unique(&book, &before, &edits).is_err());
    }
    #[test]
    fn active_mod_overrides_and_preserves_existing_rows() {
        let root = std::env::temp_dir().join(format!("dms-quirks-{}", saves::now()));
        let addon = root.join("mod");
        for (dir, positive) in [(&root, false), (&addon, true)] {
            fs::create_dir_all(dir.join("shared/quirk")).unwrap();
            fs::write(
                dir.join("shared/quirk/quirk_library.json"),
                json!({"quirks":[{"id":"sample","is_positive":positive,"slot_size":2,"evolution_class_id":"next","evolution_duration_min":7}]}).to_string(),
            )
            .unwrap();
        }
        fs::create_dir_all(addon.join("localization")).unwrap();
        fs::write(addon.join("localization/m.string_table.xml"),r#"<language id="schinese"><entry id="str_quirk_name_sample">测试怪癖</entry><entry id="str_quirk_description_sample">速度 +3</entry></language>"#).unwrap();
        let m = json!({"name":"123","source":"Steam"});
        let items = Catalog::from([(
            "s:123".into(),
            catalog::Entry {
                root: addon,
                launch: m.clone(),
                record: json!({"title":"测试模组"}),
                ..Default::default()
            },
        )]);
        assert_eq!(
            book(&root, &items, &json!({}), Some(Language::Chinese))["entries"]["sample"]["kind"],
            "negative"
        );
        let lib = book(&root, &items, &json!({"mods":[m]}), Some(Language::Chinese));
        let row = &lib["entries"]["sample"];
        assert_eq!(row["kind"], "positive");
        assert_eq!(row["slots"], 2);
        assert_eq!(row["name"], "测试怪癖");
        assert_eq!(row["effect"], "速度 +3");
        let mut hero = json!({"actor":{"name":"hero","current_hp":10},"heroClass":"crusader","resolveXp":2,"stress":0,
       "armour_rank":0,"weapon_rank":0,"quirks":{"keep":{"mission_count":7,"is_locked":false,"custom":10},"remove":{"is_locked":true}}});
        let edit = serde_json::from_value(json!({"quirks":{"sample":true,"keep":true}})).unwrap();
        let after = json_hero(&mut hero, Some(&edit), &lib).unwrap();
        assert_eq!(after["quirks"], json!({"sample":true,"keep":true}));
        assert_eq!(
            hero["quirks"]["keep"],
            json!({"mission_count":7,"is_locked":true,"custom":10})
        );
        assert_eq!(hero["quirks"]["sample"]["evolution_duration_remaining"], 7);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[ignore = "read definitions from the installed library"]
    fn local_quirks() {
        let loc = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&loc);
        let mods: Vec<_> = items.values().map(|e| &e.launch).collect();
        let meta = json!({"mods":mods,"rules":{"dlc":campaign::installed(&loc.game)}});
        let en = book(&loc.game, &items, &meta, Some(Language::English));
        assert_eq!(en["entries"]["god_fearing"]["name"], "God Fearing");
        assert!(en["entries"]["warrior_of_light"]["effect"]
            .as_str()
            .unwrap()
            .contains("DMG"));
        let book = book(&loc.game, &items, &meta, Some(Language::Chinese));
        let entries = book["entries"].as_object().unwrap();
        println!(
            "{} entries, {} mod entries",
            entries.len(),
            entries
                .values()
                .filter(|v| v["source"] != "原版"
                    && v["source"] != "猩红庭院"
                    && v["source"] != "疯狂之色")
                .count()
        );
        for (id, v) in entries {
            if v["name"] == *id || v["effect"].as_str().unwrap().starts_with("未找到") {
                println!("Missing: {id} {}", v["name"])
            }
        }
        for id in [
            "god_fearing",
            "warrior_of_light",
            "kleptomaniac",
            "Eunectes_Quirk1",
            "MingHanNingXin",
            "FYDT_SBKD",
            "Rni_Princess",
        ] {
            if let Some(row) = entries.get(id) {
                println!(
                    "{id} {} {}",
                    row["name"],
                    row["effect"]
                        .as_str()
                        .unwrap()
                        .chars()
                        .take(92)
                        .collect::<String>()
                )
            }
        }
        assert_eq!(entries["god_fearing"]["name"], "敬神");
        assert!(entries["warrior_of_light"]["effect"]
            .as_str()
            .unwrap()
            .contains("伤害"));
    }
}
