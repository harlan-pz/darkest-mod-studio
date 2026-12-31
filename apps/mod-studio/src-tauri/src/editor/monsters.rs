//! Read monster definitions, encounter tables and standalone sprite poses.
use super::*;
use quirks::{text, Language};
use trinkets::Images;
use walkdir::WalkDir;
mod skills;

fn files(root: &Path, folder: &str, suffix: &str) -> Vec<PathBuf> {
    let dir = root.join(folder);
    if saves::plain(&dir).is_err() {
        return vec![];
    }
    WalkDir::new(dir)
        .max_depth(3)
        .sort_by_file_name()
        .into_iter()
        .flatten()
        .filter(|e| {
            e.file_type().is_file()
                && e.file_name().to_string_lossy().ends_with(suffix)
                && e.metadata().is_ok_and(|m| m.len() <= 4_000_000)
        })
        .map(|e| e.into_path())
        .collect()
}
// A quoted ID is a single reference, even when it contains spaces. The
// shipped files also contain adjacent keys ("id".target) and bare flags.
pub(crate) fn fields(s: &str) -> Value {
    let mut row = json!({});
    let mut rest = s.trim();
    let mut key = "";
    let mut values = Vec::new();
    loop {
        rest = rest.trim_start();
        let end = rest.is_empty() || rest.starts_with("//");
        let next = rest
            .strip_prefix('.')
            .map(str::trim_start)
            .filter(|s| s.as_bytes().first().is_some_and(u8::is_ascii_alphabetic));
        if end || next.is_some() {
            if !key.is_empty() {
                row[key] = if matches!(key, "effect" | "buff_ids") {
                    json!(values)
                } else {
                    json!(values.join(" "))
                };
                values.clear();
            }
            let Some(field) = next else { break };
            let len = field
                .find(|c: char| c.is_whitespace() || c == '"' || c == '“')
                .unwrap_or(field.len());
            key = &field[..len];
            rest = &field[len..];
        } else if rest.starts_with(['"', '“']) {
            let (q, end_quote) = if let Some(q) = rest.strip_prefix('“') {
                (q, '”')
            } else {
                (&rest[1..], '"')
            };
            let Some((id, tail)) = q.split_once(end_quote) else {
                break;
            };
            if !id.is_empty() {
                values.push(id);
            }
            rest = tail;
        } else {
            let len = rest
                .char_indices()
                .find(|(i, c)| {
                    c.is_whitespace()
                        || (*i > 0
                            && *c == '.'
                            && rest
                                .as_bytes()
                                .get(*i + 1)
                                .is_some_and(u8::is_ascii_alphabetic))
                })
                .map_or(rest.len(), |p| p.0);
            values.push(&rest[..len]);
            rest = &rest[len..];
        }
    }
    row
}
fn encounters(root: &Path, out: &mut BTreeMap<String, BTreeSet<String>>) {
    for p in files(root, "dungeons", ".mash.darkest") {
        // The shipped even-tier placeholder tables duplicate unrelated Ruins encounters.
        let file = p.file_name().unwrap_or_default().to_string_lossy();
        if (file.starts_with("town.") && file != "town.6.mash.darkest")
            || ["cove", "weald", "warrens", "crypts"].iter().any(|area| {
                file == format!("{area}.2.mash.darkest") || file == format!("{area}.4.mash.darkest")
            })
        {
            continue;
        }
        let Some(area) = p
            .parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
        else {
            continue;
        };
        let Ok(s) = fs::read_to_string(&p) else {
            continue;
        };
        for line in s.lines().filter(|l| !l.trim_start().starts_with("//")) {
            let Some((_, tail)) = line.split_once(".types") else {
                continue;
            };
            for id in tail
                .split_whitespace()
                .take_while(|s| !s.starts_with('.') && !s.starts_with("//"))
            {
                out.entry(id.trim_matches('"').to_owned())
                    .or_default()
                    .insert(area.to_owned());
            }
        }
    }
}
fn definition(s: &str, family: &str) -> Option<Value> {
    let mut row = json!({"types":[],"skills":[],"loot":[],"stats":{},"tags":[]});
    for line in s.trim_start_matches('\u{feff}').lines() {
        let Some((kind, raw)) = line.trim().split_once(':') else {
            continue;
        };
        let v = fields(raw);
        match kind.trim() {
            "stats" => row["stats"] = v,
            "display" => row["size"] = v["size"].clone(),
            "enemy_type" | "tag" if v["id"].is_string() => row[if kind.trim() == "tag" {
                "tags"
            } else {
                "types"
            }]
            .as_array_mut()?
            .push(v["id"].clone()),
            "skill" if v["id"].is_string() => row["skills"].as_array_mut()?.push(v),
            "loot" if v["code"].as_str().is_some_and(|s| !s.is_empty()) => {
                row["loot"].as_array_mut()?.push(v)
            }
            "initiative" => row["turns"] = v["number_of_turns_per_round"].clone(),
            "monster_brain" => row["brain"] = v["id"].clone(),
            "life_link" => row["link"] = v["base_class"].clone(),
            _ => (),
        }
    }
    row["stats"]["hp"].as_str()?;
    // Some boss encounters use the same tag for scenery and summons. The
    // Heart and several Darkest Dungeon encounters have no tag at all.
    let support = matches!(
        family,
        "brigand_fuseman"
            | "brigand_barrel"
            | "cauldron_empty"
            | "cauldron_full"
            | "drowned_anchor"
            | "drowned_anchored"
            | "nest"
            | "pew_large"
            | "pew_medium"
            | "pew_small"
            | "shambler_tentacle"
            | "swine_piglet"
            | "body_average"
            | "body_bloated"
            | "body_emaciated"
            | "bulrush"
            | "cattail"
            | "curtain"
            | "pyre_empty"
            | "pyre_full"
            | "statue_hand"
            | "statue_shield"
            | "com_bulrush"
            | "com_cattail"
            | "ancestor_perfect"
            | "ancestor_flawed"
            | "ancestor_nebula"
            | "collector_battle"
            | "collector_protect"
            | "collector_shaman"
    );
    let boss = support
        || quirks::list(&row["tags"]).contains(&"boss")
        || family.starts_with("ancestor_")
        || matches!(family, "cyst" | "templar_melee_mb" | "templar_ranged_mb");
    row["boss"] = json!(boss);
    row["support"] = json!(support);
    Some(row)
}
fn pose(root: &Path, dir: &Path) -> Option<PathBuf> {
    let folder = dir
        .join("anim")
        .strip_prefix(root)
        .ok()?
        .to_str()?
        .to_owned();
    quirks::files(root, &folder)
        .into_iter()
        .filter(|(n, _)| n.ends_with(".png") && !n.ends_with(".combat.png"))
        .min_by_key(|(n, _)| {
            if n.ends_with(".defend.png") {
                0
            } else if n.contains(".attack") {
                1
            } else {
                2
            }
        })
        .map(|(_, p)| p)
}
// Spine packs a full pose, shadows and effects in the same PNG. Select
// the main region and preserve its orientation and unrotated dimensions.
fn region(path: &Path) -> Option<Value> {
    let atlas = path.with_extension("atlas");
    saves::plain(&atlas).ok()?;
    if fs::metadata(&atlas).ok()?.len() > 1_000_000 {
        return None;
    }
    let raw = fs::read_to_string(atlas).ok()?;
    let lines = raw.lines().map(str::trim).collect::<Vec<_>>();
    let pair = |s: &str, prefix: &str| -> Option<(u32, u32)> {
        let (a, b) = s.strip_prefix(prefix)?.split_once(',')?;
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    };
    lines
        .windows(4)
        .filter_map(|w| {
            let rotate = w[1].strip_prefix("rotate:")?.trim() == "true";
            let (x, y) = pair(w[2], "xy:")?;
            let (width, height) = pair(w[3], "size:")?;
            if width == 0 || height == 0 || width > 8192 || height > 8192 || x > 16384 || y > 16384
            {
                return None;
            }
            let score = match w[0] {
                "defend" | "defend_human" | "defend_land" | "pyre" => 2,
                "shadow" => 0,
                _ => 1,
            };
            Some((
                (score, width * height),
                json!({"x":x,"y":y,"w":width,"h":height,"rotate":rotate}),
            ))
        })
        .max_by_key(|v| v.0)
        .map(|v| v.1)
}
fn index(game: &Path, mods: Vec<(PathBuf, String)>, english: bool) -> (Vec<Value>, Images) {
    let lang = if english {
        Language::English
    } else {
        Language::Chinese
    };
    let mut rows = Vec::new();
    let mut images = Images::new();
    let mut crops = BTreeMap::new();
    let mut base_names = BTreeMap::<u32, String>::new();
    let mut base_areas = BTreeMap::new();
    let mut base_poses = BTreeMap::new();
    let mut official_skills = skills::Library::default();
    let official = trinkets::official(game);
    let mut groups = vec![official];
    groups.extend(mods.into_iter().map(|m| vec![m]));
    for (n, roots) in groups.iter().enumerate() {
        let start = rows.len();
        let mut wanted = BTreeSet::new();
        let mut areas = BTreeMap::new();
        for (root, source) in roots {
            let paths = files(root, "monsters", ".info.darkest");
            if n == 0 || !paths.is_empty() {
                encounters(root, &mut areas)
            }
            for p in paths {
                let Some(id) = p
                    .file_name()
                    .and_then(|v| v.to_str())
                    .and_then(|v| v.strip_suffix(".info.darkest"))
                else {
                    continue;
                };
                let Some(dir) = p.parent().and_then(Path::parent) else {
                    continue;
                };
                let Some(family) = dir.file_name().and_then(|v| v.to_str()) else {
                    continue;
                };
                if matches!(family, "corpse" | "corpse_large") {
                    continue;
                }
                let Some(mut row) = fs::read_to_string(&p)
                    .ok()
                    .and_then(|s| definition(&s, family))
                else {
                    continue;
                };
                let key = format!("{source}/{family}");
                if !images.contains_key(&key) {
                    if let Some(pair) = pose(root, dir)
                        .map(|p| (root.clone(), p))
                        .or_else(|| base_poses.get(family).cloned())
                    {
                        if n == 0 {
                            base_poses.insert(family.to_owned(), pair.clone());
                        }
                        if let Some(rect) = region(&pair.1) {
                            crops.insert(key.clone(), rect);
                        }
                        images.insert(key.clone(), pair);
                    }
                }
                wanted.insert(key_id(&format!("str_monstername_{id}")));
                for skill in row["skills"].as_array().unwrap() {
                    wanted.insert(key_id(&format!(
                        "str_monster_skill_{}",
                        skill["id"].as_str().unwrap()
                    )));
                }
                row["key"] = json!(key);
                row["id"] = json!(id);
                row["family"] = json!(family);
                row["source"] = json!(source);
                row["modded"] = json!(n != 0);
                row["icon"] = json!(images.contains_key(&key));
                row["crop"] = json!(crops.get(&key));
                rows.push(row);
            }
        }
        if rows.len() == start {
            continue;
        }
        let library = skills::Library::load(roots, &rows[start..], &official_skills, &mut wanted);
        let mut names = text::read(roots, &wanted, lang);
        for k in wanted {
            if let Some(value) = base_names.get(&k) {
                names.entry(k).or_insert_with(|| value.clone());
            }
        }
        let label = |prefix: &str, id: &str| {
            let k = key_id(&format!("{prefix}{id}"));
            json!(names
                .get(&k)
                .or_else(|| base_names.get(&k))
                .map(String::as_str)
                .unwrap_or(id))
        };
        for row in &mut rows[start..] {
            let id = row["id"].as_str().unwrap();
            let name = label("str_monstername_", id);
            let mut regions = base_areas.get(id).cloned().unwrap_or_else(BTreeSet::new);
            if let Some(a) = areas.get(id) {
                regions.extend(a.iter().cloned())
            }
            if regions.is_empty() {
                let family = row["family"].as_str().unwrap();
                if family.starts_with("ancestor_") {
                    regions.insert("darkestdungeon".into());
                }
                if matches!(
                    family,
                    "galaxy" | "spire" | "com_crocodile" | "com_cattail" | "com_bulrush" | "miller"
                ) {
                    regions.insert("farm".into());
                }
            }
            row["areas"] = json!(regions);
            row["name"] = name;
            for skill in row["skills"].as_array_mut().unwrap() {
                skill["name"] = label("str_monster_skill_", skill["id"].as_str().unwrap());
                skill["details"] = library.describe(skill, &names, lang);
            }
        }
        if n == 0 {
            official_skills = library;
            base_names = names;
            base_areas = areas;
        }
    }
    (rows, images)
}
#[tauri::command]
pub(crate) async fn monsters(english: bool, state: State<'_, Data>) -> Reply {
    let mods = state
        .items
        .lock()
        .map_err(err)?
        .iter()
        .map(|(k, e)| (e.root.clone(), k.clone()))
        .collect();
    let (data, images) = tauri::async_runtime::spawn_blocking(move || -> Result<_, String> {
        Ok(index(&catalog::locations()?.game, mods, english))
    })
    .await
    .map_err(err)??;
    *state.monster_images.lock().map_err(err)? = images;
    Ok(Value::Array(data))
}
#[tauri::command]
pub(crate) async fn monster_icons(keys: Vec<String>, state: State<'_, Data>) -> Reply {
    trinkets::icons(keys, &state.monster_images).await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monster_fields() {
        let v=definition("stats: .hp 3 .prot .25\nskill: .id \"test\" .atk 93.5% .effect \"Stress 2\" \"Burn\" .target ~12 // ignore\ntag: .id \"boss\"","nest").unwrap();
        assert_eq!(v["skills"][0]["effect"], json!(["Stress 2", "Burn"]));
        assert_eq!(v["skills"][0]["target"], "~12");
        assert_eq!(v["stats"]["prot"], ".25");
        assert_eq!(v["support"], true);
        assert_eq!(
            definition("stats: .hp 10", "ancestor_heart").unwrap()["boss"],
            true
        );
    }
    #[test]
    #[ignore = "requires a local game installation"]
    fn local_monsters() {
        let l = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&l);
        for english in [false, true] {
            let (rows, pics) = index(
                &l.game,
                items
                    .iter()
                    .map(|(id, e)| (e.root.clone(), id.clone()))
                    .collect(),
                english,
            );
            let official: Vec<_> = rows.iter().filter(|v| v["modded"] == false).collect();
            let refs = official
                .iter()
                .flat_map(|r| r["skills"].as_array().unwrap())
                .flat_map(|s| s["details"].as_array().unwrap())
                .collect::<Vec<_>>();
            println!(
                "{} effects; unresolved {:?}",
                refs.len(),
                refs.iter()
                    .filter(|e| e["unknown"] == true)
                    .map(|e| &e["id"])
                    .collect::<Vec<_>>()
            );
            assert!(refs.iter().all(|e| e["unknown"] == false));
            assert!(refs.len() > 1400);
            let charm = refs.iter().find(|e| e["id"] == "siren_control 1").unwrap();
            assert_eq!(charm["chance"], "70%");
            assert_eq!(
                charm["text"],
                if english {
                    "Charm and control 2 rounds"
                } else {
                    "魅惑并控制 2 回合"
                }
            );
            println!(
                "{} official / {} total / {} images",
                official.len(),
                rows.len(),
                pics.len()
            );
            println!(
                "Missing {:?}",
                official
                    .iter()
                    .filter(|v| v["id"] == v["name"] || v["icon"] != true)
                    .map(|v| &v["id"])
                    .collect::<Vec<_>>()
            );
            let necro = official
                .iter()
                .find(|v| v["id"] == "necromancer_A")
                .unwrap();
            assert_ne!(necro["name"], necro["id"]);
            assert_ne!(necro["skills"][0]["name"], necro["skills"][0]["id"]);
            assert_eq!(necro["boss"], true);
            assert!(official.len() > 350);
            assert!(pics
                .values()
                .all(|(r, p)| catalog::png(r, p, 2_000_000).is_ok()));
            assert!(official
                .iter()
                .all(|v| v["id"] != v["name"] && v["icon"] == true && v["crop"].is_object()));
        }
    }
}
