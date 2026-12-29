//! The codex indexes installed definitions, independently of save edits or mod priority.
use super::*;
use quirks::{definitions, effects, files, list, text, Language};
mod drops;

pub(crate) type Images = BTreeMap<String, (PathBuf, PathBuf)>;
type Roots = Vec<(PathBuf, String)>;
fn array(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub(super) fn official(game: &Path) -> Roots {
    let mut roots = vec![(game.to_owned(), "base".into())];
    for (id, p) in campaign::dlc_paths(game).filter(|(id, _)| *id != "arena_mp") {
        // Several features share their parent DLC's strings, loot and icons.
        if let Some(parent) = p
            .parent()
            .filter(|p| p.ends_with("features"))
            .and_then(Path::parent)
        {
            if !roots.iter().any(|(dir, _)| dir == parent) {
                roots.push((
                    parent.to_owned(),
                    if parent.ends_with("4964110_fires_edge") {
                        "fires_edge"
                    } else {
                        "crimson_court"
                    }
                    .into(),
                ));
            }
        }
        roots.push((p, id.into()));
    }
    roots
}

#[derive(Default)]
struct Book {
    rows: Vec<Value>,
    drops: Vec<Value>,
    images: Images,
    buffs: BTreeMap<String, Value>,
    strings: BTreeMap<u32, String>,
    warnings: Vec<String>,
}

impl Book {
    // Each mod gets an isolated namespace with official definitions as fallback.
    fn add(&mut self, roots: &Roots, lang: Language, is_mod: bool) {
        let mut entries = Vec::new();
        let start = self.drops.len();
        let mut icons = BTreeMap::new();
        for (root, source) in roots {
            drops::read(root, source, &mut self.drops);
            for (file, p) in files(root, "trinkets") {
                if !file.ends_with(".entries.trinkets.json") {
                    continue;
                }
                let mut doc = catalog::json_file(&p).unwrap_or_default();
                let Some(items) = doc.get_mut("entries").and_then(Value::as_array_mut) else {
                    self.warnings.push(format!("{source} / {file}"));
                    continue;
                };
                for item in items.drain(..) {
                    if item["id"].as_str().is_some_and(|id| {
                        !id.is_empty() && id.len() < 512 && !id.chars().any(char::is_control)
                    }) {
                        entries.push((source, file.clone(), item))
                    }
                }
            }
            for (name, path) in files(root, "panels/icons_equip/trinket") {
                if let Some(id) = name
                    .strip_prefix("inv_trinket+")
                    .and_then(|n| n.strip_suffix(".png"))
                {
                    icons.insert(id.to_owned(), (root.clone(), path));
                }
            }
        }
        if entries.is_empty() {
            return;
        }
        let sets = definitions(roots, "trinkets", ".sets.trinkets.json", "sets");
        let used: BTreeSet<_> = entries
            .iter()
            .map(|(_, _, t)| t)
            .chain(sets.values().map(|v| &v.0))
            .flat_map(|t| list(&t["buffs"]))
            .collect();
        // Keep conflicting definitions visible without changing the quirk editor's precedence.
        let mut buffs = BTreeMap::<String, Value>::new();
        let mut conflicts = BTreeMap::<String, Vec<Value>>::new();
        for (root, _) in roots {
            for (name, path) in files(root, "shared/buffs") {
                if !name.ends_with("buffs.json") {
                    continue;
                }
                let Some(doc) = catalog::json_file(&path) else {
                    continue;
                };
                for b in array(&doc["buffs"]) {
                    let Some(id) = b["id"].as_str() else { continue };
                    if is_mod && !used.contains(id) {
                        continue;
                    }
                    if let Some(previous) = buffs.insert(id.to_owned(), b.clone()) {
                        if previous != *b {
                            conflicts
                                .entry(id.to_owned())
                                .or_insert_with(|| vec![previous])
                                .push(b.clone());
                        }
                    }
                }
            }
        }
        for id in used {
            if let Some(b) = self.buffs.get(id) {
                buffs.entry(id.to_owned()).or_insert_with(|| b.clone());
            }
        }
        let mut wanted: BTreeSet<_> = buffs
            .values()
            .map(|b| key_id(&effects::tooltip(b)))
            .collect();
        for (_, _, t) in &entries {
            wanted.insert(key_id(&format!(
                "str_inventory_title_trinket{}",
                t["id"].as_str().unwrap()
            )));
            for c in list(&t["hero_class_requirements"]) {
                wanted.insert(key_id(&format!("hero_class_name_{c}")));
            }
            for k in ["rarity", "visual_rarity"] {
                if let Some(r) = t[k].as_str() {
                    wanted.insert(key_id(&format!("trinket_rarity_{r}")));
                }
            }
        }
        for d in &self.drops[start..] {
            if d["kind"] == "plot" {
                wanted.insert(key_id(&format!(
                    "str_caretaker_goal_{}",
                    d["code"].as_str().unwrap_or_default()
                )));
            }
        }
        let mut strings = text::read(roots, &wanted, lang);
        for k in wanted {
            if let Some(s) = self.strings.get(&k) {
                strings.entry(k).or_insert_with(|| s.clone());
            }
        }
        let label = |prefix: &str, id: &str| {
            strings
                .get(&key_id(&format!("{prefix}{id}")))
                .cloned()
                .unwrap_or_else(|| id.into())
        };
        for d in &mut self.drops[start..] {
            if d["kind"] == "plot" {
                d["title"] = json!(label(
                    "str_caretaker_goal_",
                    d["code"].as_str().unwrap_or_default()
                ))
            }
        }
        let describe = |t: &Value| {
            // Hidden tiers implement stack counts, e.g. one bonus per remaining use.
            let ids: Vec<_> = list(&t["buffs"])
                .into_iter()
                .filter(|id| {
                    !buffs
                        .get(*id)
                        .is_some_and(|b| b["has_description"] == false)
                })
                .collect();
            // Backer items repeat IDs. Pair equal damage-low/high stacks before formatting.
            let mut counts = BTreeMap::new();
            for id in &ids {
                *counts.entry(*id).or_insert(0) += 1;
            }
            let mut groups = BTreeMap::<usize, Vec<&str>>::new();
            for id in ids {
                if let Some(n) = counts.remove(id) {
                    groups.entry(n).or_default().push(id)
                }
            }
            groups
                .into_iter()
                .map(|(n, group)| {
                    let line =
                        effects::describe(lang, &json!({"buffs":group}), &buffs, &strings, None)
                            .replace('\u{200b}', "");
                    if n == 1 {
                        line
                    } else {
                        line.split(" · ")
                            .map(|s| format!("{s} ×{n}"))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    }
                })
                .collect::<Vec<_>>()
                .join(" · ")
        };
        for (source, file, t) in entries {
            let id = t["id"].as_str().unwrap();
            let key = format!("{source}/{file}/{id}");
            let icon = icons.get(&id.to_ascii_lowercase());
            if let Some(pair) = icon {
                self.images.insert(key.clone(), pair.clone());
            }
            let set = t["set_id"].as_str().and_then(|s| sets.get(s));
            let conflicts: BTreeMap<_, _> = list(&t["buffs"])
                .into_iter()
                .filter_map(|id| conflicts.get(id).map(|v| (id, v)))
                .collect();
            let names: Vec<_> = list(&t["hero_class_requirements"])
                .iter()
                .map(|id| label("hero_class_name_", id))
                .collect();
            let rarity = label("trinket_rarity_", t["rarity"].as_str().unwrap_or_default());
            let visual = t["visual_rarity"]
                .as_str()
                .map(|id| label("trinket_rarity_", id));
            self.rows.push(json!({
                "key":key, "source":source, "modded":is_mod, "file":file,
                "name":label("str_inventory_title_trinket",id), "heroes":names,
                "rarity":rarity, "visual":visual, "effect":describe(&t),
                "bonus":set.map(|(s,_)|describe(s)), "set":set.map(|(s,_)|s),
                "raw":t, "icon":icon.is_some(), "conflicts":conflicts
            }));
        }
        if !is_mod {
            self.strings = strings;
            self.buffs = buffs
        }
    }
    fn index(game: &Path, mods: Roots, english: bool) -> Self {
        let lang = if english {
            Language::English
        } else {
            Language::Chinese
        };
        let mut book = Self::default();
        book.add(&official(game), lang, false);
        for root in mods {
            book.add(&vec![root], lang, true)
        }
        book
    }
    fn payload(self) -> (Value, Images) {
        (
            json!({"entries":self.rows,"drops":self.drops,"warnings":self.warnings}),
            self.images,
        )
    }
}

#[tauri::command]
pub(crate) async fn trinkets(english: bool, state: State<'_, Data>) -> Reply {
    let mods = state
        .items
        .lock()
        .map_err(err)?
        .iter()
        .map(|(id, e)| (e.root.clone(), id.clone()))
        .collect();
    let (data, images) = tauri::async_runtime::spawn_blocking(move || -> Result<_, String> {
        Ok(Book::index(&catalog::locations()?.game, mods, english).payload())
    })
    .await
    .map_err(err)??;
    *state.trinket_images.lock().map_err(err)? = images;
    Ok(data)
}

// Only resolve opaque keys already found by the index. Never join a UI string to a path.
#[tauri::command]
pub(crate) async fn trinket_icons(keys: Vec<String>, state: State<'_, Data>) -> Reply {
    icons(keys, &state.trinket_images).await
}
pub(super) async fn icons(keys: Vec<String>, index: &Mutex<Images>) -> Reply {
    let paths = {
        let images = index.lock().map_err(err)?;
        keys.into_iter()
            .take(48)
            .filter_map(|key| images.get(&key).cloned().map(|p| (key, p)))
            .collect::<Vec<_>>()
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mut out = serde_json::Map::new();
        for (k, (root, p)) in paths {
            if let Ok(img) = catalog::png(&root, &p, 2_000_000) {
                out.insert(k, json!(img));
            }
        }
        Value::Object(out)
    })
    .await
    .map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trinket_weights_and_duplicate_sources() {
        let root = std::env::temp_dir().join(format!(
            "studio-trinkets-{}-{}",
            std::process::id(),
            saves::now()
        ));
        fs::create_dir_all(root.join("loot")).unwrap();
        fs::create_dir_all(root.join("trinkets")).unwrap();
        let loot = root.join("loot/loot.json");
        let items = root.join("trinkets/test.entries.trinkets.json");
        fs::write(&loot,r#"{"loot_tables":[{"id":"T","entries":[{"type":"nothing","chances":5},{"type":"trinket","data":{"rarity":"rare"},"chances":3},{"type":"item","chances":2,"data":{"type":"trinket","id":"ring"}},{"type":"trinket","data":{"rarity":"common"},"chances":0}]}]}"#).unwrap();
        fs::write(
            &items,
            r#"{"entries":[{"id":"ring","rarity":"rare","buffs":[]}]}"#,
        )
        .unwrap();
        let book = Book::index(&root, vec![(root.clone(), "other".into())], false);
        assert_eq!(book.drops.len(), 4);
        assert_eq!(book.drops[0]["total"].as_f64(), Some(10.0));
        assert_eq!(book.drops[1]["item"], "ring");
        assert_ne!(book.rows[0]["key"], book.rows[1]["key"]);
        assert_eq!(book.rows[1]["name"], "ring");
        assert!(book.images.is_empty());
        fs::remove_file(loot).unwrap();
        fs::remove_file(items).unwrap();
        for path in [root.join("loot"), root.join("trinkets"), root] {
            fs::remove_dir(path).unwrap();
        }
    }

    #[test]
    #[ignore = "requires a local game installation"]
    fn local_trinkets() {
        let l = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&l);
        for english in [false, true] {
            let b = Book::index(
                &l.game,
                items
                    .iter()
                    .map(|(k, e)| (e.root.clone(), k.clone()))
                    .collect(),
                english,
            );
            let official: Vec<_> = b.rows.iter().filter(|t| t["modded"] == false).collect();
            println!(
                "{} official / {} total / {} icons / {} drop rules / {:?} skipped",
                official.len(),
                b.rows.len(),
                b.images.len(),
                b.drops.len(),
                b.warnings
            );
            for t in &official {
                assert_eq!(t["icon"], true, "{}", t["key"]);
                assert_ne!(t["name"], t["raw"]["id"], "{}", t["key"]);
            }
            let ring = official
                .iter()
                .find(|t| t["raw"]["id"] == "focus_ring")
                .unwrap();
            println!("{ring}");
            assert!(official.len() >= 490);
            assert!(ring["effect"].as_str().unwrap().contains("+10"));
            assert!(b
                .drops
                .iter()
                .any(|d| d["item"] == "boss_prophet" && d["kind"] == "plot"));
            assert!(b
                .drops
                .iter()
                .any(|d| d["rarity"] == "very_rare" && d["level"] == 3 && d["code"] == "T"));
            assert!(b
                .images
                .values()
                .all(|(r, p)| catalog::png(r, p, 2_000_000).is_ok()));
        }
    }
}
