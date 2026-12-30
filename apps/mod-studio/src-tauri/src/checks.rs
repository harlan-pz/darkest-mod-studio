//! Read-only checks against the selected campaign, not every installed DLC.
use super::*;
use std::collections::BTreeMap;

fn issue(kind: &str, owner: &str, detail: &str, block: bool) -> Value {
    json!({"kind":kind,"owner":owner,"detail":detail,"block":block})
}

// The manifest is untrusted. Look up only paths from the scanner, never join
// an absolute path or parent traversal taken from modfiles.txt.
fn manifest(entry: &catalog::Entry, id: &str, out: &mut Vec<Value>) {
    let path = entry.root.join("modfiles.txt");
    if !path.exists() {
        return;
    }
    if saves::plain(&path).is_err() || fs::metadata(&path).map_or(true, |m| m.len() > 16_000_000) {
        out.push(issue("manifest", id, "modfiles.txt", false));
        return;
    }
    let Ok(text) = fs::read_to_string(path) else {
        out.push(issue("manifest", id, "modfiles.txt", false));
        return;
    };
    let paths: BTreeMap<_, _> = entry.files.iter().map(|f| (f.to_lowercase(), f)).collect();
    let mut count = 0;
    for line in text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        let Some((name, bytes)) = line.rsplit_once(char::is_whitespace).and_then(|(n, s)| {
            Some((
                n.trim_end().replace('\\', "/").to_lowercase(),
                s.parse::<u64>().ok()?,
            ))
        }) else {
            out.push(issue("manifest", id, "modfiles.txt", false));
            break;
        };
        if matches!(
            name.as_str(),
            "project.xml"
                | "preview_icon.png"
                | "modfiles.txt"
                | "readme.md"
                | "desktop.ini"
                | "thumbs.db"
        ) || name.ends_with(".log")
            || name.ends_with(".lnk")
        {
            continue;
        }
        let actual = paths
            .get(&name)
            .and_then(|file| fs::metadata(entry.root.join(file)).ok())
            .map(|m| m.len());
        if actual != Some(bytes) {
            count += 1;
            if count <= 8 {
                let size = actual.map_or_else(|| "—".to_owned(), |n| n.to_string());
                out.push(issue(
                    "size",
                    id,
                    &format!("{name}  ({bytes} → {size} B)"),
                    false,
                ));
            }
        }
    }
    if count > 8 {
        out.push(issue("manifest", id, &format!("+{}", count - 8), false))
    }
}

pub fn identity(items: &Catalog, ids: &[String]) -> Vec<Value> {
    let mut out = vec![];
    for id in ids {
        let Some(e) = items.get(id) else {
            out.push(issue("missing", id, id, true));
            continue;
        };
        if e.record["nested"] == true {
            out.push(issue("nested", id, &e.root.to_string_lossy(), true));
        } else if e.launch["source"] == "mod_local_source" {
            let others: Vec<_> = items
                .iter()
                .filter(|(key, v)| {
                    *key != id
                        && v.record["nested"] != true
                        && v.launch["source"] == "mod_local_source"
                        && v.launch["name"].as_str().is_some_and(|n| {
                            n.eq_ignore_ascii_case(e.launch["name"].as_str().unwrap_or(""))
                        })
                })
                .map(|(_, v)| v.root.display().to_string())
                .collect();
            if !others.is_empty() {
                out.push(issue(
                    "duplicate",
                    id,
                    &format!("{} / {}", e.root.display(), others.join(" / ")),
                    true,
                ))
            }
        }
    }
    out
}

#[derive(Default)]
struct Index {
    available: BTreeSet<String>,
    inactive: BTreeMap<String, BTreeSet<String>>,
    refs: BTreeMap<String, BTreeSet<String>>,
    seen: BTreeSet<String>,
    unreadable: usize,
    bytes: u64,
}
fn interested(f: &str) -> bool {
    [
        ".effects.darkest",
        ".info.darkest",
        ".art.darkest",
        ".buffs.json",
        ".rarities.trinkets.json",
        ".entries.trinkets.json",
        "quirk_library.json",
        "/persist.roster.json",
    ]
    .iter()
    .any(|ext| f.ends_with(ext))
}
impl Index {
    fn file(&mut self, root: &Path, file: &str, provider: &str, active: bool, selected: bool) {
        let lower = file.to_lowercase();
        if !interested(&lower) || (active && !self.seen.insert(lower.clone())) {
            return;
        }
        let path = root.join(file);
        let Ok(meta) = fs::metadata(&path) else {
            self.unreadable += 1;
            return;
        };
        if meta.len() > 12_000_000 || self.bytes + meta.len() > 192_000_000 {
            self.unreadable += 1;
            return;
        }
        self.bytes += meta.len();
        let mut define = |key: String| {
            if active {
                self.available.insert(key);
            } else {
                self.inactive
                    .entry(key)
                    .or_default()
                    .insert(provider.into());
            }
        };
        let mut refer = |key: String| {
            if selected {
                self.refs.entry(provider.into()).or_default().insert(key);
            }
        };
        if lower.ends_with(".darkest") {
            let Ok(text) = fs::read_to_string(path) else {
                self.unreadable += 1;
                return;
            };
            let hero = lower.split('/').nth(1).unwrap_or("");
            for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
                let Some((kind, rest)) = line.split_once(':') else {
                    continue;
                };
                if !matches!(
                    kind,
                    "skill" | "effect" | "combat_skill" | "riposte_skill" | "camping_skill"
                ) {
                    continue;
                }
                let row = editor::monsters::fields(rest);
                if kind == "effect" {
                    if let Some(name) = row["name"].as_str() {
                        define(format!("effect:{name}"))
                    }
                } else if kind == "combat_skill" && lower.starts_with("heroes/") {
                    if let Some(name) = row["id"].as_str() {
                        let key = format!("skill:{hero}/{name}");
                        if lower.ends_with(".art.darkest") {
                            refer(key)
                        } else {
                            define(key)
                        }
                    }
                }
                for (field, kind) in [("effect", "effect"), ("buff_ids", "buffs")] {
                    for s in row[field]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                    {
                        refer(format!("{kind}:{s}"));
                    }
                }
            }
        } else {
            let Some(data) = catalog::json_file(&path) else {
                self.unreadable += 1;
                return;
            };
            for kind in ["buffs", "rarities", "quirks", "entries"] {
                for row in data[kind].as_array().into_iter().flatten() {
                    if let Some(name) = row["id"].as_str() {
                        define(format!("{kind}:{name}"));
                    }
                    if let Some(r) = row["rarity"].as_str() {
                        refer(format!("rarities:{r}"))
                    }
                    for buff in row["buffs"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                    {
                        refer(format!("buffs:{buff}"))
                    }
                }
            }
            if let Some(heroes) = data["data"]["heroes"].as_object() {
                for h in heroes.values() {
                    if let Some(q) = h["quirks"].as_object() {
                        for name in q.keys() {
                            refer(format!("quirks:{name}"))
                        }
                    }
                }
            }
        }
    }
    fn directory(&mut self, root: &Path, provider: &str, active: bool) {
        for folder in [
            "effects",
            "heroes",
            "shared/buffs",
            "shared/quirk",
            "trinkets",
        ] {
            for f in walkdir::WalkDir::new(root.join(folder))
                .max_depth(3)
                .into_iter()
                .flatten()
                .filter(|f| f.file_type().is_file())
            {
                if let Ok(rel) = f.path().strip_prefix(root) {
                    self.file(
                        root,
                        &rel.to_string_lossy().replace('\\', "/"),
                        provider,
                        active,
                        false,
                    )
                }
            }
        }
    }
}

pub fn inspect(
    loc: &Locations,
    items: &Catalog,
    ids: &[String],
    saved: &Value,
    rules: Option<&campaign::Rules>,
) -> Vec<Value> {
    let mut out = identity(items, ids);
    let mut index = Index::default();
    let enabled: BTreeSet<_> = ids.iter().collect();
    for id in ids {
        let Some(item) = items.get(id) else { continue };
        manifest(item, id, &mut out);
        for f in &item.files {
            index.file(&item.root, f, id, true, true)
        }
    }
    let dlc = rules
        .map(|r| r.dlc.clone())
        .or_else(|| serde_json::from_value(saved["rules"]["dlc"].clone()).ok());
    for (name, dir) in campaign::dlc_paths(&loc.game) {
        let on = dlc
            .as_ref()
            .is_some_and(|list| list.iter().any(|v| v == name));
        index.directory(&dir, name, on);
    }
    index.directory(&loc.game, "base", true);
    for (id, item) in items {
        if enabled.contains(id) {
            continue;
        }
        for f in &item.files {
            index.file(&item.root, f, id, false, false)
        }
    }
    for (owner, refs) in &index.refs {
        let mut groups: BTreeMap<(&str, String), Vec<&str>> = BTreeMap::new();
        for key in refs.difference(&index.available) {
            if let Some(sources) = index.inactive.get(key) {
                let dlc = sources.iter().find(|s| !items.contains_key(*s));
                let label = dlc.cloned().unwrap_or_else(|| {
                    sources
                        .iter()
                        .take(3)
                        .map(|s| {
                            items
                                .get(s)
                                .and_then(|e| e.record["title"].as_str())
                                .unwrap_or(s)
                        })
                        .collect::<Vec<_>>()
                        .join(" / ")
                });
                let kind = if dlc.is_some() { "dlc" } else { "dependency" };
                groups.entry((kind, label)).or_default().push(key);
            } else if key.starts_with("skill:")
                || key.starts_with("quirks:")
                || key.starts_with("effect:")
            {
                groups
                    .entry(("undefined", String::new()))
                    .or_default()
                    .push(key);
            }
        }
        for ((kind, source), keys) in groups {
            let sample = keys.iter().take(4).copied().collect::<Vec<_>>().join(", ");
            let mut msg = issue(kind, owner, &sample, false);
            msg["source"] = json!(source);
            msg["count"] = json!(keys.len());
            out.push(msg);
        }
    }
    if index.unreadable > 0 {
        out.push(issue("partial", "", &index.unreadable.to_string(), false))
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_manifest_duplicate_and_dependency() {
        let game = std::env::temp_dir().join(format!("studio-nested-{}", saves::now()));
        let loc = Locations {
            game: game.clone(),
            workshop: game.join("workshop"),
            official: game.join("official"),
            ..Default::default()
        };
        let dir = game.join("mods/pack/sub/Strong Start");
        fs::create_dir_all(dir.join("heroes/test")).unwrap();
        fs::write(
            dir.join("project.xml"),
            "<project><Title>Strong Start</Title></project>",
        )
        .unwrap();
        fs::write(
            dir.join("heroes/test/test.info.darkest"),
            r#"combat_skill: .id "main" .effect "Baron Stress""#,
        )
        .unwrap();
        fs::write(
            dir.join("heroes/test/test.art.darkest"),
            r#"combat_skill: .id "absent""#,
        )
        .unwrap();
        fs::write(
            dir.join("modfiles.txt"),
            "heroes/test/test.info.darkest 1\n../../untrusted 123\n",
        )
        .unwrap();
        let dlc = game.join("dlc/580100_crimson_court/features/crimson_court/effects");
        fs::create_dir_all(&dlc).unwrap();
        fs::write(
            dlc.join("boss.effects.darkest"),
            r#"effect: .name "Baron Stress""#,
        )
        .unwrap();
        let (items, _) = catalog::scan(&loc);
        let ids = vec!["l:Strong Start".to_owned()];
        let issues = inspect(&loc, &items, &ids, &json!({"rules":{"dlc":[]}}), None);
        for kind in ["nested", "size", "undefined", "dlc"] {
            assert!(issues.iter().any(|i| i["kind"] == kind), "{issues:?}");
        }
        catalog::promote(&loc, &items[&ids[0]]).unwrap();
        let (items, _) = catalog::scan(&loc);
        assert!(identity(&items, &ids).is_empty());
        assert!(!inspect(
            &loc,
            &items,
            &ids,
            &json!({"rules":{"dlc":["crimson_court"]}}),
            None
        )
        .iter()
        .any(|i| i["kind"] == "dlc"));
        fs::create_dir_all(game.join("mods/second")).unwrap();
        fs::copy(
            game.join("mods/Strong Start/project.xml"),
            game.join("mods/second/project.xml"),
        )
        .unwrap();
        let (items, _) = catalog::scan(&loc);
        assert_eq!(identity(&items, &ids)[0]["kind"], "duplicate");
        fs::remove_dir_all(game).unwrap();
    }
    #[test]
    #[ignore = "uses local library read-only"]
    fn local_dependencies() {
        let loc = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&loc);
        let ids = vec![
            "s:3404150724".into(),
            "s:3545220717".into(),
            "s:1689234891".into(),
        ];
        let issues = inspect(&loc, &items, &ids, &json!({"rules":{"dlc":[]}}), None);
        println!("{}", json!(issues));
        assert!(issues.iter().any(|i| i["source"] == "crimson_court"));
        assert!(issues.iter().any(|i| i["detail"]
            .as_str()
            .is_some_and(|s| s.contains("pirouette"))));
        let issues = inspect(
            &loc,
            &items,
            &ids,
            &json!({"rules":{"dlc":campaign::installed(&loc.game)}}),
            None,
        );
        assert!(!issues.iter().any(|i| i["source"] == "crimson_court"));
    }
}
