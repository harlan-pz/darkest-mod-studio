//! Staged, local-only mod transfer. Archive paths never become arbitrary write targets.
use crate::*;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read, Write},
};
use tempfile::TempDir;
use walkdir::WalkDir;
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};
type R<T> = Result<T, String>;
const LIMIT: u64 = 32 << 30;
const FILE_MAX: u64 = 2 << 30;
const COUNT: usize = 200_000;
type Hashes = BTreeMap<String, String>;
const INVALID: &str = "整合包格式或校验值不正确";
const UNSAFE: &str = "包含不安全的路径、链接或程序文件";
fn safe(name: &str) -> R<String> {
    let name = name.replace('\\', "/");
    if name.len() > 1800 || name.split('/').count() > 64 {
        return Err(UNSAFE.into());
    }
    for part in name.split('/') {
        let lower = part.to_lowercase();
        let stem = lower.split('.').next().unwrap().trim_end();
        let ext = lower.rsplit('.').next().unwrap();
        if part.is_empty()
            || part.ends_with(['.', ' '])
            || part.contains([':', '*', '?', '"', '<', '>', '|'])
            || part.chars().any(char::is_control)
            || matches!(stem, "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
            || (["com", "lpt"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|s| {
                    s.len() == 1 && s.bytes().all(|b| b.is_ascii_digit())
                        || matches!(s, "¹" | "²" | "³")
                })
            }))
            || matches!(
                ext,
                "exe"
                    | "com"
                    | "dll"
                    | "bat"
                    | "cmd"
                    | "ps1"
                    | "psm1"
                    | "msi"
                    | "scr"
                    | "lnk"
                    | "url"
                    | "vbs"
                    | "js"
                    | "jse"
                    | "wsf"
                    | "hta"
                    | "reg"
                    | "cpl"
            )
        {
            return Err(format!("{UNSAFE} · {name}"));
        }
    }
    Ok(name)
}
fn files(root: &Path) -> R<Vec<(String, PathBuf)>> {
    let mut results = vec![];
    for entry in WalkDir::new(root).max_open(16) {
        let entry = entry.map_err(err)?;
        saves::plain(entry.path())?;
        if entry.file_type().is_dir() {
            continue;
        }
        if !entry.file_type().is_file() || results.len() >= COUNT {
            return Err(UNSAFE.into());
        }
        // Upload shortcuts commonly ship beside project.xml. Never follow or redistribute them.
        if matches!(extension(entry.path()).as_str(), "lnk" | "url") {
            continue;
        }
        let name = safe(
            entry
                .path()
                .strip_prefix(root)
                .map_err(err)?
                .to_str()
                .ok_or(UNSAFE)?,
        )?;
        results.push((name, entry.into_path()));
    }
    Ok(results)
}
fn pipe(input: &mut dyn Read, output: &mut impl Write, remaining: &mut u64) -> R<String> {
    let mut hash = Sha256::new();
    let mut size = 0;
    let mut buffer = vec![0; 65536];
    loop {
        let n = input.read(&mut buffer).map_err(err)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > FILE_MAX || *remaining < n as u64 {
            return Err("超过整合包大小限制".into());
        }
        *remaining -= n as u64;
        hash.update(&buffer[..n]);
        output.write_all(&buffer[..n]).map_err(err)?;
    }
    Ok(format!("{:x}", hash.finalize()))
}
fn fingerprint(root: &Path) -> R<Hashes> {
    let mut limit = LIMIT;
    files(root)?
        .into_iter()
        .map(|(name, path)| {
            Ok((
                name,
                pipe(
                    &mut File::open(path).map_err(err)?,
                    &mut io::sink(),
                    &mut limit,
                )?,
            ))
        })
        .collect()
}
fn options() -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(2))
}
fn export(loc: &Locations, items: &Catalog, profile: &Value, full: bool) -> R<PathBuf> {
    let ids = profile["ids"].as_array().ok_or(INVALID)?;
    if ids.is_empty()
        || ids.len() > 10000
        || profile["format"] != "dms-order"
        || profile["missing"] != json!([])
    {
        return Err(INVALID.into());
    }
    let dir = loc.home.join("exports");
    fs::create_dir_all(&dir).map_err(err)?;
    let file = tempfile::NamedTempFile::new_in(&dir).map_err(err)?;
    let mut zip = ZipWriter::new(file);
    let mut packed = vec![];
    let mut hashes = Hashes::new();
    let mut remaining = LIMIT;
    for (i, id) in ids.iter().enumerate() {
        let id = id.as_str().ok_or(INVALID)?;
        let e = items.get(id).ok_or("请先处理缺失的模组")?;
        if id.starts_with("s:") && !full {
            continue;
        }
        let folder = e.root.file_name().and_then(|x| x.to_str()).ok_or(UNSAFE)?;
        packed.push(json!({"id":id,"folder":folder,"index":i}));
        for (path, source) in files(&e.root)? {
            let key = format!("mods/{i}/{path}");
            if hashes.len() >= COUNT - 4 {
                return Err(INVALID.into());
            }
            // Avoid recompressing large, already compressed texture and audio assets.
            let opt = if matches!(
                extension(&source).as_str(),
                "png" | "jpg" | "jpeg" | "ogg" | "bank" | "webp" | "mp4"
            ) {
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)
            } else {
                options()
            };
            zip.start_file(&key, opt).map_err(err)?;
            hashes.insert(
                key,
                pipe(
                    &mut File::open(source).map_err(err)?,
                    &mut zip,
                    &mut remaining,
                )?,
            );
        }
    }
    let manifest = json!({"version":1,"game":262060,"full":full,"packed":packed});
    let rules = json!({"locked":profile["locked"],"before":profile["before"]});
    for (name, value) in [
        ("manifest.json", &manifest),
        ("profile.json", profile),
        ("rules.json", &rules),
    ] {
        let data = serde_json::to_vec_pretty(value).map_err(err)?;
        if data.len() > 8_000_000 {
            return Err(INVALID.into());
        }
        zip.start_file(name, options()).map_err(err)?;
        hashes.insert(name.into(), pipe(&mut &data[..], &mut zip, &mut remaining)?);
    }
    zip.start_file("checksums.json", options()).map_err(err)?;
    let sums = serde_json::to_vec(&hashes).map_err(err)?;
    if sums.len() > 64_000_000 || remaining < sums.len() as u64 {
        return Err(INVALID.into());
    }
    zip.write_all(&sums).map_err(err)?;
    let file = zip.finish().map_err(err)?;
    let target = dir.join(format!(
        "{}-{}.dmspack",
        if full { "offline" } else { "light" },
        saves::now()
    ));
    file.persist_noclobber(&target).map_err(err)?;
    Ok(target)
}
struct Stage {
    root: TempDir,
    remaining: u64,
    hashes: Hashes,
}
impl Stage {
    fn put(&mut self, path: &str, reader: &mut dyn Read) -> R<()> {
        if matches!(extension(Path::new(path)).as_str(), "lnk" | "url") {
            pipe(reader, &mut io::sink(), &mut self.remaining)?;
            return Ok(());
        }
        let name = safe(path)?;
        if self.hashes.len() >= COUNT {
            return Err(INVALID.into());
        }
        let dst = self.root.path().join(&name);
        fs::create_dir_all(dst.parent().ok_or(UNSAFE)?).map_err(err)?;
        let mut file = File::create_new(&dst).map_err(err)?;
        let hash = pipe(reader, &mut file, &mut self.remaining)?;
        self.hashes.insert(name, hash);
        Ok(())
    }
    fn unpack(&mut self, path: &Path, prefix: &str) -> R<()> {
        saves::plain(path)?;
        if path.is_dir() {
            for (name, src) in files(path)? {
                self.put(
                    &format!("{prefix}{name}"),
                    &mut File::open(src).map_err(err)?,
                )?
            }
            return Ok(());
        }
        let ext = extension(path);
        if ext == "7z" {
            let mut archive =
                sevenz_rust2::ArchiveReader::open(path, sevenz_rust2::Password::empty())
                    .map_err(err)?;
            if archive.archive().files.len() > COUNT {
                return Err(INVALID.into());
            }
            archive
                .for_each_entries(|entry, stream| {
                    if entry.is_anti_item()
                        || entry.windows_attributes() & 0x400 != 0
                        || entry.windows_attributes() >> 16 & 0xf000 == 0xa000
                    {
                        return Err(io::Error::other(UNSAFE).into());
                    }
                    if !entry.is_directory() {
                        self.put(&format!("{prefix}{}", entry.name()), stream)
                            .map_err(io::Error::other)?
                    }
                    Ok(true)
                })
                .map_err(err)?;
        } else if ext == "zip" || ext == "dmspack" {
            let mut zip = ZipArchive::new(File::open(path).map_err(err)?).map_err(err)?;
            if zip.len() > COUNT {
                return Err(INVALID.into());
            }
            for i in 0..zip.len() {
                let mut entry = zip.by_index(i).map_err(err)?;
                if entry.is_symlink() {
                    return Err(UNSAFE.into());
                }
                if entry.is_dir() {
                    continue;
                }
                self.put(&format!("{prefix}{}", entry.name()), &mut entry)?;
            }
        } else {
            return Err("请选择 ZIP、7z、DMSpack、JSON 或模组文件夹".into());
        }
        Ok(())
    }
}
fn extension(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
struct Candidate {
    source: PathBuf,
    folder: String,
    id: String,
    old: Option<Hashes>,
    digest: Hashes,
}
struct Batch {
    stage: Stage,
    game: PathBuf,
    account: u32,
    rows: Vec<Candidate>,
    info: Value,
}
fn prepare(loc: &Locations, paths: &[PathBuf]) -> R<Batch> {
    if paths.is_empty() || paths.len() > 100 {
        return Err(INVALID.into());
    }
    let mut stage = Stage {
        root: tempfile::tempdir().map_err(err)?,
        remaining: LIMIT,
        hashes: Hashes::new(),
    };
    let mut profile = Value::Null;
    let mut targets: Vec<(PathBuf, String, Option<String>)> = vec![];
    for (i, path) in paths.iter().enumerate() {
        let ext = extension(path);
        let pack = path.is_file() && ext == "dmspack";
        if pack && paths.len() != 1 {
            return Err(INVALID.into());
        }
        if pack {
            stage.unpack(path, "")?;
            let root = stage.root.path();
            let sums = root.join("checksums.json");
            if fs::metadata(&sums).map_err(err)?.len() > 64_000_000 {
                return Err(INVALID.into());
            }
            let expected: Hashes =
                serde_json::from_reader(io::BufReader::new(File::open(sums).map_err(err)?))
                    .map_err(err)?;
            stage.hashes.remove("checksums.json");
            if expected != stage.hashes {
                return Err(INVALID.into());
            }
            let manifest = catalog::json_file(&root.join("manifest.json")).ok_or(INVALID)?;
            profile = catalog::json_file(&root.join("profile.json")).ok_or(INVALID)?;
            let rules = catalog::json_file(&root.join("rules.json")).ok_or(INVALID)?;
            if manifest["game"] != 262060
                || manifest["version"] != 1
                || profile["format"] != "dms-order"
                || rules["before"] != profile["before"]
                || rules["locked"] != profile["locked"]
            {
                return Err(INVALID.into());
            }
            let ids = profile["ids"].as_array().ok_or(INVALID)?;
            let full = manifest["full"].as_bool().ok_or(INVALID)?;
            let mut required: BTreeSet<_> = ids
                .iter()
                .enumerate()
                .filter_map(|(i, v)| (full || !v.as_str()?.starts_with("s:")).then_some(i))
                .collect();
            for row in manifest["packed"].as_array().ok_or(INVALID)? {
                let idx = row["index"].as_u64().ok_or(INVALID)? as usize;
                let id = row["id"].as_str().ok_or(INVALID)?;
                if !required.remove(&idx) || profile["ids"][idx] != id {
                    return Err(INVALID.into());
                }
                let folder = safe(row["folder"].as_str().ok_or(INVALID)?)?;
                if folder.contains('/') {
                    return Err(UNSAFE.into());
                }
                targets.push((root.join(format!("mods/{idx}")), folder, Some(id.into())))
            }
            if !required.is_empty() {
                return Err(INVALID.into());
            }
        } else {
            let prefix = format!("input{i}/");
            stage.unpack(path, &prefix)?;
            let root = stage.root.path().join(&prefix);
            for entry in WalkDir::new(&root).max_depth(10) {
                let entry = entry.map_err(err)?;
                if entry.file_type().is_file()
                    && entry.file_name().eq_ignore_ascii_case("project.xml")
                {
                    let parent = entry.path().parent().ok_or(UNSAFE)?;
                    let folder = if parent == root {
                        if path.is_dir() {
                            path.file_name()
                        } else {
                            path.file_stem()
                        }
                    } else {
                        parent.file_name()
                    }
                    .and_then(|x| x.to_str())
                    .ok_or(UNSAFE)?;
                    targets.push((parent.into(), safe(folder)?, None));
                }
            }
        }
    }
    if targets.len() > 1000 || targets.is_empty() && profile.is_null() {
        return Err("未找到有效的 project.xml 或项目过多".into());
    }
    let (catalog, _) = catalog::scan(loc);
    let subscribed = environment::active_subscriptions(loc);
    let mut seen = BTreeSet::new();
    let mut rows = vec![];
    let mut preview = vec![];
    let mut aliases = Value::Object(Default::default());
    for (source, mut folder, origin) in targets {
        if WalkDir::new(&source)
            .min_depth(2)
            .into_iter()
            .flatten()
            .any(|e| e.file_name().eq_ignore_ascii_case("project.xml"))
        {
            return Err("模组内部包含其他项目，请分开安装".into());
        }
        let (_, item) = catalog::scan_one(&source, false, loc, &Value::Null)?;
        let title = &item.record["title"];
        if !seen.insert(title.as_str().ok_or(INVALID)?.to_lowercase()) {
            return Err(format!("重复模组标题 · {title}"));
        }
        let steam = origin.as_deref().and_then(|x| x.strip_prefix("s:"));
        let installed = steam
            .filter(|id| subscribed.as_ref().is_none_or(|s| s.contains(*id)))
            .and_then(|_| catalog.get(origin.as_ref()?));
        if steam.is_some() {
            folder = format!("Workshop-{folder}")
        }
        let same: Vec<_> = catalog
            .iter()
            .filter(|(id, x)| id.starts_with("l:") && x.record["title"] == *title)
            .collect();
        if same.len() > 1 {
            return Err(format!("多个本地模组重名 · {title}"));
        }
        let old_entry = same.first().copied();
        if let Some((_, old)) = old_entry {
            if old.record["nested"] == true {
                return Err(format!("请先整理嵌套模组 · {title}"));
            }
            folder = old.record["folder"].as_str().ok_or(INVALID)?.into()
        }
        let dest = loc.game.join("mods").join(&folder);
        if installed.is_none()
            && old_entry.is_none()
            && (dest.try_exists().map_err(err)? || catalog.contains_key(&format!("l:{folder}")))
        {
            return Err(format!("目标目录已被占用 · {folder}"));
        }
        let id = if installed.is_some() {
            origin.clone().unwrap()
        } else {
            format!("l:{folder}")
        };
        if !seen.insert(format!("folder/{}", folder.to_lowercase())) {
            return Err(format!("重复目标目录 · {folder}"));
        }
        let duplicate = origin.is_none()
            && catalog
                .values()
                .any(|e| e.record["steam"] == true && e.record["title"] == *title);
        if let Some(original) = origin {
            aliases[original] = json!(id)
        }
        let old = if installed.is_none() && old_entry.is_some() {
            Some(fingerprint(&dest)?)
        } else {
            None
        };
        let digest = fingerprint(&source)?;
        let status = if installed.is_some() {
            "steam"
        } else if old.as_ref() == Some(&digest) {
            "same"
        } else if old.is_some() {
            "update"
        } else {
            "new"
        };
        let existing = installed.or_else(|| old_entry.map(|x| x.1));
        let script = item
            .files
            .iter()
            .any(|f| f.to_lowercase().ends_with(".lua"))
            || item.record["requiresDme"] == true;
        preview.push(json!({"id":id,"title":title,"version":item.record["version"],"installed":existing.map(|e|&e.record["version"]),"status":status,"script":script,"workshopDuplicate":duplicate}));
        rows.push(Candidate {
            source,
            folder,
            id,
            old,
            digest,
        });
    }
    let info = json!({"ticket":saves::now(),"rows":preview,"profile":profile,"aliases":aliases,"bytes":LIMIT-stage.remaining});
    Ok(Batch {
        stage,
        info,
        rows,
        game: loc.game.clone(),
        account: loc.account,
    })
}

fn install(loc: &Locations, batch: &Batch, selected: &[String]) -> R<Value> {
    if loc.game != batch.game || loc.account != batch.account || !batch.stage.root.path().is_dir() {
        return Err("游戏目录或账号已变化，请重新导入".into());
    }
    let mods = loc.game.join("mods");
    saves::plain(&loc.game)?;
    fs::create_dir_all(&mods).map_err(err)?;
    saves::plain(&mods)?;
    let temp = tempfile::Builder::new()
        .prefix(".studio-")
        .tempdir_in(&loc.game)
        .map_err(err)?;
    let mut pending = vec![];
    for (row, meta) in batch
        .rows
        .iter()
        .zip(batch.info["rows"].as_array().ok_or(INVALID)?)
    {
        if !selected.contains(&row.id) {
            continue;
        }
        if meta["status"] != "new" && meta["status"] != "update" {
            return Err(INVALID.into());
        }
        let dest = mods.join(&row.folder);
        let staged = temp.path().join(&row.folder);
        for (name, path) in files(&row.source)? {
            let file = staged.join(name);
            fs::create_dir_all(file.parent().ok_or(UNSAFE)?).map_err(err)?;
            fs::copy(path, file).map_err(err)?;
        }
        if fingerprint(&staged)? != row.digest {
            return Err(INVALID.into());
        }
        pending.push((row, staged, dest));
    }
    if pending.len() != selected.len() {
        return Err(INVALID.into());
    }
    let backup = loc.game.join("DarkestModStudio Backups");
    let backups = backup.join(saves::now().to_string());
    let updated = pending.iter().any(|(row, _, _)| row.old.is_some());
    if updated {
        fs::create_dir_all(&backup).map_err(err)?;
        saves::plain(&backup)?;
        fs::create_dir(&backups).map_err(err)?;
    }
    let mut moved: Vec<(&Path, &Path, Option<PathBuf>)> = vec![];
    let result = (|| -> R<()> {
        for (row, staged, dest) in &pending {
            saves::plain(&mods)?;
            let original = if let Some(hash) = &row.old {
                if &fingerprint(dest)? != hash {
                    return Err("模组在预览后已更改，请重试".into());
                }
                let stored = backups.join(&row.folder);
                fs::rename(dest, &stored).map_err(err)?;
                Some(stored)
            } else {
                if dest.try_exists().map_err(err)? {
                    return Err("目标目录已存在".into());
                }
                None
            };
            moved.push((dest, staged, original));
            fs::rename(staged, dest).map_err(err)?;
        }
        Ok(())
    })();
    if let Err(reason) = result {
        let mut failed = false;
        for (dest, staged, original) in moved.into_iter().rev() {
            if !staged.exists() && fs::rename(dest, staged).is_err() {
                failed = true;
                continue;
            }
            if let Some(old) = original {
                if fs::rename(old, dest).is_err() {
                    failed = true
                }
            }
        }
        if failed {
            return Err(format!("{reason} · 请检查原模组备份 {}", backups.display()));
        }
        return Err(reason);
    }
    Ok(json!({"backup":updated.then_some(backups),"installed":selected}))
}

#[derive(Default)]
pub(crate) struct Transfers {
    batch: Mutex<Option<Batch>>,
    pub(crate) drop: Mutex<Vec<PathBuf>>,
}
#[tauri::command]
pub(crate) async fn transfer(action: String, request: Value, app: tauri::AppHandle) -> Reply {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || -> Reply {
        let state = app.state::<Data>();
        let transfer = &state.transfers;
        if action == "workshop" {
            let id = request["id"]
                .as_str()
                .and_then(|id| id.parse::<u64>().ok())
                .filter(|&v| v > 0)
                .ok_or(INVALID)?;
            Command::new("explorer.exe")
                .arg(format!(
                    "steam://openurl/https://steamcommunity.com/sharedfiles/filedetails/?id={id}"
                ))
                .spawn()
                .map_err(err)?;
            return Ok(json!(true));
        }
        if action == "backups" {
            let path = catalog::locations()?.game.join("DarkestModStudio Backups");
            if !path.exists() {
                return Err("暂无模组安装备份".into());
            }
            saves::plain(&path)?;
            Command::new("explorer.exe")
                .arg(path)
                .spawn()
                .map_err(err)?;
            return Ok(json!(true));
        }
        let mut batch = transfer.batch.try_lock().map_err(err)?;
        if action == "cancel" {
            if batch
                .as_ref()
                .is_some_and(|x| x.info["ticket"] == request["ticket"])
            {
                *batch = None
            }
            return Ok(Value::Null);
        }
        if action == "export" {
            let _lock = state.ops.lock().map_err(err)?;
            let loc = catalog::locations()?;
            let (items, _) = catalog::scan(&loc);
            return Ok(json!(export(
                &loc,
                &items,
                &request["profile"],
                request["full"] == true
            )?));
        }
        if action == "install" {
            let _lock = state.ops.lock().map_err(err)?;
            idle()?;
            let b = batch
                .as_ref()
                .filter(|x| x.info["ticket"] == request["ticket"])
                .ok_or("预览已过期，请重新导入")?;
            let selected: Vec<String> =
                serde_json::from_value(request["selected"].clone()).map_err(err)?;
            let res = install(&catalog::locations()?, b, &selected)?;
            *batch = None;
            return Ok(res);
        }
        let paths = match action.as_str() {
            "drop" => std::mem::take(&mut *transfer.drop.lock().map_err(err)?),
            "folder" => rfd::FileDialog::new().pick_folder().into_iter().collect(),
            "pick" => rfd::FileDialog::new()
                .add_filter("Mods", &["dmspack", "zip", "7z", "json"])
                .pick_files()
                .unwrap_or_default(),
            _ => return Err(INVALID.into()),
        };
        if paths.is_empty() {
            return Ok(Value::Null);
        }
        if paths.len() == 1 && paths[0].is_file() && extension(&paths[0]) == "json" {
            saves::plain(&paths[0])?;
            if fs::metadata(&paths[0]).map_err(err)?.len() > 16_000_000 {
                return Err(INVALID.into());
            }
            let text = fs::read_to_string(&paths[0]).map_err(err)?;
            let profile: Value =
                serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(err)?;
            return Ok(json!({"profile":profile,"aliases":{},"rows":[]}));
        }
        let _lock = state.ops.lock().map_err(err)?;
        let b = prepare(&catalog::locations()?, &paths)?;
        let info = b.info.clone();
        *batch = Some(b);
        Ok(info)
    })
    .await
    .map_err(err)?
}

#[cfg(test)]
mod tests {
    use super::*;
    fn isolated(path: &Path) -> Locations {
        fs::create_dir_all(path.join("game")).unwrap();
        Locations {
            home: path.join("home"),
            game: path.join("game"),
            workshop: path.join("workshop"),
            official: path.join("official"),
            ..Default::default()
        }
    }
    fn toy(path: &Path, title: &str, data: &str) {
        fs::create_dir_all(path).unwrap();
        fs::write(
            path.join("project.xml"),
            format!("<project><Title>{title}</Title></project>"),
        )
        .unwrap();
        fs::write(path.join("a.darkest"), data).unwrap()
    }
    fn zipped(root: &Path, names: &[(&str, &str)]) -> PathBuf {
        let p = root.join("fixture.zip");
        let mut zip = ZipWriter::new(File::create(&p).unwrap());
        for (name, body) in names {
            zip.start_file(*name, options()).unwrap();
            zip.write_all(body.as_bytes()).unwrap()
        }
        zip.finish().unwrap();
        p
    }
    #[test]
    fn folder_and_zip_update_are_explicit_and_rollback_on_races() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        let a = loc.game.join("mods/A");
        toy(&a, "First", "old");
        let root = tmp.path().join("wrapper");
        toy(&root.join("x/First"), "First", "new");
        fs::write(root.join("x/First/upload.lnk"), "not game content").unwrap();
        let b = prepare(&loc, &[root]).unwrap();
        assert!(!b.rows[0].source.join("upload.lnk").exists());
        assert_eq!(b.info["rows"][0]["status"], "update");
        assert_eq!(fs::read(a.join("a.darkest")).unwrap(), b"old");
        let res = install(&loc, &b, &["l:A".into()]).unwrap();
        assert_eq!(
            fs::read(Path::new(res["backup"].as_str().unwrap()).join("A/a.darkest")).unwrap(),
            b"old"
        );
        assert!(install(&loc, &b, &["l:A".into()]).is_err());
        let zip = zipped(
            tmp.path(),
            &[
                ("wrap/A/project.xml", "<x><Title>First</Title></x>"),
                ("wrap/B/project.xml", "<x><Title>Second</Title></x>"),
            ],
        );
        let b = prepare(&loc, &[zip]).unwrap();
        assert_eq!(b.rows.len(), 2);
        toy(&loc.game.join("mods/B"), "Second", "raced");
        assert!(install(&loc, &b, &["l:A".into(), "l:B".into()]).is_err());
        assert_eq!(fs::read(a.join("a.darkest")).unwrap(), b"new");
        assert_eq!(
            fs::read(loc.game.join("mods/B/a.darkest")).unwrap(),
            b"raced"
        )
    }
    #[test]
    fn guard_archive_names_and_tampering() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        for name in [
            "../x",
            "x\\..\\outside",
            "x/C:foo",
            "/abs",
            "a/nul.txt",
            "abc./x",
            "x.ps1",
            "COM1",
            "foo/a.dll",
        ] {
            assert!(prepare(&loc, &[zipped(tmp.path(), &[(name, "xyz")])])
                .err()
                .unwrap()
                .contains(UNSAFE))
        }
        let pack = zipped(
            tmp.path(),
            &[("manifest.json", "{}"), ("checksums.json", "{}")],
        );
        let dst = pack.with_extension("dmspack");
        fs::rename(pack, &dst).unwrap();
        assert!(prepare(&loc, &[dst]).is_err())
    }
    #[test]
    fn seven_zip() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        toy(&tmp.path().join("test"), "Test", "ok");
        assert!(Command::new("tar.exe")
            .current_dir(tmp.path())
            .args(["-acf", "test.7z", "test"])
            .status()
            .unwrap()
            .success());
        let file = tmp.path().join("test.7z");
        assert_eq!(&fs::read(&file).unwrap()[..2], b"7z");
        let b = prepare(&loc, &[file]).unwrap();
        install(&loc, &b, &["l:test".into()]).unwrap();
        assert_eq!(
            fs::read(loc.game.join("mods/test/a.darkest")).unwrap(),
            b"ok"
        )
    }
    #[test]
    #[ignore = "optional local full archive stress test"]
    fn local_profile_archive() {
        if std::env::var_os("DMS_STRESS_ARCHIVE").is_none() {
            return;
        }
        let real = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&real);
        let settings = catalog::json_file(&real.home.join("studio.json")).unwrap();
        for p in settings["profiles"].as_array().unwrap() {
            let ids = p["ids"].as_array().unwrap();
            let sources = ids
                .iter()
                .map(|id| {
                    let e = &items[id.as_str().unwrap()].record;
                    json!({"id":id,"title":e["title"],"version":e["version"]})
                })
                .collect::<Vec<_>>();
            let profile = json!({"format":"dms-order","version":1,"name":"QA","ids":ids,"mods":sources,"missing":[],"before":[],"groups":[],"locked":[]});
            let tmp = tempfile::tempdir().unwrap();
            let loc = isolated(tmp.path());
            let file = export(&loc, &items, &profile, true).unwrap();
            let b = prepare(&loc, &[file.clone()]).unwrap();
            let selected = b.rows.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
            assert_eq!(selected.len(), ids.len());
            install(&loc, &b, &selected).unwrap();
            let (result, notes) = catalog::scan(&loc);
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!(result.len(), ids.len());
            for id in ids {
                let key = id.as_str().unwrap();
                let alias = b.info["aliases"][key].as_str().unwrap();
                assert_eq!(result[alias].record["title"], items[key].record["title"]);
                assert_eq!(result[alias].files.len(), items[key].files.len());
            }
            println!(
                "Verified {} mods, {} bytes",
                ids.len(),
                fs::metadata(file).unwrap().len()
            );
        }
    }
    #[test]
    #[ignore = "uses Steam downloads and a local mod, isolated output"]
    fn steam_transfer() {
        let real = catalog::locations().unwrap();
        let (items, _) = catalog::scan(&real);
        let ids = [
            "s:1419394405",
            "s:1513366009",
            "s:840387268",
            "s:884767042",
            "s:3219206082",
            "s:3265025229",
            "l:RandomTrinkets",
        ];
        let profile = json!({"format":"dms-order","version":1,"name":"Workshop QA","ids":ids,"mods":ids.iter().map(|id|{let e=&items[*id].record;json!({"id":id,"title":e["title"],"version":e["version"]})}).collect::<Vec<_>>(),"missing":[],"before":[],"groups":[],"locked":[]});
        for full in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let loc = isolated(tmp.path());
            let pack = export(&loc, &items, &profile, full).unwrap();
            let b = prepare(&loc, &[pack.clone()]).unwrap();
            let selected = b.rows.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
            assert_eq!(selected.len(), if full { ids.len() } else { 1 });
            install(&loc, &b, &selected).unwrap();
            let (local, notes) = catalog::scan(&loc);
            assert!(notes.is_empty(), "{notes:?}");
            for id in &ids {
                if !full && id.starts_with("s:") {
                    continue;
                }
                let alias = b.info["aliases"][*id].as_str().unwrap();
                assert_eq!(local[alias].record["title"], items[*id].record["title"]);
                assert_eq!(
                    fingerprint(&local[alias].root).unwrap(),
                    fingerprint(&items[*id].root).unwrap()
                );
                assert_eq!(local[alias].launch["source"], "mod_local_source");
            }
            let again = prepare(&loc, &[pack.clone()]).unwrap();
            assert!(again.info["rows"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["status"] == "same"));
            println!(
                "offline={full}, {} mods, {} bytes",
                local.len(),
                fs::metadata(pack).unwrap().len()
            );
            if full && std::env::var_os("DMS_KEEP_PACK_TEST").is_some() {
                let entries = local.values().map(|e| &e.record).collect::<Vec<_>>();
                fs::write(
                    tmp.path().join("installed.json"),
                    json!({"items":entries,"aliases":b.info["aliases"],"profile":profile})
                        .to_string(),
                )
                .unwrap();
                println!("Pack fixture: {}", tmp.keep().display());
            }
        }
    }
}
