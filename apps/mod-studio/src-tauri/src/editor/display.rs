//! Read-only roster metadata. Never serialize these derived fields back into a save.
use super::*;

fn thresholds(root: &Path, radiant: bool) -> Option<Vec<u32>> {
    let path = "campaign/roster/roster.variables.json";
    let data = if radiant {
        catalog::json_file(&root.join("modes/radiant").join(path))
    } else {
        None
    }
    .or_else(|| catalog::json_file(&root.join(path)))?;
    let levels: Vec<u32> = serde_json::from_value(data["resolve_level_thresholds"].clone()).ok()?;
    (levels.first() == Some(&0) && levels.windows(2).all(|v| v[0] < v[1])).then_some(levels)
}

fn portrait(roots: &[PathBuf], class: &str, skin: u64) -> Option<String> {
    if class.is_empty()
        || class.len() > 128
        || class.contains(['/', '\\', ':'])
        || matches!(class, "." | "..")
    {
        return None;
    }
    let variant = if skin < 26 {
        (b'A' + skin as u8) as char
    } else {
        'A'
    };
    for suffix in [variant, 'A'] {
        let rel = format!("heroes/{class}/{class}_{suffix}/{class}_portrait_roster.png");
        for root in roots {
            let path = root.join(&rel);
            if path.is_file() {
                if let Ok(data) = catalog::png(root, &path, 512_000) {
                    return Some(data);
                }
            }
        }
        if variant == 'A' {
            break;
        }
    }
    None
}

pub(super) fn enrich(game: &Path, items: &Catalog, meta: &Value, view: &mut Value) {
    let mut roots: Vec<_> = meta["mods"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            items
                .values()
                .find(|e| &e.launch == m)
                .map(|e| e.root.clone())
        })
        .collect();
    let radiant = meta["mode"] == "radiant";
    let levels = roots
        .iter()
        .find_map(|root| thresholds(root, radiant))
        .or_else(|| thresholds(game, radiant))
        .unwrap_or_else(|| {
            if radiant {
                vec![0, 2, 7, 13, 21, 29, 40]
            } else {
                vec![0, 2, 8, 14, 24, 36, 48]
            }
        });
    view["thresholds"] = json!(levels);
    roots.extend(
        campaign::dlc_paths(game)
            .filter(|(id, _)| *id != "arena_mp")
            .map(|(_, p)| p),
    );
    roots.push(game.to_owned());
    let mut portraits = BTreeMap::new();
    if let Some(heroes) = view["heroes"].as_object_mut() {
        for hero in heroes.values_mut() {
            let Some(class) = hero["class"].as_str() else {
                continue;
            };
            let skin = hero["skin"].as_u64().unwrap_or(0);
            let key = format!("{class}:{skin}");
            portraits
                .entry(key.clone())
                .or_insert_with(|| portrait(&roots, class, skin));
            hero["portraitKey"] = json!(key);
        }
    }
    view["portraits"] = json!(portraits);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn load_saved_mod_skin_and_resolve_table() {
        let root = std::env::temp_dir().join(format!("dms-portraits-{}", saves::now()));
        let game = root.join("game");
        let addon = root.join("mod");
        for (dir, skin) in [(&game, "A"), (&addon, "D")] {
            let folder = dir.join(format!("heroes/knight/knight_{skin}"));
            fs::create_dir_all(&folder).unwrap();
            fs::write(
                folder.join("knight_portrait_roster.png"),
                [137, 80, 78, 71, skin.as_bytes()[0]],
            )
            .unwrap();
        }
        let path = addon.join("campaign/roster");
        fs::create_dir_all(&path).unwrap();
        fs::write(
            path.join("roster.variables.json"),
            r#"{"resolve_level_thresholds":[0,10,20]}"#,
        )
        .unwrap();
        let entry = catalog::Entry {
            launch: json!({"source":"Steam","name":"17"}),
            root: addon,
            ..Default::default()
        };
        let meta = json!({"mods":[entry.launch],"mode":"radiant"});
        let items = Catalog::from([("s:17".into(), entry)]);
        let mut view =
            json!({"heroes":{"1":{"class":"knight","skin":3},"2":{"class":"knight","skin":1}}});
        enrich(&game, &items, &meta, &mut view);
        assert_eq!(view["thresholds"], json!([0, 10, 20]));
        assert_eq!(
            view["portraits"]["knight:3"],
            "data:image/png;base64,iVBOR0Q="
        );
        assert_eq!(
            view["portraits"]["knight:1"],
            "data:image/png;base64,iVBOR0E="
        );
        enrich(&game, &Catalog::new(), &meta, &mut view);
        assert_eq!(view["thresholds"][2], 7);
        assert_eq!(view["portraits"]["knight:3"], view["portraits"]["knight:1"]);
        fs::remove_dir_all(root).unwrap();
    }
}
