pub use crate::environment::{locations, Locations};
use crate::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use walkdir::WalkDir;
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct Project {
    title: String,
    version_major: String,
    version_minor: String,
    item_description: String,
    item_description_short: String,
    tags: Tags,
    published_file_id: String,
}
#[derive(Default, Deserialize)]
struct Tags {
    #[serde(rename = "Tags", default)]
    tags: Vec<String>,
}

#[derive(Default, Clone)]
pub struct Entry {
    pub root: PathBuf,
    pub images: Vec<PathBuf>,
    pub record: Value,
    pub files: Vec<String>,
    pub launch: Value,
}
pub type Catalog = BTreeMap<String, Entry>;
fn folders(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|f| f.is_dir()))
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}
pub fn json_file(p: &Path) -> Option<Value> {
    if fs::metadata(p).ok()?.len() > 16_000_000 {
        return None;
    }
    serde_json::from_slice(&fs::read(p).ok()?).ok()
}
// Only game resources use legacy encodings. Keep settings, archives and saves strict.
pub(crate) fn resource_text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let (encoding, skip) =
        encoding_rs::Encoding::for_bom(&bytes).unwrap_or((&encoding_rs::UTF_8, 0));
    let body = &bytes[skip..];
    let text = encoding
        .decode_without_bom_handling_and_without_replacement(body)
        .or_else(|| {
            if skip == 0 {
                encoding_rs::GBK.decode_without_bom_handling_and_without_replacement(body)
            } else {
                None
            }
        })?;
    (!text.contains('\0')).then(|| text.into_owned())
}
pub(crate) fn resource_json(path: &Path) -> Option<Value> {
    if fs::metadata(path).ok()?.len() > 16_000_000 {
        return None;
    }
    serde_json::from_str(&resource_text(path)?).ok()
}

// DD1's Windows local mod discovery can skip non-ASCII directories even if
// project.xml is readable. Keep the XML title untouched.
pub(crate) fn compatible_folder(folder: &str) -> String {
    if folder.is_ascii() {
        return folder.to_owned();
    }
    use sha2::{Digest, Sha256};
    let clean: String = folder
        .chars()
        .take(120)
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ' ') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let hash = format!("{:x}", Sha256::digest(folder.as_bytes()));
    format!("DMS-{}-{}", clean.trim_matches([' ', '-']), &hash[..10])
}
pub(crate) fn scan_one(
    p: &Path,
    steam: bool,
    loc: &Locations,
    instances: &Value,
) -> Result<(String, Entry), String> {
    let folder = p.file_name().unwrap().to_string_lossy().to_string();
    if steam && folder.parse::<u64>().is_err() {
        return Err("工坊目录不是数字 ID".into());
    }
    let txt = fs::read_to_string(p.join("project.xml")).map_err(|_| "缺少 project.xml")?;
    let x: Project = quick_xml::de::from_str(txt.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("XML 解析失败 {e}"))?;
    let title = x.title.trim().to_string();
    if title.is_empty() {
        return Err("标题为空".into());
    }
    let id = if steam {
        format!("s:{folder}")
    } else {
        format!("l:{folder}")
    };
    let mut files = vec![];
    let mut images = vec![];
    let mut categories = BTreeSet::new();
    let mut entries = BTreeSet::new();
    let mut refs = BTreeSet::new();
    let mut heroes = BTreeSet::new();
    let mut size = 0;
    let mut revision = 0u64;
    let mut cover = None;
    for f in WalkDir::new(p).min_depth(1).into_iter().filter_entry(|e| {
        e.depth() == 0 || !e.file_type().is_dir() || !e.path().join("project.xml").is_file()
    }) {
        let f = f.map_err(|e| e.to_string())?;
        if !f.file_type().is_file() {
            continue;
        }
        let path = f.path();
        let rel = path
            .strip_prefix(p)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let key = rel.to_lowercase();
        let metadata = f.metadata().ok();
        let len = metadata.as_ref().map(|x| x.len()).unwrap_or(0);
        size += len;
        // Order-independent metadata stamp. Avoid rereading multi-GB game assets.
        if !key.ends_with(".log") && !key.ends_with(".lnk") {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut h = DefaultHasher::new();
            (key.as_str(), len, metadata.and_then(|m| m.modified().ok())).hash(&mut h);
            revision = revision.wrapping_add(h.finish());
        }
        if key == "preview_icon.png" {
            cover = Some(path.to_owned());
            continue;
        }
        if !key.contains('/')
            && (matches!(key.as_str(), "project.xml" | "modfiles.txt" | "readme.md")
                || key.ends_with(".log")
                || key.ends_with(".lnk"))
        {
            continue;
        }
        if key.ends_with(".png")
            && !key.contains("/anim/")
            && !key.contains("/fx/")
            && !key.ends_with(".atlas.png")
        {
            images.push(path.to_owned())
        }
        let mut parts = key.split('/');
        match parts.next().unwrap_or("") {
            "heroes" => {
                if let Some(h) = parts.next() {
                    heroes.insert(h.to_string());
                }
                if key.ends_with(".info.darkest") {
                    categories.insert(if loc.game.join(&rel).exists() {
                        "机制"
                    } else {
                        "职业"
                    });
                } else if key.ends_with(".png") {
                    categories.insert("皮肤");
                }
            }
            "localization" => {
                categories.insert("文本");
            }
            "trinkets" => {
                categories.insert("饰品");
            }
            "dungeons" | "monsters" => {
                categories.insert("地牢");
            }
            "panels" | "fe_flow" | "fonts" => {
                categories.insert("界面");
            }
            _ => {}
        }
        if (key.starts_with("shared/") && key.ends_with(".buffs.json"))
            || (key.starts_with("trinkets/") && key.ends_with(".entries.trinkets.json"))
        {
            if let Some(v) = resource_json(path) {
                for k in ["buffs", "entries"] {
                    for obj in v[k].as_array().into_iter().flatten() {
                        if let Some(name) = obj["id"].as_str() {
                            entries.insert(format!("{k}:{name}"));
                        }
                        for buff in obj["buffs"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                        {
                            refs.insert(format!("buffs:{buff}"));
                        }
                    }
                }
            }
        }
        files.push(rel);
    }
    let legacy_loot = files.iter().any(|f| f.eq_ignore_ascii_case("dme/loot.ini"));
    let requires_dme = legacy_loot
        || files
            .iter()
            .any(|f| f.eq_ignore_ascii_case("dme/manifest.json"));
    if requires_dme {
        categories.insert("机制");
        if legacy_loot
            || x.tags
                .tags
                .iter()
                .any(|t| t.eq_ignore_ascii_case("Trinkets"))
        {
            categories.insert("饰品");
        }
    }
    if categories.contains("职业") {
        categories.remove("皮肤");
    }
    let mut categories: Vec<_> = ["职业", "机制", "皮肤", "饰品", "地牢", "界面", "文本"]
        .into_iter()
        .filter(|k| categories.contains(k))
        .collect();
    if categories.is_empty() {
        categories.push("综合");
    }
    files.sort();
    images.sort_by_key(|p| {
        let s = p.to_string_lossy();
        (
            if s.contains("guild_header") {
                0
            } else if s.contains("portrait_roster") {
                1
            } else if s.contains(".ability.") {
                2
            } else {
                3
            },
            p.to_owned(),
        )
    });
    images.truncate(39);
    if let Some(c) = cover {
        images.insert(0, c)
    }
    let install = p.to_string_lossy().replace('\\', "/").to_lowercase();
    let guid = instances["instances"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|v| {
            v["path"]
                .as_str()
                .is_some_and(|s| s.replace('\\', "/").to_lowercase() == install)
        })
        .and_then(|v| v["mod_guid"].as_str())
        .unwrap_or_default();
    let desc = if x.item_description.trim().is_empty() {
        x.item_description_short
    } else {
        x.item_description
    };
    let launch = if steam {
        json!({"name":folder,"source":"Steam"})
    } else {
        json!({"name":x.title,"source":"mod_local_source"})
    };
    let starting: Vec<_> = files
        .iter()
        .filter_map(|s| crate::campaign::template_name(s))
        .collect();
    let record = json!({"startingFiles":starting,"requiresDme":requires_dme,"id":id,"title":title,"steam":steam,"published":if steam{folder.as_str()}else{&x.published_file_id},"guid":guid,"version":format!("{}.{}",x.version_major,x.version_minor),"tags":x.tags.tags,"description":desc,"cats":categories,"heroes":heroes,"size":size,"revision":format!("{revision:016x}"),"fileCount":files.len(),"imageCount":images.len(),"symbols":entries,"refs":refs,"path":p,"folder":folder,"launch":launch});
    Ok((
        id,
        Entry {
            root: p.into(),
            images,
            files,
            record,
            launch,
        },
    ))
}
pub fn scan(loc: &Locations) -> (Catalog, Vec<String>) {
    let mut items = Catalog::new();
    let mut notes = vec![];
    let instances = json_file(&loc.official.join("mod_instances.json")).unwrap_or_default();
    let local = loc.game.join("mods");
    let mut nested = vec![];
    for (dir, steam) in [(local.clone(), false), (loc.workshop.clone(), true)] {
        let mut roots = folders(&dir);
        if !steam {
            roots.retain(|p| {
                if p.join("project.xml").is_file() || saves::plain(p).is_err() {
                    return true;
                }
                let before = nested.len();
                for entry in WalkDir::new(p)
                    .min_depth(1)
                    .max_depth(5)
                    .into_iter()
                    .filter_entry(|e| {
                        e.file_type().is_dir()
                            && saves::plain(e.path()).is_ok()
                            && !e
                                .path()
                                .parent()
                                .is_some_and(|parent| parent.join("project.xml").is_file())
                    })
                    .flatten()
                {
                    if entry.path().join("project.xml").is_file() {
                        nested.push(entry.into_path());
                    }
                }
                nested.len() == before
            });
            roots.append(&mut nested);
        }
        for p in roots {
            match scan_one(&p, steam, loc, &instances) {
                Ok((mut id, mut item)) => {
                    if !steam && p.parent() != Some(local.as_path()) {
                        if items.contains_key(&id) {
                            id = format!(
                                "l:{}",
                                p.strip_prefix(&local)
                                    .unwrap()
                                    .to_string_lossy()
                                    .replace('\\', "/")
                            );
                            item.record["id"] = json!(id);
                        }
                        item.record["nested"] = json!(true);
                    }
                    items.insert(id, item);
                }
                Err(e) => {
                    notes.push(format!("{} · {e}", p.display()));
                }
            }
        }
    }
    (items, notes)
}

pub fn repair_folder(
    loc: &Locations,
    item: &Entry,
    target: &str,
    save: impl FnOnce() -> Reply,
) -> Reply {
    let local = loc.game.join("mods");
    let folder = item
        .root
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("无效目录")?;
    if item.root.parent() != Some(local.as_path())
        || item.launch["source"] != "mod_local_source"
        || folder.is_ascii()
        || compatible_folder(folder) != target
    {
        return Err("模组目录已变化，请重新扫描".into());
    }
    saves::plain(&local)?;
    saves::plain(&item.root)?;
    saves::plain(&item.root.join("project.xml"))?;
    let (_, fresh) = scan_one(&item.root, false, loc, &Value::Null)?;
    if fresh.launch != item.launch || fresh.record["revision"] != item.record["revision"] {
        return Err("模组目录已变化，请重新扫描".into());
    }
    let dest = local.join(target);
    if dest.try_exists().map_err(err)? {
        return Err("顶层已有同名目录，请先更名".into());
    }
    fs::rename(&item.root, &dest).map_err(err)?;
    save().map_err(|reason| match fs::rename(&dest, &item.root) {
        Ok(()) => reason,
        Err(e) => format!("{reason} · 无法恢复原目录 {target} · {e}"),
    })
}

pub fn promote(loc: &Locations, item: &Entry) -> Result<(), String> {
    let local = loc.game.join("mods");
    if item.record["nested"] != true
        || item.launch["source"] != "mod_local_source"
        || !item.root.starts_with(&local)
        || !item.root.join("project.xml").is_file()
    {
        return Err("模组目录已变化，请重新扫描".into());
    }
    for dir in item.root.ancestors() {
        saves::plain(dir)?;
        if dir == local {
            break;
        }
    }
    let target = local.join(item.root.file_name().ok_or("无效目录")?);
    if target.try_exists().map_err(err)? {
        return Err("顶层已有同名目录，请先更名".into());
    }
    fs::rename(&item.root, target).map_err(err)
}
pub fn picture(e: &Entry, i: usize) -> Result<String, String> {
    let p = e.images.get(i).ok_or("没有图片")?;
    png(&e.root, p, 12_000_000)
}
pub fn png(root: &Path, p: &Path, limit: u64) -> Result<String, String> {
    if !p
        .canonicalize()
        .map_err(err)?
        .starts_with(root.canonicalize().map_err(err)?)
        || p.metadata().map_err(err)?.len() > limit
    {
        return Err("无法预览此图片".into());
    }
    let bytes = fs::read(p).map_err(err)?;
    if !bytes.starts_with(b"\x89PNG") {
        return Err("PNG 无效".into());
    }
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)))
}
pub fn official_profiles(loc: &Locations) -> Vec<Value> {
    fs::read_dir(loc.official.join("profiles"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|f| json_file(&f.path()))
        .filter(|v| v["mods"].is_array())
        .collect()
}
