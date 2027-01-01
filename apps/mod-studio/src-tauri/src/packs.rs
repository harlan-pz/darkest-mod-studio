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
mod destinations;
mod export;
mod job;
mod verify;
use export::Plan;
use job::Job;
use std::sync::{atomic::Ordering, Arc};
const TRUST_ERROR: &str = "请确认信任所选模组中的程序或脚本";
type Hashes = BTreeMap<String, String>;
const INVALID: &str = "整合包格式或校验值不正确";
const UNSAFE: &str = "包含不安全的路径、链接或程序文件";
fn safe(name: &str) -> R<String> {
    let name = name.replace('\\', "/");
    for part in name.split('/') {
        let lower = part.to_lowercase();
        let stem = lower.split('.').next().unwrap().trim_end();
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
        {
            return Err(format!("{UNSAFE} · {name}"));
        }
    }
    Ok(name)
}
// Only the last component can be an optional program. Structural path checks always apply.
fn program(name: &str) -> bool {
    matches!(
        name.rsplit_once('.')
            .map_or("", |(_, ext)| ext)
            .to_ascii_lowercase()
            .as_str(),
        "exe"
            | "com"
            | "dll"
            | "bat"
            | "cmd"
            | "ps1"
            | "psm1"
            | "msi"
            | "scr"
            | "vbs"
            | "js"
            | "jse"
            | "wsf"
            | "hta"
            | "reg"
            | "cpl"
            | "vbe"
            | "wsh"
            | "msp"
            | "pif"
            | "sys"
            | "ocx"
            | "jar"
            | "msc"
            | "psd1"
            | "ps1xml"
            | "sct"
            | "ws"
            | "chm"
            | "inf"
            | "application"
            | "gadget"
            | "msix"
    )
}
fn shortcut(path: &Path) -> bool {
    matches!(extension(path).as_str(), "lnk" | "url" | "scf")
}
fn files(root: &Path, job: &Job) -> R<Vec<(String, PathBuf)>> {
    let mut results = vec![];
    for entry in WalkDir::new(root).max_open(16) {
        job.check()?;
        let entry = entry.map_err(err)?;
        saves::plain(entry.path())?;
        if entry.file_type().is_dir() {
            continue;
        }
        if !entry.file_type().is_file() {
            return Err(UNSAFE.into());
        }
        // Upload shortcuts commonly ship beside project.xml. Never follow or redistribute them.
        if shortcut(entry.path()) {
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
fn pipe(
    input: &mut dyn Read,
    output: &mut impl Write,
    remaining: &mut u64,
    job: &mut Job,
) -> R<String> {
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 65536];
    loop {
        let n = input.read(&mut buffer).map_err(err)?;
        if n == 0 {
            break;
        }
        job.advance(n as u64)?;
        if *remaining < n as u64 {
            return Err(INVALID.into());
        }
        *remaining -= n as u64;
        hash.update(&buffer[..n]);
        output.write_all(&buffer[..n]).map_err(err)?;
    }
    Ok(format!("{:x}", hash.finalize()))
}
fn fingerprint_job(root: &Path, job: &mut Job) -> R<Hashes> {
    let mut limit = u64::MAX;
    files(root, job)?
        .into_iter()
        .map(|(name, path)| {
            job.file()?;
            Ok((
                name,
                pipe(
                    &mut File::open(path).map_err(err)?,
                    &mut io::sink(),
                    &mut limit,
                    job,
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
struct Stage {
    root: TempDir,
    bytes: u64,
    hashes: BTreeMap<String, verify::Staged>,
}
impl Stage {
    fn reserve(&self, bytes: u128, job: &mut Job) -> R<()> {
        let bytes = u64::try_from(bytes).map_err(|_| INVALID)?;
        job::space(self.root.path(), bytes)?;
        job.phase("unpack", bytes)
    }
    fn put(&mut self, path: &str, reader: &mut dyn Read, len: u64, job: &mut Job) -> R<()> {
        job.file()?;
        let name = safe(path)?;
        job.item(&name)?;
        // Enforce declared lengths, even if an archive lies about the expanded size.
        let mut remaining = len;
        if shortcut(Path::new(&name)) {
            pipe(reader, &mut io::sink(), &mut remaining, job)?;
            return Ok(());
        }
        let dst = self.root.path().join(&name);
        fs::create_dir_all(dst.parent().ok_or(UNSAFE)?).map_err(err)?;
        let mut file = File::create_new(&dst).map_err(err)?;
        let hash = pipe(reader, &mut file, &mut remaining, job)?;
        if remaining != 0 {
            return Err(format!("{INVALID} · {name}"));
        }
        self.bytes = self.bytes.checked_add(len).ok_or(INVALID)?;
        self.hashes.insert(
            name,
            verify::Staged {
                hash,
                len,
                verified: false,
            },
        );
        Ok(())
    }
    fn unpack(&mut self, path: &Path, prefix: &str, job: &mut Job) -> R<()> {
        saves::plain(path)?;
        if path.is_dir() {
            let files = files(path, job)?;
            let mut size = 0u128;
            for (_, src) in &files {
                job.check()?;
                size += fs::metadata(src).map_err(err)?.len() as u128;
            }
            self.reserve(size, job)?;
            for (name, src) in files {
                let mut input = File::open(src).map_err(err)?;
                let len = input.metadata().map_err(err)?.len();
                self.put(&format!("{prefix}{name}"), &mut input, len, job)?
            }
            return Ok(());
        }
        let ext = extension(path);
        if ext == "7z" {
            let mut archive =
                sevenz_rust2::ArchiveReader::open(path, sevenz_rust2::Password::empty())
                    .map_err(err)?;
            let entries = &archive.archive().files;
            self.reserve(entries.iter().map(|f| f.size() as u128).sum(), job)?;
            archive
                .for_each_entries(|entry, stream| {
                    if entry.is_anti_item()
                        || entry.windows_attributes() & 0x400 != 0
                        || entry.windows_attributes() >> 16 & 0xf000 == 0xa000
                    {
                        return Err(io::Error::other(UNSAFE).into());
                    }
                    if !entry.is_directory() {
                        self.put(
                            &format!("{prefix}{}", entry.name()),
                            stream,
                            entry.size(),
                            job,
                        )
                        .map_err(io::Error::other)?
                    }
                    Ok(true)
                })
                .map_err(err)?;
        } else if ext == "zip" || ext == "dmspack" {
            let mut zip = ZipArchive::new(File::open(path).map_err(err)?).map_err(err)?;
            let bytes = if let Some(bytes) = zip.decompressed_size() {
                bytes
            } else {
                let mut total = 0u128;
                for index in 0..zip.len() {
                    job.check()?;
                    total += zip.by_index_raw(index).map_err(err)?.size() as u128;
                }
                total
            };
            self.reserve(bytes, job)?;
            for i in 0..zip.len() {
                job.check()?;
                let mut entry = zip.by_index(i).map_err(err)?;
                let len = entry.size();
                if entry.is_symlink() {
                    return Err(UNSAFE.into());
                }
                if entry.is_dir() {
                    continue;
                }
                self.put(&format!("{prefix}{}", entry.name()), &mut entry, len, job)?;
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
    size: u64,
    trusted_only: bool,
}
struct Batch {
    stage: Stage,
    game: PathBuf,
    account: u32,
    rows: Vec<Candidate>,
    info: Value,
}
fn read_json(path: &Path) -> R<Value> {
    let input = io::BufReader::new(File::open(path).map_err(err)?);
    serde_json::from_reader(input).map_err(|_| INVALID.into())
}
fn prepare_job(loc: &Locations, paths: &[PathBuf], job: &mut Job) -> R<Batch> {
    if paths.is_empty() {
        return Err(INVALID.into());
    }
    job.phase("inspect", 0)?;
    let mut stage = Stage {
        root: tempfile::tempdir().map_err(err)?,
        bytes: 0,
        hashes: BTreeMap::new(),
    };
    let mut profile = Value::Null;
    let mut targets: Vec<(PathBuf, String, Option<String>)> = vec![];
    for (i, path) in paths.iter().enumerate() {
        job.item(&path.to_string_lossy())?;
        let ext = extension(path);
        let pack = path.is_file() && ext == "dmspack";
        if pack && paths.len() != 1 {
            return Err(INVALID.into());
        }
        if pack {
            stage.unpack(path, "", job)?;
            stage.verify(job)?;
            let root = stage.root.path();
            let manifest = read_json(&root.join("manifest.json"))?;
            profile = read_json(&root.join("profile.json"))?;
            let rules = read_json(&root.join("rules.json"))?;
            if manifest["programs"] != true && stage.hashes.keys().any(|name| program(name)) {
                return Err(UNSAFE.into());
            }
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
            if let Some(missing) = manifest.get("unavailable") {
                for index in missing.as_array().ok_or(INVALID)? {
                    if !required.remove(&(index.as_u64().ok_or(INVALID)? as usize)) {
                        return Err(INVALID.into());
                    }
                }
            }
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
            stage.unpack(path, &prefix, job)?;
            let root = stage.root.path().join(&prefix);
            // A project owns its entire tree, including nested backups and variant files.
            // Only search for more roots inside wrapper directories.
            let mut walk = WalkDir::new(&root).sort_by_file_name().into_iter();
            while let Some(entry) = walk.next() {
                job.check()?;
                let entry = entry.map_err(err)?;
                let parent = entry.path();
                if !entry.file_type().is_dir() || !parent.join("project.xml").is_file() {
                    continue;
                }
                walk.skip_current_dir();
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
    if targets.is_empty() && profile.is_null() {
        return Err("未找到有效的 project.xml".into());
    }
    job.phase("compare", 0)?;
    let (catalog, _) = catalog::scan(loc);
    let subscribed = environment::active_subscriptions(loc);
    let mut destinations = destinations::Destinations::new(loc, &catalog);
    let workshop_titles = catalog
        .values()
        .filter(|e| e.record["steam"] == true)
        .filter_map(|e| e.record["title"].as_str())
        .collect::<BTreeSet<_>>();
    let mut incoming = Vec::with_capacity(targets.len());
    let mut counts = BTreeMap::<String, usize>::new();
    for (source, folder, origin) in targets {
        job.item(&folder)?;
        let (_, item) = catalog::scan_one(&source, false, loc, &Value::Null)
            .map_err(|e| format!("{folder} · {e}"))?;
        let title = item.record["title"].as_str().ok_or(INVALID)?.to_owned();
        *counts.entry(title.to_lowercase()).or_default() += 1;
        incoming.push((
            source,
            folder,
            origin,
            title,
            item.record["version"].clone(),
            item.record["requiresDme"] == true,
        ));
    }
    let mut rows = vec![];
    let mut preview = vec![];
    let mut aliases = Value::Object(Default::default());
    for (source, mut folder, origin, original_title, version, requires_dme) in incoming {
        job.item(&original_title)?;
        let steam = origin.as_deref().and_then(|x| x.strip_prefix("s:"));
        let installed = steam
            .filter(|id| subscribed.as_ref().is_none_or(|s| s.contains(*id)))
            .and_then(|_| catalog.get(origin.as_ref()?));
        let duplicate = origin.is_none() && workshop_titles.contains(original_title.as_str());
        let initial = folder.clone();
        let (id, title, old_entry) = if installed.is_some() {
            (origin.clone().ok_or(INVALID)?, original_title.clone(), None)
        } else {
            if steam.is_some() {
                folder = format!("Workshop-{folder}")
            }
            if !folder.is_ascii() && !catalog.contains_key(&format!("l:{folder}")) {
                folder = catalog::compatible_folder(&folder);
            }
            let lookup = origin.is_none() && counts[&original_title.to_lowercase()] == 1;
            let dest = destinations.resolve(&folder, &original_title, lookup, job)?;
            folder = dest.folder;
            (format!("l:{folder}"), dest.title, dest.existing)
        };
        if let Some(original) = origin {
            if aliases.get(&original).is_some() {
                return Err(INVALID.into());
            }
            aliases[original] = json!(id);
        }
        let old = old_entry
            .map(|existing| fingerprint_job(&existing.root, job))
            .transpose()?;
        let (mut digest, mut size) = stage.digest(&source)?;
        if original_title != title {
            destinations::retitle(&source, &title, &mut digest, &mut size)?;
        }
        let programs = digest.keys().filter(|n| program(n)).collect::<Vec<_>>();
        let program_count = programs.len();
        let status = if installed.is_some() {
            "steam"
        } else if old.as_ref() == Some(&digest) {
            "same"
        } else if old.is_some() {
            "update"
        } else {
            "new"
        };
        let existing = installed.or(old_entry);
        let script = digest
            .keys()
            .any(|f| f.to_ascii_lowercase().ends_with(".lua"))
            || requires_dme;
        preview.push(json!({"id":id,"title":title,"previousTitle":(title!=original_title).then_some(original_title),"folder":folder,"sourceFolder":initial,"version":version,"installed":existing.map(|e|&e.record["version"]),"status":status,"script":script,"workshopDuplicate":duplicate,"size":size,"programCount":program_count,"programs":programs.iter().take(100).collect::<Vec<_>>()}));
        rows.push(Candidate {
            source,
            folder,
            id,
            old,
            digest,
            size,
            trusted_only: script || program_count > 0,
        });
    }
    stage.hashes.clear();
    job.check()?;
    let info = json!({"free":job::available(&loc.game)?,"ticket":saves::now(),"rows":preview,"profile":profile,"aliases":aliases,"bytes":stage.bytes});
    Ok(Batch {
        stage,
        info,
        rows,
        game: loc.game.clone(),
        account: loc.account,
    })
}

fn install_job(
    loc: &Locations,
    batch: &Batch,
    selected: &[String],
    trusted: bool,
    job: &mut Job,
) -> R<Value> {
    if loc.game != batch.game || loc.account != batch.account || !batch.stage.root.path().is_dir() {
        return Err("游戏目录或账号已变化，请重新导入".into());
    }
    let ids = selected.iter().collect::<BTreeSet<_>>();
    let mut bytes = 0;
    for row in batch.rows.iter().filter(|r| ids.contains(&r.id)) {
        if row.trusted_only && !trusted {
            return Err(TRUST_ERROR.into());
        }
        bytes += row.size;
    }
    job.phase("install", bytes)?;
    job::space(&loc.game, bytes)?;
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
        if !ids.contains(&row.id) {
            continue;
        }
        if meta["status"] != "new" && meta["status"] != "update" {
            return Err(INVALID.into());
        }
        let dest = mods.join(&row.folder);
        let staged = temp.path().join(&row.folder);
        job.item(meta["title"].as_str().unwrap_or(&row.folder))?;
        let files = files(&row.source, job)?;
        if files.len() != row.digest.len() {
            return Err(INVALID.into());
        }
        let mut remaining = row.size;
        for (name, path) in files {
            job.file()?;
            let expected = row.digest.get(&name).ok_or(INVALID)?;
            let file = staged.join(&name);
            fs::create_dir_all(file.parent().ok_or(UNSAFE)?).map_err(err)?;
            let hash = pipe(
                &mut File::open(path).map_err(err)?,
                &mut File::create_new(file).map_err(err)?,
                &mut remaining,
                job,
            )?;
            if &hash != expected {
                return Err(INVALID.into());
            }
        }
        if remaining != 0 {
            return Err(INVALID.into());
        }
        pending.push((row, staged, dest));
    }
    if pending.len() != selected.len() {
        return Err(INVALID.into());
    }
    job.phase("commit", 0)?;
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
            job.item(&row.folder)?;
            saves::plain(&mods)?;
            let original = if let Some(hash) = &row.old {
                if &fingerprint_job(dest, job)? != hash {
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
            job.check()?;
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
    plan: Mutex<Option<Plan>>,
    output: Mutex<Option<PathBuf>>,
    active: Mutex<Option<Arc<job::Control>>>,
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
        let id = request["job"].as_u64().unwrap_or_default();
        if action == "progress" || action == "stop" {
            let active = transfer.active.lock().map_err(err)?;
            if let Some(control) = active.as_ref().filter(|c| c.id == id) {
                if action == "stop" {
                    control.stop.store(true, Ordering::Relaxed);
                }
                return Ok(control.status.lock().map_err(err)?.clone());
            }
            return Ok(Value::Null);
        }
        let mut batch = transfer.batch.try_lock().map_err(err)?;
        let mut job = Job::new(id);
        *transfer.active.lock().map_err(err)? = Some(job.control.clone());
        struct Running<'a>(&'a Transfers);
        impl Drop for Running<'_> {
            fn drop(&mut self) {
                if let Ok(mut x) = self.0.active.lock() {
                    *x = None
                }
            }
        }
        let _running = Running(transfer);
        let directory = || -> R<PathBuf> {
            let dir = transfer
                .output
                .lock()
                .map_err(err)?
                .clone()
                .unwrap_or(home()?.join("exports"));
            fs::create_dir_all(&dir).map_err(err)?;
            saves::plain(&dir)?;
            Ok(dir)
        };
        if action == "openOutput" {
            Command::new("explorer.exe")
                .arg(directory()?)
                .spawn()
                .map_err(err)?;
            return Ok(Value::Null);
        }
        if action == "chooseOutput" {
            let Some(dir) = rfd::FileDialog::new().pick_folder() else {
                return Ok(Value::Null);
            };
            saves::plain(&dir)?;
            let free = job::available(&dir)?;
            *transfer.output.lock().map_err(err)? = Some(dir.clone());
            return Ok(json!({"directory":dir,"free":free}));
        }
        let mut plan = transfer.plan.lock().map_err(err)?;

        if action == "cancel" {
            if plan
                .as_ref()
                .is_some_and(|p| Some(p.ticket) == request["ticket"].as_u64())
            {
                *plan = None;
            }
            if batch
                .as_ref()
                .is_some_and(|x| x.info["ticket"] == request["ticket"])
            {
                *batch = None
            }
            return Ok(Value::Null);
        }
        if action == "inspect" {
            *plan = None;
            let _lock = state.ops.lock().map_err(err)?;
            let items = state.items.lock().map_err(err)?;
            let next = Plan::inspect(
                &items,
                &request["profile"],
                request["full"] == true,
                &mut job,
            )?;
            drop(items);
            let info = next.info(&directory()?)?;
            *plan = Some(next);
            return Ok(info);
        }
        if action == "export" {
            let _lock = state.ops.lock().map_err(err)?;
            let p = plan
                .as_ref()
                .filter(|p| Some(p.ticket) == request["ticket"].as_u64())
                .ok_or("预览已过期，请重新导入")?;
            let file = p.write(&directory()?, request["programs"] == true, &mut job)?;
            *plan = None;
            return Ok(json!(file));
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
            let res = install_job(
                &catalog::locations()?,
                b,
                &selected,
                request["trusted"] == true,
                &mut job,
            )?;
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
            let text = fs::read_to_string(&paths[0]).map_err(err)?;
            let profile: Value =
                serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(err)?;
            return Ok(json!({"profile":profile,"aliases":{},"rows":[]}));
        }
        let _lock = state.ops.lock().map_err(err)?;
        *batch = None;
        let b = prepare_job(&catalog::locations()?, &paths, &mut job)?;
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
    fn prepare(loc: &Locations, paths: &[PathBuf]) -> R<Batch> {
        prepare_job(loc, paths, &mut Job::default())
    }
    fn install(loc: &Locations, batch: &Batch, selected: &[String]) -> Reply {
        install_job(loc, batch, selected, true, &mut Job::default())
    }
    fn fingerprint(root: &Path) -> R<Hashes> {
        fingerprint_job(root, &mut Job::default())
    }
    fn export(loc: &Locations, items: &Catalog, profile: &Value, full: bool) -> R<PathBuf> {
        let dir = loc.home.join("exports");
        fs::create_dir_all(&dir).map_err(err)?;
        let mut job = Job::default();
        Plan::inspect(items, profile, full, &mut job)?.write(&dir, true, &mut job)
    }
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
    #[ignore = "read a light archive from DMS_LIGHT_FIXTURE in temporary staging only"]
    fn preview_light_launch_names() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        let path = PathBuf::from(std::env::var_os("DMS_LIGHT_FIXTURE").unwrap());
        assert_eq!(extension(&path), "dmspack");
        let batch = prepare(&loc, &[path]).unwrap();
        let mut items = Catalog::new();
        for row in &batch.rows {
            assert!(row.folder.is_ascii());
            let (_, entry) = catalog::scan_one(&row.source, false, &loc, &Value::Null).unwrap();
            assert!(items.insert(row.id.clone(), entry).is_none());
        }
        let ids: Vec<String> = batch.info["profile"]["ids"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .filter(|id| id.starts_with("l:"))
            .map(|id| batch.info["aliases"][id].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(ids.len(), items.len());
        let opts = build_options(&items, &ids);
        println!("OPTIONS={opts}");
        assert!(!loc.game.join("mods").exists());
    }
    #[test]
    fn non_ascii_folder_install_preserves_title_and_reimport() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        let folder = tmp.path().join("Test——End");
        toy(&folder, " Hero ", "content");
        let batch = prepare(&loc, std::slice::from_ref(&folder)).unwrap();
        let id = batch.rows[0].id.clone();
        assert!(id.is_ascii());
        install(&loc, &batch, std::slice::from_ref(&id)).unwrap();
        let (items, _) = catalog::scan(&loc);
        assert_eq!(items[&id].launch["name"], " Hero ");
        let repeat = prepare(&loc, &[folder]).unwrap();
        assert_eq!(repeat.rows[0].id, id);
        assert_eq!(repeat.info["rows"][0]["status"], "same");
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
            "COM1",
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
    fn sample() -> Value {
        json!({"format":"dms-order","version":1,"name":"Test","ids":["l:A"],"mods":[{"id":"l:A","title":"Example","version":"1"}],"missing":[],"before":[],"groups":[],"locked":[]})
    }
    #[test]
    fn light_keeps_workshop_order_but_not_its_files() {
        let tmp = tempfile::tempdir().unwrap();
        let src = isolated(tmp.path());
        let dest = isolated(&tmp.path().join("other"));
        toy(&src.game.join("mods/A"), "Example", "local");
        toy(&src.workshop.join("51"), "Steam", "workshop");
        fs::write(src.workshop.join("51/demo.cmd"), "inert").unwrap();
        let mut profile = sample();
        profile["ids"] = json!(["s:51", "l:A"]);
        profile["mods"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"s:51","title":"Steam","version":"1"}));
        let mut job = Job::default();
        for full in [false, true] {
            let plan = Plan::inspect(&catalog::scan(&src).0, &profile, full, &mut job).unwrap();
            let info = plan.info(tmp.path()).unwrap();
            assert_eq!(info["optional"]["count"], if full { 1 } else { 0 });
            let file = plan.write(tmp.path(), true, &mut job).unwrap();
            let b = prepare(&dest, &[file]).unwrap();
            assert_eq!(b.info["profile"], profile);
            let size = info["regular"]["bytes"].as_u64().unwrap()
                + info["regular"]["metadata"].as_u64().unwrap()
                + info["optional"]["bytes"].as_u64().unwrap()
                + info["optional"]["metadata"].as_u64().unwrap();
            // 'true' in the manifest is one byte shorter than 'false'.
            assert_eq!(b.info["bytes"], size - u64::from(full));
            assert_eq!(b.rows.len(), if full { 2 } else { 1 });
            assert_eq!(b.rows.last().unwrap().id, "l:A");
            assert_eq!(b.stage.root.path().join("mods/0/demo.cmd").exists(), full);
            assert_eq!(
                fs::read(b.stage.root.path().join("mods/1/a.darkest")).unwrap(),
                b"local"
            );
            if full {
                install_job(&dest, &b, &["l:A".into()], false, &mut job).unwrap();
                assert!(!dest.game.join("mods/Workshop-51").exists());
            }
        }
    }
    #[test]
    fn reject_bad_or_duplicate_checksums_and_unsafe_program_paths() {
        for data in [
            r#"{"one":"ok","one":"ok"}"#,
            r#"{"one":"changed"}"#,
            r#"{}"#,
            r#"{"one":"ok"} trailing"#,
        ] {
            let mut stage = Stage {
                root: tempfile::tempdir().unwrap(),
                bytes: 0,
                hashes: Default::default(),
            };
            stage.hashes.insert(
                "one".into(),
                verify::Staged {
                    hash: "ok".into(),
                    ..Default::default()
                },
            );
            stage
                .hashes
                .insert("checksums.json".into(), Default::default());
            fs::write(stage.root.path().join("checksums.json"), data).unwrap();
            assert!(stage.verify(&mut Job::default()).is_err());
            assert!(stage
                .put(
                    "mods/0/../bad.bat",
                    &mut io::empty(),
                    0,
                    &mut Job::default()
                )
                .is_err());
        }
    }
    #[test]
    fn stop_mid_stream_and_reject_untrusted_lua() {
        struct CancelAfterChunk(Arc<job::Control>);
        impl Write for CancelAfterChunk {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0.stop.store(true, Ordering::Relaxed);
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut job = Job::new(22);
        job.phase("pack", 200000).unwrap();
        let mut left = 200000;
        let mut writer = CancelAfterChunk(job.control.clone());
        assert_eq!(
            pipe(
                &mut io::repeat(0).take(200000),
                &mut writer,
                &mut left,
                &mut job
            )
            .unwrap_err(),
            job::CANCELLED
        );
        assert!(left < 200000 && left > 0);
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        let folder = tmp.path().join("demo");
        toy(&folder, "Demo", "old");
        fs::write(folder.join("script.LUA"), "inert").unwrap();
        let batch = prepare(&loc, &[folder]).unwrap();
        assert_eq!(
            install_job(&loc, &batch, &["l:demo".into()], false, &mut Job::default()).unwrap_err(),
            TRUST_ERROR
        );
        assert!(!loc.game.join("mods/demo").exists());
    }

    #[test]
    #[ignore = "1001 isolated mods and many temporary files"]
    fn many_mods_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let src = isolated(tmp.path());
        let dest = isolated(&tmp.path().join("dest"));
        let mut ids = vec![];
        let mut mods = vec![];
        for n in 0..1001 {
            let name = format!("Example-{n}");
            toy(&src.game.join("mods").join(&name), &name, "data");
            ids.push(format!("l:{name}"));
            mods.push(json!({"id":ids.last(),"title":name,"version":"1"}));
        }
        let mut profile = sample();
        profile["ids"] = json!(ids);
        profile["mods"] = json!(mods);
        let file = export(&src, &catalog::scan(&src).0, &profile, true).unwrap();
        let b = prepare(&dest, &[file]).unwrap();
        assert_eq!(b.rows.len(), 1001);
        install(&dest, &b, &ids).unwrap();
        assert_eq!(catalog::scan(&dest).0.len(), 1001);
    }
    #[test]
    fn programs_require_two_choices_and_a_verified_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        let dest = isolated(&tmp.path().join("other"));
        let root = loc.game.join("mods/A");
        toy(&root, "Example", "hello");
        fs::create_dir(root.join("localization")).unwrap();
        for name in [
            "localization/localization.BaT",
            "tool.exe",
            "copy.dll",
            "build.ps1",
            "upload.lnk",
            "site.url",
        ] {
            fs::write(root.join(name), b"inert fixture").unwrap();
        }
        let mut job = Job::default();
        let plan = Plan::inspect(&catalog::scan(&loc).0, &sample(), false, &mut job).unwrap();
        let info = plan.info(tmp.path()).unwrap();
        assert_eq!(info["regular"]["count"], 2);
        assert_eq!(info["optional"]["count"], 4);
        assert!(info["examples"]
            .as_array()
            .unwrap()
            .contains(&json!("Example · localization/localization.BaT")));
        let dir = tmp.path().join("custom");
        fs::create_dir(&dir).unwrap();
        let file = plan.write(&dir, false, &mut job).unwrap();
        let b = prepare(&dest, &[file]).unwrap();
        assert!(!b.rows[0].trusted_only);
        assert_eq!(b.rows[0].digest.len(), 2);
        let file = plan.write(&dir, true, &mut job).unwrap();
        let b = prepare(&dest, &[file]).unwrap();
        assert_eq!(b.rows[0].digest.len(), 6);
        assert_eq!(b.info["rows"][0]["programCount"], 4);
        let ids = ["l:A".into()];
        assert_eq!(
            install_job(&dest, &b, &ids, false, &mut job).unwrap_err(),
            TRUST_ERROR
        );
        assert!(!dest.game.join("mods/A").exists());
        let bat = "localization/localization.BaT";
        fs::write(b.rows[0].source.join(bat), b"other fixture").unwrap();
        assert!(install_job(&dest, &b, &ids, true, &mut job).is_err());
        assert!(!dest.game.join("mods/A").exists());
        fs::write(b.rows[0].source.join(bat), b"inert fixture").unwrap();
        install_job(&dest, &b, &ids, true, &mut job).unwrap();
        assert_eq!(
            fs::read(dest.game.join("mods/A").join(bat)).unwrap(),
            b"inert fixture"
        );
    }

    #[test]
    fn limits_cancellation_and_preflight_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = isolated(tmp.path());
        let root = loc.game.join("mods/A");
        toy(&root, "Example", "hello");
        let mut job = Job::default();
        let plan = Plan::inspect(&catalog::scan(&loc).0, &sample(), true, &mut job).unwrap();
        let dir = tmp.path().join("out");
        fs::create_dir(&dir).unwrap();
        job.control.stop.store(true, Ordering::Relaxed);
        assert_eq!(
            plan.write(&dir, false, &mut job).unwrap_err(),
            job::CANCELLED
        );
        assert!(fs::read_dir(&dir).unwrap().next().is_none());
        job.control.stop.store(false, Ordering::Relaxed);
        fs::write(root.join("new.bat"), b"fixture").unwrap();
        assert!(plan.write(&dir, true, &mut job).is_err());
        assert!(fs::read_dir(&dir).unwrap().next().is_none());
        let stage = Stage {
            root: tempfile::tempdir().unwrap(),
            bytes: 0,
            hashes: Default::default(),
        };
        stage.reserve(0, &mut job).unwrap();
        assert!(stage.reserve(u128::MAX, &mut job).is_err());
        assert!(job::space(&dir, u64::MAX).is_err());
        let mut left = 1;
        assert_eq!(
            pipe(&mut &b"ab"[..], &mut io::sink(), &mut left, &mut job).unwrap_err(),
            INVALID
        );
    }

    #[test]
    #[ignore = "ZIP64 entry count and streaming checksums, no million-file extraction"]
    fn many_small_entries() {
        let mut stage = Stage {
            root: tempfile::tempdir().unwrap(),
            bytes: 0,
            hashes: Default::default(),
        };
        let mut job = Job::default();
        let file = stage.root.path().join("many.zip");
        let mut zip = ZipWriter::new(io::BufWriter::new(File::create(&file).unwrap()));
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let hash = format!("{:x}", Sha256::digest(b"x"));
        for i in 0..200_001 {
            zip.start_file(format!("mods/0/{i}.txt"), opt).unwrap();
            zip.write_all(b"x").unwrap();
        }
        drop(zip.finish().unwrap());
        let mut archive = ZipArchive::new(File::open(file).unwrap()).unwrap();
        assert_eq!(archive.len(), 200_001);
        stage
            .reserve(archive.decompressed_size().unwrap(), &mut job)
            .unwrap();
        let mut body = String::new();
        archive
            .by_index(200_000)
            .unwrap()
            .read_to_string(&mut body)
            .unwrap();
        assert_eq!(body, "x");
        drop(archive);
        let sums = stage.root.path().join("checksums.json");
        let mut out = io::BufWriter::new(File::create(&sums).unwrap());
        write!(out, "{{").unwrap();
        for i in 0..1_000_001 {
            let name = format!("mods/0/{i}.txt");
            if i != 0 {
                write!(out, ",").unwrap();
            }
            write!(out, "\"{name}\":\"{hash}\"").unwrap();
            stage.hashes.insert(
                name,
                verify::Staged {
                    len: 1,
                    hash: hash.clone(),
                    verified: false,
                },
            );
        }
        write!(out, "}}").unwrap();
        drop(out);
        let len = fs::metadata(sums).unwrap().len();
        assert!(len > 64_000_000);
        stage
            .hashes
            .insert("checksums.json".into(), Default::default());
        stage.verify(&mut job).unwrap();
        println!(
            "Checked 200001 ZIP entries, {} checksums, {len} bytes",
            stage.hashes.len()
        );
    }

    #[test]
    #[ignore = "16 GiB ZIP64 round trip, needs 56 GiB free in the temporary directory"]
    fn large_zip64_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        job::space(tmp.path(), 56 << 30).unwrap();
        let loc = isolated(tmp.path());
        let dest = isolated(&tmp.path().join("receiver"));
        let root = loc.game.join("mods/A");
        toy(&root, "Example", "hello");
        let seed = root.join("0.bank");
        File::create(&seed)
            .unwrap()
            .set_len((4u64 << 30) + 1)
            .unwrap();
        for i in 1..4 {
            fs::hard_link(&seed, root.join(format!("{i}.bank"))).unwrap()
        }
        // Preflight an aggregate above 128 GiB without copying 128 GiB of data.
        let mut items = catalog::scan(&loc).0;
        let mut large = sample();
        let mut ids = vec!["l:A".to_string()];
        for i in 1..9 {
            let mut e = items["l:A"].clone();
            let id = format!("l:Extra{i}");
            e.record["title"] = json!(id);
            items.insert(id.clone(), e);
            ids.push(id);
        }
        large["ids"] = json!(ids);
        let info = Plan::inspect(&items, &large, true, &mut Job::default())
            .unwrap()
            .info(tmp.path())
            .unwrap();
        assert!(info["regular"]["bytes"].as_u64().unwrap() > 128u64 << 30);
        let start = std::time::Instant::now();
        let file = export(&loc, &catalog::scan(&loc).0, &sample(), true).unwrap();
        let size = fs::metadata(&file).unwrap().len();
        assert!(size > 16 << 30);
        println!("export {size} bytes after {:?}", start.elapsed());
        let b = prepare(&dest, &[file]).unwrap();
        println!("verified {:?} after {:?}", b.info["bytes"], start.elapsed());
        assert_eq!(b.rows[0].digest.len(), 6);
        install(&dest, &b, &["l:A".into()]).unwrap();
        let installed = dest.game.join("mods/A");
        for i in 0..4 {
            assert_eq!(
                fs::metadata(installed.join(format!("{i}.bank")))
                    .unwrap()
                    .len(),
                (4u64 << 30) + 1
            );
        }
        assert_eq!(fs::read(installed.join("a.darkest")).unwrap(), b"hello");
        println!("installed after {:?}", start.elapsed());
    }

    #[test]
    fn duplicate_titles_keep_both_mods_and_extras_without_mutating_sources() {
        let temp = tempfile::tempdir().unwrap();
        let src = isolated(temp.path());
        let dst = isolated(&temp.path().join("recipient"));
        let a = src.game.join("mods/A");
        let b = src.game.join("mods/B");
        toy(&a, "Example", "first");
        toy(&b, "Example", "second");
        let project="\u{feff}<project>\n<Title><![CDATA[Example]]></Title><!--keep--><Other>extra</Other></project>";
        fs::write(b.join("project.xml"), project).unwrap();
        toy(&b.join("backup/test"), "Old", "variant");
        fs::write(b.join("bonus.zip"), b"opaque zip").unwrap();
        fs::write(b.join("extra.url"), b"shortcut").unwrap();
        fs::write(b.join("extra.txt"), b"extra").unwrap();
        let mut p = sample();
        p["ids"] = json!(["l:A", "l:B", "l:Missing", "s:404"]);
        p["missing"] = json!(["Not here"]);
        p["mods"].as_array_mut().unwrap().extend([
            json!({"id":"l:B","title":"Example","version":"1"}),
            json!({"id":"l:Missing","title":"Missing","version":"1"}),
            json!({"id":"s:404","title":"Unsubscribed","version":"1"}),
        ]);
        let mut job = Job::default();
        let plan = Plan::inspect(&catalog::scan(&src).0, &p, true, &mut job).unwrap();
        let info = plan.info(temp.path()).unwrap();
        assert_eq!(info["duplicates"].as_array().unwrap().len(), 2);
        assert_eq!(
            info["unavailable"],
            json!(["l:Missing", "s:404", "Not here"])
        );
        let file = plan.write(temp.path(), false, &mut job).unwrap();
        let batch = prepare(&dst, std::slice::from_ref(&file)).unwrap();
        assert_eq!(batch.info["profile"], p);
        assert_eq!(batch.rows.len(), 2);
        assert_eq!(batch.info["rows"][1]["title"], "Example [B]");
        assert_eq!(batch.info["aliases"]["l:B"], "l:B");
        let ids = vec!["l:A".into(), "l:B".into()];
        install(&dst, &batch, &ids).unwrap();
        let mods = dst.game.join("mods");
        assert_eq!(fs::read(mods.join("B/bonus.zip")).unwrap(), b"opaque zip");
        assert_eq!(
            fs::read(mods.join("B/backup/test/a.darkest")).unwrap(),
            b"variant"
        );
        assert!(!mods.join("B/extra.url").exists());
        assert_eq!(fs::read(mods.join("B/extra.txt")).unwrap(), b"extra");
        assert_eq!(fs::read_to_string(b.join("project.xml")).unwrap(), project);
        assert_eq!(
            fs::read_to_string(mods.join("B/project.xml")).unwrap(),
            project.replace("<![CDATA[Example]]>", "Example [B]")
        );
        let items = catalog::scan(&dst).0;
        assert!(checks::identity(&items, &ids).is_empty());
        assert_eq!(
            build_options(&items, &ids)["mods"]
                .as_array()
                .unwrap()
                .len(),
            ids.len()
        );
        let again = prepare(&dst, &[file]).unwrap();
        assert!(again.info["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["status"] == "same"));
    }

    #[test]
    fn nested_raw_projects_and_duplicate_folders_use_unique_names_and_require_trust() {
        let temp = tempfile::tempdir().unwrap();
        let loc = isolated(temp.path());
        toy(&loc.game.join("mods/Same"), "Existing", "keep");
        let zip = zipped(
            temp.path(),
            &[
                (
                    "one/Same/project.xml",
                    "<x><Title>First &amp; Last</Title></x>",
                ),
                (
                    "two/Same/project.xml",
                    "<x><Title>First &amp; Last</Title></x>",
                ),
                ("one/Same/old/project.xml", "<x><Title>Backup</Title></x>"),
                ("one/Same/old/variant.bat", "inert"),
                ("two/Same/readme.7z", "opaque"),
            ],
        );
        let batch = prepare(&loc, std::slice::from_ref(&zip)).unwrap();
        assert_eq!(batch.rows.len(), 2);
        let ids: Vec<_> = batch.rows.iter().map(|row| row.id.clone()).collect();
        assert_eq!(ids, ["l:Same-2", "l:Same-3"]);
        assert_eq!(
            install_job(&loc, &batch, &ids, false, &mut Job::default()).unwrap_err(),
            TRUST_ERROR
        );
        install(&loc, &batch, &ids).unwrap();
        assert_eq!(
            fs::read(loc.game.join("mods/Same/a.darkest")).unwrap(),
            b"keep"
        );
        let items = catalog::scan(&loc).0;
        assert_eq!(items["l:Same-3"].record["title"], "First & Last [Same-3]");
        assert!(checks::identity(&items, &ids).is_empty());
        let again = prepare(&loc, &[zip]).unwrap();
        assert!(again.info["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["status"] == "same"));
    }
}
