//! Normalize rows by game IDs, never by workshop titles or description text.
use super::*;
use serde::Serialize;

#[derive(Default, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(super) struct Key {
    pub kind: String,
    pub id: String,
    pub level: String,
}
pub(super) type Fields = BTreeMap<String, String>;
pub(super) type Rows = BTreeMap<Key, Fields>;

fn scalar(v: &Value) -> String {
    if let Some(s) = v.as_str() {
        return s.into();
    }
    if let Some(a) = v.as_array() {
        if !a.is_empty() && a.iter().all(Value::is_string) {
            return a
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ");
        }
    }
    v.to_string()
}
fn add(
    rows: &mut Rows,
    counts: &mut BTreeMap<Key, usize>,
    mut key: Key,
    mut fields: Fields,
) -> Key {
    // Repeated records without a unique ID are paired by occurrence within this file.
    let n = counts.entry(key.clone()).or_default();
    *n += 1;
    if *n > 1 {
        key.level = format!("{}#{n}", key.level);
    }
    if fields.is_empty() {
        fields.insert("record".into(), "✓".into());
    }
    rows.insert(key.clone(), fields);
    key
}
// Keep scalar arrays together (e.g. ranges), but expose changes inside nested
// rule blocks and individual loot rolls instead of comparing whole JSON blobs.
fn flatten(fields: &mut Fields, key: String, value: &Value, depth: u8) {
    if depth < 8 {
        match value {
            Value::Object(obj) if !obj.is_empty() => {
                for (k, v) in obj {
                    flatten(fields, format!("{key}.{k}"), v, depth + 1)
                }
                return;
            }
            Value::Array(arr) if arr.iter().any(Value::is_object) => {
                for (i, v) in arr.iter().enumerate() {
                    flatten(fields, format!("{key}[{}]", i + 1), v, depth + 1)
                }
                return;
            }
            _ => {}
        }
    }
    fields.insert(key, scalar(value));
}
fn json_rows(v: Value) -> Rows {
    let mut rows = Rows::new();
    let mut counts = BTreeMap::new();
    let mut general = Fields::new();
    let Some(obj) = v.as_object() else {
        return rows;
    };
    for (k, a) in obj {
        if let Some(arr) = a.as_array().filter(|a| {
            !a.is_empty()
                && a.iter()
                    .all(|o| o.get("id").and_then(Value::as_str).is_some())
        }) {
            for o in arr {
                let mut values = Fields::new();
                for (f, value) in o.as_object().unwrap() {
                    if f != "id" {
                        flatten(&mut values, f.clone(), value, 0);
                    }
                }
                let mut id = o["id"].as_str().unwrap().to_owned();
                if k == "loot_tables" {
                    for key in ["dungeon", "difficulty"] {
                        if let Some(value) = o.get(key) {
                            id.push_str(&format!(" / {}", scalar(value)))
                        }
                    }
                }
                add(
                    &mut rows,
                    &mut counts,
                    Key {
                        kind: k.clone(),
                        id,
                        ..Default::default()
                    },
                    values,
                );
            }
        } else {
            flatten(&mut general, k.clone(), a, 0);
        }
    }
    if !general.is_empty() {
        rows.insert(Key::default(), general);
    }
    rows
}
fn darkest(s: &str) -> Rows {
    let mut rows = Rows::new();
    let mut counts = BTreeMap::new();
    let mut last: Option<Key> = None;
    for line in s.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line.starts_with('.') {
            if let Some(key) = &last {
                let fields = monsters::fields(line);
                if let Some(obj) = fields.as_object() {
                    let row = rows.entry(key.clone()).or_default();
                    row.remove("record");
                    for (k, v) in obj {
                        row.insert(k.clone(), scalar(v));
                    }
                }
            }
            continue;
        }
        let Some((kind, raw)) = line.split_once(':') else {
            continue;
        };
        if kind.is_empty() || kind.contains(char::is_whitespace) {
            continue;
        }
        let obj = monsters::fields(raw);
        let mut values: Fields = obj
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, v)| (k.clone(), scalar(v)))
            .collect();
        let mut id = values
            .remove("id")
            .filter(|v| !v.is_empty())
            .unwrap_or_default();
        if id.is_empty() {
            id = values.remove("name").unwrap_or_default();
        }
        if kind.starts_with("inventory_") {
            if let Some(t) = values.remove("type") {
                id = if id.is_empty() {
                    t
                } else {
                    format!("{t}/{id}")
                };
            }
        }
        let key = Key {
            kind: kind.into(),
            id,
            level: values.remove("level").unwrap_or_default(),
        };
        last = Some(add(&mut rows, &mut counts, key, values));
    }
    rows
}
pub(super) fn language_file(path: &str, lang: &str) -> bool {
    path.starts_with("localization/")
        && (path.ends_with(".xml")
            || path.ends_with(&format!("{lang}.loc"))
            || path.ends_with(&format!("{lang}.loc2")))
}
pub(super) fn parse(path: &str, bytes: &[u8], lang: &str) -> Rows {
    if language_file(path, lang) {
        let ext = path.rsplit('.').next().unwrap_or("");
        return quirks::text::table(bytes, ext, lang)
            .into_iter()
            .map(|(k, v)| {
                (
                    Key {
                        kind: "text".into(),
                        id: format!("#{k:08x}"),
                        ..Default::default()
                    },
                    Fields::from([("text".into(), v)]),
                )
            })
            .collect();
    }
    let bytes = bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes);
    if path.ends_with(".json") {
        return serde_json::from_slice(bytes)
            .map(json_rows)
            .unwrap_or_default();
    }
    if path.ends_with(".darkest") {
        return std::str::from_utf8(bytes).map(darkest).unwrap_or_default();
    }
    Rows::new()
}
pub(super) fn domain(path: &str, lang: &str) -> bool {
    language_file(path, lang)
        || path.ends_with(".entries.trinkets.json")
        || path.ends_with(".buffs.json")
        || path.ends_with("quirk_library.json")
        || path.ends_with(".effects.darkest")
        || path.ends_with(".inventory.items.darkest")
        || path.ends_with(".inventory.system_configs.darkest")
        || path.ends_with(".colours.darkest")
        || path.ends_with(".rarities.trinkets.json")
        || path.starts_with("loot/") && path.ends_with("loot.json")
        || path.starts_with("campaign/town_events/") && path.ends_with(".json")
}
pub(super) fn global(k: &Key) -> bool {
    !k.id.is_empty()
        && !k.level.contains('#')
        && matches!(
            k.kind.as_str(),
            "buffs"
                | "entries"
                | "effect"
                | "quirks"
                | "inventory_item"
                | "inventory_system_config"
                | "colour"
                | "rarities"
                | "events"
                | "text"
                | "loot_tables"
        )
}
pub(super) fn label(k: &Key, hero: &str) -> Option<String> {
    let id = &k.id;
    Some(match k.kind.as_str() {
        "combat_skill" => format!("combat_skill_name_{hero}_{id}"),
        "skill" => format!("str_monster_skill_{id}"),
        "entries" => format!("str_inventory_title_trinket{id}"),
        "quirks" => format!("str_quirk_name_{id}"),
        _ => return None,
    })
}

#[derive(Serialize)]
pub(super) struct Change {
    #[serde(flatten)]
    pub key: Key,
    pub field: String,
    pub values: Vec<Option<String>>,
}
pub(super) fn changes(
    key: &Key,
    versions: &[Option<&Fields>],
    out: &mut Vec<Change>,
    cap: usize,
) -> usize {
    let mut count = 0;
    let fields: BTreeSet<_> = versions.iter().flatten().flat_map(|r| r.keys()).collect();
    for f in fields {
        let vals: Vec<_> = versions.iter().map(|v| v.and_then(|r| r.get(f))).collect();
        if vals.windows(2).all(|w| w[0] == w[1]) {
            continue;
        }
        count += 1;
        if out.len() < cap {
            out.push(Change {
                key: key.clone(),
                field: f.clone(),
                values: vals
                    .iter()
                    .map(|v| {
                        v.map(|s| {
                            if s.chars().nth(200).is_some() {
                                format!("{}…", s.chars().take(200).collect::<String>())
                            } else {
                                s.clone()
                            }
                        })
                    })
                    .collect(),
            });
        }
    }
    count
}
