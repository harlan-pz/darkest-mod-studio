//! Profile comparisons run off the UI thread. Only fetch previews on demand.
//! Private DME scripts in different mods are not path overrides.
use super::*;
use records::{Change, Fields, Key, Rows};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Read;
pub(crate) mod preview;
mod records;
#[cfg(test)]
mod tests;

type Sources = Vec<(String, catalog::Entry)>;

fn selected(ids: Vec<String>, state: &Data) -> Result<Sources, String> {
    let items = state.items.lock().map_err(err)?;
    let mut seen = BTreeSet::new();
    Ok(ids
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .filter_map(|id| items.get(&id).map(|e| (id, e.clone())))
        .collect())
}
fn checked(root: &Path, path: &Path, limit: u64) -> Option<fs::File> {
    let p = path.canonicalize().ok()?;
    if !p.starts_with(root.canonicalize().ok()?) {
        return None;
    }
    let file = fs::File::open(p).ok()?;
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.len() <= limit).then_some(file)
}
fn read(root: &Path, path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut v = vec![];
    checked(root, path, limit)?
        .take(limit + 1)
        .read_to_end(&mut v)
        .ok()?;
    (v.len() <= limit as usize).then_some(v)
}
fn fingerprint(root: &Path, path: &Path) -> Option<[u8; 32]> {
    let mut file = checked(root, path, 512_000_000)?;
    let mut hash = Sha256::new();
    std::io::copy(&mut file, &mut hash).ok()?;
    Some(hash.finalize().into())
}

#[derive(Serialize, Default)]
struct Item {
    // One path per provider; cross-file definitions may have different paths.
    ids: Vec<String>,
    paths: Vec<String>,
    identical: bool,
    // Equivalence classes when three or more providers share a path.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    variants: Vec<usize>,
    unreadable: Vec<String>,
    definition: bool,
    changes: Vec<Change>,
    total: usize,
}
#[derive(Default, Serialize)]
struct Report {
    items: Vec<Item>,
    names: BTreeMap<String, String>,
    skins: BTreeMap<String, BTreeSet<String>>,
    icons: BTreeMap<String, BTreeMap<String, String>>,
    skipped: usize,
}
struct Def {
    index: usize,
    path: String,
    values: Fields,
}
fn analyze(game: &Path, sources: &Sources, english: bool) -> Report {
    let lang = if english { "english" } else { "schinese" };
    let mut report = Report::default();
    let mut files: BTreeMap<String, Vec<(usize, &str)>> = BTreeMap::new();
    let mut extensions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (i, (_, entry)) in sources.iter().enumerate() {
        for file in &entry.files {
            let path = file.to_lowercase();
            if path == "dme/manifest.json" {
                if let Some(id) = read(&entry.root, &entry.root.join(file), 8192)
                    .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                    .and_then(|v| v["id"].as_str().filter(|s| !s.is_empty()).map(String::from))
                {
                    extensions.entry(id).or_default().push(sources[i].0.clone());
                }
            }
            if path.starts_with("dme/") {
                continue;
            }
            files.entry(path).or_default().push((i, file));
        }
    }
    for (id, ids) in extensions {
        if ids.len() > 1 {
            report.items.push(Item {
                paths: vec!["dme/manifest.json".into(); ids.len()],
                changes: vec![Change {
                    key: Key {
                        kind: "dme".into(),
                        id: id.clone(),
                        ..Default::default()
                    },
                    field: "id".into(),
                    values: vec![Some(id); ids.len()],
                }],
                total: 1,
                definition: true,
                ids,
                ..Default::default()
            });
        }
    }
    for (path, versions) in &files {
        let parts: Vec<_> = path.split('/').collect();
        if let ["heroes", hero, folder, "anim", filename] = parts.as_slice() {
            if filename.ends_with(".sprite.idle.png") || filename.ends_with(".sprite.combat.png") {
                if let Some(skin) = folder.strip_prefix(&format!("{hero}_")) {
                    report
                        .skins
                        .entry(hero.to_string())
                        .or_default()
                        .insert(skin.to_string());
                }
            }
        }
        if path.starts_with("heroes/")
            && path.ends_with(".png")
            && (path.contains(".ability.") || path.contains("/icons_equip/"))
        {
            report
                .icons
                .entry(parts[1].into())
                .or_default()
                .insert(path.clone(), sources[versions[0].0].0.clone());
        }
    }
    let mut defs: BTreeMap<Key, Vec<Def>> = BTreeMap::new();
    let mut budget = 192_000_000u64;
    let mut remaining = 12_000usize;
    let mut wanted = BTreeSet::new();
    for (path, versions) in files {
        let compare = versions.len() > 1;
        let global = records::domain(&path, lang);
        if !compare && !global {
            continue;
        }
        let parse = global || path.ends_with(".json") || path.ends_with(".darkest");
        let mut docs = Vec::new();
        let mut hashes = vec![];
        let mut item = Item::default();
        for &(index, file) in &versions {
            let (id, entry) = &sources[index];
            let full = entry.root.join(file);
            let data = if parse {
                read(&entry.root, &full, budget.min(12_000_000))
            } else {
                None
            };
            if parse && data.is_none() {
                report.skipped += 1
            }
            if compare {
                let hash = data
                    .as_ref()
                    .map(|b| <[u8; 32]>::from(Sha256::digest(b)))
                    .or_else(|| fingerprint(&entry.root, &full));
                if hash.is_none() {
                    item.unreadable.push(id.clone())
                }
                hashes.push(hash);
                item.ids.push(id.clone());
                item.paths.push(path.clone());
            }
            if let Some(bytes) = data {
                budget = budget.saturating_sub(bytes.len() as u64);
                let rows = records::parse(&path, &bytes, lang);
                // Only compare IDs across the highest-priority copy of each path.
                if global && index == versions[0].0 {
                    for (key, row) in &rows {
                        if records::global(key) {
                            defs.entry(key.clone()).or_default().push(Def {
                                index,
                                path: path.clone(),
                                values: row.clone(),
                            });
                        }
                    }
                }
                docs.push(rows);
            } else {
                docs.push(Rows::new());
            }
        }
        if !compare {
            continue;
        }
        item.identical = item.unreadable.is_empty() && hashes.windows(2).all(|w| w[0] == w[1]);
        if hashes.len() > 2 && !item.identical {
            let mut seen = BTreeMap::new();
            item.variants = hashes
                .iter()
                .enumerate()
                .map(|(i, hash)| *seen.entry(hash).or_insert(i))
                .collect();
        }
        if !item.identical && docs.iter().all(|d| !d.is_empty()) {
            let keys: BTreeSet<_> = docs.iter().flat_map(|doc| doc.keys()).collect();
            let max = remaining.min(180);
            for key in keys {
                let fields = docs.iter().map(|d| d.get(key)).collect::<Vec<_>>();
                item.total += records::changes(key, &fields, &mut item.changes, max);
            }
            remaining -= item.changes.len();
        }
        if !item.identical {
            let mut parts = path.split('/');
            let family = parts.next().unwrap_or("");
            let entity = parts.next().unwrap_or("");
            if family == "heroes" {
                wanted.insert(format!("hero_class_name_{entity}"));
            }
            if family == "monsters" {
                wanted.insert(format!("str_monstername_{entity}"));
            }
            wanted.extend(
                item.changes
                    .iter()
                    .filter_map(|c| records::label(&c.key, entity)),
            );
        }
        report.items.push(item);
    }
    // Different filenames defining the same ID are a risk, not evidence of
    // which record wins. Keep their paths and compare the actual values.
    let mut groups: BTreeMap<Vec<(usize, String)>, Item> = BTreeMap::new();
    for (key, mut values) in defs {
        if values.len() < 2 {
            continue;
        }
        values.sort_by_key(|v| v.index);
        if values.first().unwrap().index == values.last().unwrap().index {
            continue;
        }
        if values.windows(2).all(|v| v[0].values == v[1].values) {
            continue;
        }
        let group = values
            .iter()
            .map(|v| (v.index, v.path.clone()))
            .collect::<Vec<_>>();
        let item = groups.entry(group).or_insert_with(|| Item {
            definition: true,
            ids: values.iter().map(|v| sources[v.index].0.clone()).collect(),
            paths: values.iter().map(|v| v.path.clone()).collect(),
            ..Default::default()
        });
        let fields = values.iter().map(|v| Some(&v.values)).collect::<Vec<_>>();
        let old = item.changes.len();
        item.total += records::changes(&key, &fields, &mut item.changes, 180.min(remaining + old));
        remaining -= item.changes.len() - old;
        if let Some(label) = records::label(&key, "") {
            wanted.insert(label);
        }
    }
    report.items.extend(groups.into_values());
    if !wanted.is_empty() {
        let mut roots = sources
            .iter()
            .map(|(id, e)| (e.root.clone(), id.clone()))
            .collect::<Vec<_>>();
        roots.extend(trinkets::official(game));
        let names = quirks::text::read(
            &roots,
            &wanted.iter().map(|v| key_id(v)).collect(),
            if english {
                quirks::Language::English
            } else {
                quirks::Language::Chinese
            },
        );
        for k in wanted {
            if let Some(v) = names.get(&key_id(&k)) {
                report.names.insert(k, v.clone());
            }
        }
    }
    report
}

#[tauri::command]
pub(crate) async fn impact_report(
    ids: Vec<String>,
    english: bool,
    state: State<'_, Data>,
) -> Reply {
    let sources = selected(ids, &state)?;
    tauri::async_runtime::spawn_blocking(move || {
        let game = catalog::locations()?.game;
        serde_json::to_value(analyze(&game, &sources, english)).map_err(err)
    })
    .await
    .map_err(err)?
}
