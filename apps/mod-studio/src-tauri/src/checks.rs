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
        if (bytes == 0 && name.ends_with('/'))
            || matches!(
                name.as_str(),
                "project.xml"
                    | "preview_icon.png"
                    | "modfiles.txt"
                    | "readme.md"
                    | "desktop.ini"
                    | "thumbs.db"
            )
            || name.ends_with(".log")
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
            if let Some(folder) = e.record["folder"].as_str().filter(|name| !name.is_ascii()) {
                out.push(issue(
                    "folder",
                    id,
                    &catalog::compatible_folder(folder),
                    false,
                ));
            }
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
    unreadable: BTreeMap<String, Vec<String>>,
    incomplete: BTreeSet<String>,
    bytes: u64,
}
fn interested(f: &str) -> bool {
    // Tool presets and backups can contain full copies of game resources.
    if !matches!(
        f.split('/').next(),
        Some("effects" | "heroes" | "monsters" | "shared" | "trinkets" | "scripts")
    ) {
        return false;
    }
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
    fn failed(&mut self, provider: &str, file: &str, active: bool) {
        if !active {
            return;
        }
        self.unreadable
            .entry(provider.into())
            .or_default()
            .push(file.into());
        let prefix = if file.ends_with(".effects.darkest") {
            "effect:".into()
        } else if file.starts_with("heroes/") && file.ends_with(".info.darkest") {
            format!("skill:{}/", file.split('/').nth(1).unwrap_or_default())
        } else if file.ends_with(".buffs.json") {
            "buffs:".into()
        } else if file.ends_with("quirk_library.json") {
            "quirks:".into()
        } else if file.ends_with(".rarities.trinkets.json") {
            "rarities:".into()
        } else {
            return;
        };
        self.incomplete.insert(prefix);
    }
    fn file(&mut self, root: &Path, file: &str, provider: &str, active: bool, selected: bool) {
        let lower = file.to_lowercase();
        if !interested(&lower) || (active && !self.seen.insert(lower.clone())) {
            return;
        }
        let path = root.join(file);
        let Ok(meta) = fs::metadata(&path) else {
            self.failed(provider, &lower, active);
            return;
        };
        if meta.len() > 12_000_000 || self.bytes + meta.len() > 192_000_000 {
            self.failed(provider, &lower, active);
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
            let Some(text) = catalog::resource_text(&path) else {
                self.failed(provider, &lower, active);
                return;
            };
            let hero = lower.split('/').nth(1).unwrap_or("");
            for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
                let Some((kind, rest)) = line.split_once(':') else {
                    continue;
                };
                let kind = kind.trim();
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
                        let id = s.trim_matches(['"', '“', '”']);
                        if !id.is_empty() {
                            refer(format!("{kind}:{id}"));
                        }
                    }
                }
            }
        } else {
            let Some(data) = catalog::resource_json(&path) else {
                self.failed(provider, &lower, active);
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
    // Only selected mods supply references. A mod-free opening has none to resolve.
    if ids.is_empty() && saved["empty"] == true {
        return vec![];
    }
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
    let paths: Vec<_> = campaign::dlc_paths(&loc.game).collect();
    let on = |name: &str| {
        dlc.as_ref()
            .is_some_and(|list| list.iter().any(|v| v == name))
    };
    for (name, dir) in &paths {
        if on(name) {
            index.directory(dir, name, true);
        }
    }
    index.directory(&loc.game, "base", true);
    // Only look up alternate providers after indexing the full active loadout.
    for (name, dir) in paths {
        if !on(name) {
            index.directory(&dir, name, false);
        }
    }
    for (id, item) in items {
        if enabled.contains(id)
            || ids.iter().filter_map(|i| items.get(i)).any(|active| {
                let a = &active.record;
                let b = &item.record;
                a["title"].as_str().is_some_and(|title| {
                    !title.is_empty()
                        && title.eq_ignore_ascii_case(b["title"].as_str().unwrap_or_default())
                }) || (a["steam"] != b["steam"]
                    && a["published"]
                        .as_str()
                        .is_some_and(|n| n.parse::<u64>().is_ok_and(|id| id != 0))
                    && a["published"] == b["published"])
            })
        {
            continue;
        }
        for f in &item.files {
            index.file(&item.root, f, id, false, false)
        }
    }
    // Keep exact IDs for game matching. A nearby spelling is evidence for
    // review, not evidence that the user should enable another provider.
    let spelling = |key: &str| {
        let (kind, id) = key.split_once(':').unwrap_or_default();
        format!("{kind}:{}", id.trim().to_ascii_lowercase())
    };
    let similar: BTreeMap<_, _> = index
        .available
        .iter()
        .filter(|k| k.starts_with("effect:") || k.starts_with("skill:"))
        .map(|k| (spelling(k), k))
        .collect();
    for (owner, refs) in &index.refs {
        let mut groups: BTreeMap<(&str, String), Vec<&str>> = BTreeMap::new();
        for key in refs.difference(&index.available) {
            if index
                .incomplete
                .iter()
                .any(|prefix| key.starts_with(prefix))
            {
                groups
                    .entry(("unverified", String::new()))
                    .or_default()
                    .push(key);
                continue;
            }
            if let Some(found) = similar.get(&spelling(key)) {
                groups
                    .entry(("spelling", format!("{found:?}")))
                    .or_default()
                    .push(key);
            } else if let Some(sources) = index.inactive.get(key) {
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
            let sample = if kind == "spelling" {
                keys.iter()
                    .take(4)
                    .map(|key| format!("{key:?}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                keys.iter().take(4).copied().collect::<Vec<_>>().join(", ")
            };
            let mut msg = issue(kind, owner, &sample, false);
            msg["source"] = json!(source);
            msg["count"] = json!(keys.len());
            out.push(msg);
        }
    }
    for (provider, files) in index.unreadable {
        let mut msg = issue(
            "partial",
            &provider,
            &files.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
            false,
        );
        msg["count"] = json!(files.len());
        out.push(msg);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mod_free_opening_has_no_mod_reference_warnings() {
        let temp = tempfile::tempdir().unwrap();
        let loc = Locations {
            game: temp.path().into(),
            ..Default::default()
        };
        fs::create_dir(loc.game.join("trinkets")).unwrap();
        fs::write(loc.game.join("trinkets/arena.entries.trinkets.json"), "{").unwrap();
        let items = Catalog::default();
        let empty = json!({"empty": true, "mods": []});
        assert!(inspect(&loc, &items, &[], &empty, None).is_empty());
        let issues = inspect(&loc, &items, &["s:404".into()], &empty, None);
        assert!(issues
            .iter()
            .any(|i| i["kind"] == "missing" && i["block"] == true));
        assert!(issues.iter().any(|i| i["kind"] == "partial"));
    }

    #[test]
    fn exact_title_and_compatible_folder_rollback() {
        let temp = tempfile::tempdir().unwrap();
        let loc = Locations {
            game: temp.path().into(),
            ..Default::default()
        };
        let path = loc.game.join("mods/Test——End");
        fs::create_dir_all(&path).unwrap();
        let xml = "<project><Title> Title &amp; More </Title></project>";
        fs::write(path.join("project.xml"), xml).unwrap();
        let (items, _) = catalog::scan(&loc);
        let id = "l:Test——End".to_owned();
        let item = &items[&id];
        assert_eq!(item.record["title"], "Title & More");
        assert_eq!(
            build_options(&items, std::slice::from_ref(&id)).unwrap()["mods"][0]["name"],
            " Title & More "
        );
        let hint = identity(&items, &[id]);
        assert_eq!(hint[0]["kind"], "folder");
        let target = hint[0]["detail"].as_str().unwrap();
        assert!(target.is_ascii());
        assert!(catalog::repair_folder(&loc, item, "../other", || unreachable!()).is_err());
        assert!(catalog::repair_folder(&loc, item, target, || Err("save failed".into())).is_err());
        assert!(path.is_dir());
        catalog::repair_folder(&loc, item, target, || Ok(Value::Null)).unwrap();
        let (renamed, _) = catalog::scan(&loc);
        assert!(identity(&renamed, &[format!("l:{target}")]).is_empty());
        assert_eq!(
            fs::read_to_string(loc.game.join("mods").join(target).join("project.xml")).unwrap(),
            xml
        );
    }
    #[test]
    fn legacy_files_and_inactive_copies_do_not_invent_dependencies() {
        let temp = tempfile::tempdir().unwrap();
        let loc = Locations {
            game: temp.path().to_owned(),
            workshop: temp.path().join("workshop"),
            ..Default::default()
        };
        let a = loc.game.join("mods/hero");
        let b = loc.workshop.join("123");
        let c = loc.workshop.join("456");
        for (root, title) in [(&a, "Hero"), (&b, "Hero Original"), (&c, "Helper")] {
            fs::create_dir_all(root.join("effects")).unwrap();
            fs::write(root.join("project.xml"),format!("<project><Title>{title}</Title><PublishedFileId>123</PublishedFileId></project>")).unwrap();
        }
        fs::create_dir_all(a.join("heroes/a")).unwrap();
        fs::create_dir_all(a.join("_config/heroes")).unwrap();
        fs::write(
            a.join("_config/heroes/a.info.darkest"),
            r#"combat_skill: .effect "backup""#,
        )
        .unwrap();
        fs::write(
            a.join("heroes/a/a.art.darkest"),
            r#"combat_skill: .id "test""#,
        )
        .unwrap();
        fs::write(a.join("heroes/a/a.info.darkest"),encoding_rs::GBK.encode("// 中文注释\ncombat_skill: .id \"test\" .effect “valid effect” \"typo\" \"real\"").0).unwrap();
        fs::write(
            a.join("effects/hero.effects.darkest"),
            r#"effect: .name"valid effect""#,
        )
        .unwrap();
        fs::write(
            b.join("effects/hero.effects.darkest"),
            r#"effect: .name "typo""#,
        )
        .unwrap();
        fs::write(
            c.join("effects/help.effects.darkest"),
            r#"effect: .name "real""#,
        )
        .unwrap();
        let (items, _) = catalog::scan(&loc);
        let run = || inspect(&loc, &items, &["l:hero".into()], &Value::Null, None);
        let issues = run();
        assert_eq!(issues.len(), 2, "{issues:?}");
        assert!(issues
            .iter()
            .any(|i| i["source"] == "Helper" && i["count"] == 1));
        assert!(issues
            .iter()
            .any(|i| i["kind"] == "undefined" && i["detail"] == "effect:typo"));
        fs::write(a.join("effects/hero.effects.darkest"), [0xff, 0, 0xff]).unwrap();
        let failed = run();
        assert!(failed
            .iter()
            .any(|i| i["kind"] == "partial" && i["owner"] == "l:hero"));
        assert!(failed
            .iter()
            .all(|i| i["kind"] == "partial" || i["kind"] == "unverified"));
        fs::write(
            a.join("effects/hero.effects.darkest"),
            "effect: .name \"Valid Effect \"\neffect: .name \"REAL\"",
        )
        .unwrap();
        let spelling = run();
        assert_eq!(
            spelling.iter().filter(|i| i["kind"] == "spelling").count(),
            2
        );
        assert!(!spelling.iter().any(|i| i["kind"] == "dependency"));
    }
    #[test]
    #[ignore = "requires a staged game copy and dms-order profile in DMS_CHECK_FIXTURE"]
    fn staged_loadout() {
        let root = PathBuf::from(std::env::var_os("DMS_CHECK_FIXTURE").unwrap());
        let loc = Locations {
            game: root.join("game"),
            workshop: std::env::var_os("DMS_CHECK_WORKSHOP")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("workshop")),
            official: root.join("official"),
            ..Default::default()
        };
        let (items, notes) = catalog::scan(&loc);
        assert!(notes.is_empty(), "{notes:?}");
        let profile = catalog::json_file(&root.join("profile.json")).unwrap();
        let ids: Vec<String> = serde_json::from_value(profile["ids"].clone()).unwrap();
        let selected: Vec<_> = ids
            .iter()
            .filter(|id| items.contains_key(*id))
            .cloned()
            .collect();
        assert_eq!(
            selected.iter().filter(|id| id.starts_with("l:")).count(),
            ids.iter().filter(|id| id.starts_with("l:")).count()
        );
        let dlc: Vec<_> = campaign::installed(&loc.game)
            .into_iter()
            .filter(|name| *name != "arena_mp")
            .collect();
        let issues = inspect(&loc, &items, &selected, &json!({"rules":{"dlc":dlc}}), None);
        let options = build_options(&items, &selected).unwrap();
        println!("CHECKS={}", json!(issues));
        println!("OPTIONS={options}");
        assert!(!issues.iter().any(|i| i["block"] == true));
    }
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
            "heroes/test/test.info.darkest 1\n../../untrusted 123\nshared/trait/example/ 0\n",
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
        assert_eq!(issues.iter().filter(|i| i["kind"] == "size").count(), 2);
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
