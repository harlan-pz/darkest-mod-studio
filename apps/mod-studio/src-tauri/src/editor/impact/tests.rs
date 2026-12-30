use super::*;

fn source(dir: &Path, name: &str, files: &[(&str, &str)]) -> (String, catalog::Entry) {
    let root = dir.join(name);
    for (file, data) in files {
        let p = root.join(file);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }
    (
        name.into(),
        catalog::Entry {
            root,
            files: files.iter().map(|(s, _)| s.to_string()).collect(),
            ..Default::default()
        },
    )
}

#[test]
fn compares_actual_fields_and_keeps_priority() {
    let tmp = std::env::temp_dir().join(format!("studio-compare-{}", saves::now()));
    let a=source(&tmp,"other",&[
        ("heroes/test/test.info.darkest","combat_skill: .id \"sun\" .level 0 .atk 50% .crit 5%\ncombat_skill: .id \"sun\" .level 1 .atk 80%"),
        ("localization/a.xml",r#"<language id="english"><entry id="combat_skill_name_test_sun"><![CDATA[Sunrise]]></entry></language>"#),
        ("inventory/x.darkest","inventory_system_config: .type \"raid\" .max_slots 20"),
        ("shared/hero/hero.layout.darkest","hero_trinket_grid_layout:\n .number_of_columns 5\n .offset 60 60"),
        ("shared/rules.json",r#"{"quirks_max_positive":7}"#),
        ("audio/bank.bank","same"),("dme/script.lua","hello")]);
    let b=source(&tmp,"new",&[
        ("heroes/test/test.info.darkest","combat_skill: .id \"sun\" .level 1 .atk 80%\ncombat_skill: .id \"sun\" .level 0 .atk 78% .crit 5%"),
        ("inventory/X.darkest","inventory_system_config: .type \"raid\" .max_slots 17"),
        ("shared/hero/hero.layout.darkest","hero_trinket_grid_layout:\n .number_of_columns 8\n .offset 60 60"),
        ("shared/rules.json",r#"{"quirks_max_positive":4}"#),
        ("audio/bank.bank","same"),("dme/script.lua","world")]);
    let sources = vec![a, b];
    let r = analyze(&tmp, &sources, true);
    assert_eq!(r.items.len(), 5);
    assert!(r.items[0].identical);
    assert_eq!(r.items[1].total, 1);
    assert_eq!(
        r.items[1].changes[0].values,
        [Some("50%".into()), Some("78%".into())]
    );
    assert_eq!(r.names["combat_skill_name_test_sun"], "Sunrise");
    assert_eq!(r.items[2].changes[0].key.id, "raid");
    assert_eq!(r.items[3].changes[0].field, "number_of_columns");
    assert_eq!(r.items[4].changes[0].field, "quirks_max_positive");
    assert!(preview::sprite(&tmp, &sources, "..", "a", "idle").is_err());
    assert!(preview::sprite(&tmp, &sources, "test", "a", "../b").is_err());
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn different_names_collide_by_definition_and_language() {
    let tmp = std::env::temp_dir().join(format!("studio-records-{}", saves::now()));
    let a = source(
        &tmp,
        "a",
        &[
            (
                "trinkets/sun.entries.trinkets.json",
                r#"{"entries":[{"id":"ring","price":60}]}"#,
            ),
            (
                "localization/c.xml",
                r#"<language id="english"><entry id="name">first</entry></language>"#,
            ),
            ("unknown/foo.bin", "aaa"),
        ],
    );
    let b = source(
        &tmp,
        "b",
        &[
            (
                "trinkets/moon.entries.trinkets.json",
                r#"{"entries":[{"id":"ring","price":50}]}"#,
            ),
            (
                "localization/d.xml",
                r#"<language id="english"><entry id="name">second</entry></language>"#,
            ),
            ("unknown/foo.bin", "bbb"),
        ],
    );
    fs::remove_file(b.1.root.join("unknown/foo.bin")).unwrap();
    let mut sources = vec![b, a];
    let r = analyze(&tmp, &sources, true);
    assert_eq!(r.items.len(), 3);
    assert_eq!(r.items[0].unreadable, ["b"]);
    assert!(r.items[1].definition && r.items[2].definition);
    assert_eq!(r.items[1].changes[0].values[0].as_deref(), Some("second"));
    assert_eq!(r.items[2].changes[0].values[0].as_deref(), Some("50"));
    sources.reverse();
    let zh = analyze(&tmp, &sources, false);
    assert_eq!(zh.items.len(), 2);
    assert_eq!(zh.items[1].ids, ["a", "b"]);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn namespaced_scripts_and_nested_loot() {
    let tmp = std::env::temp_dir().join(format!("studio-loot-{}", saves::now()));
    let a = source(
        &tmp,
        "first",
        &[
            (
                "loot/foo.loot.json",
                r#"{"loot_tables":[{"id":"example","difficulty":1,"entries":[{"chances":40}]}]}"#,
            ),
            ("dme/manifest.json", r#"{"id":"addon"}"#),
            ("dme/main.lua", "one"),
        ],
    );
    let b = source(
        &tmp,
        "second",
        &[
            (
                "loot/bar.loot.json",
                r#"{"loot_tables":[{"id":"example","difficulty":1,"entries":[{"chances":15}]}]}"#,
            ),
            ("dme/manifest.json", r#"{"id":"addon"}"#),
            ("dme/main.lua", "two"),
        ],
    );
    let r = analyze(&tmp, &vec![a, b], false);
    assert_eq!(r.items.len(), 2);
    assert_eq!(r.items[0].changes[0].key.id, "addon");
    assert_eq!(r.items[1].changes[0].field, "entries[1].chances");
    assert_eq!(r.items[1].changes[0].values[0].as_deref(), Some("40"));
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
#[ignore = "requires local game and installed mods"]
fn local_impacts() {
    let loc = catalog::locations().unwrap();
    let (all, _) = catalog::scan(&loc);
    let sources: Sources = all.into_iter().collect();
    let start = std::time::Instant::now();
    let r = analyze(&loc.game, &sources, false);
    println!(
        "{} mods / {} groups / {} identical / {} skipped / {} bytes / {:?}",
        sources.len(),
        r.items.len(),
        r.items.iter().filter(|i| i.identical).count(),
        r.skipped,
        serde_json::to_vec(&r).unwrap().len(),
        start.elapsed()
    );
    for item in &r.items {
        if item.changes.iter().any(|c| {
            matches!(
                c.field.as_str(),
                "max_slots" | "targfx" | "number_of_columns"
            )
        }) {
            println!(
                "{} {}",
                item.paths[0],
                serde_json::to_string(&item.changes[0]).unwrap()
            );
        }
    }
    let mut checked = 0;
    for item in &r.items {
        let path = &item.paths[0];
        if !path.starts_with("heroes/") || !path.ends_with(".sprite.idle.png") {
            continue;
        }
        let parts: Vec<_> = path.split('/').collect();
        let Some(skin) = parts[2].strip_prefix(&format!("{}_", parts[1])) else {
            continue;
        };
        for id in &item.ids {
            let mut order = sources.clone();
            order.sort_by_key(|(k, _)| k != id);
            let preview = preview::sprite(&loc.game, &order, parts[1], skin, "idle").unwrap();
            if preview["sheet"]["image"].is_string() {
                checked += 1
            }
        }
        break;
    }
    println!("{checked} sprite previews decoded");
}

#[test]
#[ignore = "Optional local data for the desktop sorting smoke test"]
fn sorting_fixture() {
    let Some(dir) = std::env::var_os("DMS_SORT_FIXTURE") else {
        return;
    };
    let loc = catalog::locations().unwrap();
    let (all, _) = catalog::scan(&loc);
    let ids = [
        "s:3219206082",
        "s:3265025229",
        "s:1419394405",
        "s:1513366009",
        "s:840387268",
        "s:884767042",
        "l:ZIMIkKUxiu",
        "s:2469408896",
        "l:RandomTrinkets",
    ];
    let sources: Sources = ids.iter().map(|k| ((*k).into(), all[*k].clone())).collect();
    let report = analyze(&loc.game, &sources, false);
    assert!(report
        .items
        .iter()
        .any(|x| x.changes.iter().any(|c| c.field == "max_slots")));
    let data =
        json!({"report":report,"items":sources.iter().map(|x|&x.1.record).collect::<Vec<_>>()});
    fs::write(
        PathBuf::from(dir).join("sort-fixture.json"),
        serde_json::to_vec(&data).unwrap(),
    )
    .unwrap()
}
