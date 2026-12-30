use crate::*;
use sha2::{Digest, Sha256};
use std::os::windows::fs::MetadataExt;
use std::time::{SystemTime, UNIX_EPOCH};
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
pub fn plain(p: &Path) -> Result<(), String> {
    let meta = p.symlink_metadata().map_err(err)?;
    if meta.file_attributes() & 0x400 != 0 {
        return Err("不支持重解析点或符号链接".into());
    }
    Ok(())
}
pub fn free(p: &Path) -> Result<bool, String> {
    if !p.try_exists().map_err(err)? {
        return Ok(true);
    }
    plain(p)?;
    Ok(fs::read_dir(p).map_err(err)?.next().is_none())
}
pub(crate) fn number(b: &[u8], pos: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(pos..pos.checked_add(4)?)?.try_into().ok()?) as usize)
}
// The list remains readable when an unfamiliar options block cannot be edited.
pub fn read_dson(b: &[u8]) -> Option<Value> {
    if number(b, 0)? != 0xb101 || number(b, 8)? != 64 {
        return None;
    }
    let (count, table, data) = (number(b, 44)?, number(b, 48)?, number(b, 60)?);
    if count > 150000 || table + count * 12 != data || data + number(b, 56)? != b.len() {
        return None;
    }
    let mut estate = None;
    let mut date = None;
    let mut mode = None;
    let mut in_raid = None;
    let mut dungeon = None;
    let mut elapsed = None;
    let mut mods = vec![];
    let mut pending = None;
    let mut in_mods = false;
    let mut seen = false;
    for n in 0..count {
        let idx = table + 12 * n;
        let start = data + number(b, idx + 4)?;
        let stop = if n + 1 == count {
            b.len()
        } else {
            data + number(b, idx + 16)?
        };
        let len = (number(b, idx + 8)? >> 2) & 511;
        if len == 0 || start + len > stop || stop > b.len() || b.get(start + len - 1) != Some(&0) {
            return None;
        }
        let key = std::str::from_utf8(b.get(start..start + len - 1)?).ok()?;
        let val = || -> Option<String> {
            let v = (start + len + 3) & !3;
            let size = number(b, v)?;
            if size == 0 || v + 4 + size > stop || b[v + 3 + size] != 0 {
                return None;
            }
            Some(
                std::str::from_utf8(&b[v + 4..v + 3 + size])
                    .ok()?
                    .to_owned(),
            )
        };
        if key == "applied_ugcs_1_0" {
            if !seen {
                seen = true;
                in_mods = true;
            } else {
                in_mods = false
            }
            continue;
        }
        if in_mods {
            match key {
                "name" => {
                    pending = Some(val()?);
                    continue;
                }
                "source" => {
                    let source = val()?;
                    let name = pending.take()?;
                    mods.push(json!({"name":name,"source":source}));
                    continue;
                }
                k if k.parse::<usize>().is_ok() => continue,
                _ => in_mods = false,
            }
        }
        match key {
            "estatename" => estate = val(),
            "game_mode" => mode = val(),
            "date_time" => date = val(),
            "inraid" if stop == start + len + 1 => {
                in_raid = match b[stop - 1] {
                    0 => Some(false),
                    1 => Some(true),
                    _ => None,
                }
            }
            "raiddungeon" => dungeon = val(),
            "totalelapsed" if ((start + len + 3) & !3) + 4 == stop => {
                let seconds = f32::from_le_bytes(b[stop - 4..stop].try_into().ok()?);
                if seconds.is_finite() && seconds >= 0.0 {
                    elapsed = Some(seconds as u64);
                }
            }
            _ => {}
        }
    }
    if pending.is_some() {
        return None;
    }
    Some(json!({"estate":estate?,"date":date,"mode":mode,"mods":mods,
        "inRaid":in_raid,"dungeon":dungeon,"elapsed":elapsed,"rules":campaign::inspect(b)}))
}
// Game-created snapshots and persistent dungeon state live below the slot root.
// Keep one traversal contract for hashing, copying and verified removal.
struct SlotEntry {
    name: PathBuf,
    directory: bool,
    len: u64,
}
fn contents(root: &Path) -> Result<Vec<SlotEntry>, String> {
    plain(root)?;
    let mut entries = Vec::new();
    for item in walkdir::WalkDir::new(root).min_depth(1).sort_by_file_name() {
        let item = item.map_err(err)?;
        // Check junctions as well as symlinks before WalkDir descends.
        plain(item.path())?;
        let meta = item.metadata().map_err(err)?;
        if !meta.is_dir() && (!meta.is_file() || meta.len() > 100_000_000) {
            return Err("槽位包含异常文件，停止操作".into());
        }
        entries.push(SlotEntry {
            name: item.path().strip_prefix(root).map_err(err)?.to_owned(),
            directory: meta.is_dir(),
            len: meta.len(),
        });
    }
    Ok(entries)
}
fn fingerprint(dir: &Path) -> Result<String, String> {
    let entries = contents(dir)?;
    let nested = entries.iter().any(|e| e.directory);
    let mut hash = Sha256::new();
    // Preserve the on-disk manifest digest for existing flat backups.
    if nested {
        hash.update(b"\0DMS-tree-v1");
    }
    for entry in entries {
        let name = entry.name.as_os_str().as_encoded_bytes();
        if nested {
            hash.update([u8::from(entry.directory)]);
            hash.update((name.len() as u64).to_le_bytes());
        }
        hash.update(name);
        if !entry.directory {
            hash.update(entry.len.to_le_bytes());
            hash.update(fs::read(dir.join(entry.name)).map_err(err)?);
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}
pub fn slot(loc: &Locations, index: usize) -> Result<PathBuf, String> {
    if index > 8 {
        return Err("仅支持战役槽 1–9".into());
    }
    if loc.account == 0 || !loc.steam.is_absolute() || !loc.steam.is_dir() {
        return Err("Steam 账号或云存档目录不可用".into());
    }
    plain(&loc.steam)?;
    Ok(loc.steam.join(format!("profile_{index}")))
}
pub fn describe(dir: &Path) -> Result<Value, String> {
    if free(dir)? {
        return Ok(json!({"token":"empty","empty":true,"mods":[]}));
    }
    let token = fingerprint(dir)?;
    let bytes = match fs::read(dir.join("persist.game.json")) {
        Ok(bytes) => bytes,
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && [
                    "roster",
                    "estate",
                    "raid",
                    "map",
                    "upgrades",
                    "loading_screen",
                    "progression",
                ]
                .iter()
                .any(|key| dir.join(format!("persist.{key}.json")).is_file()) =>
        {
            Vec::new()
        }
        Err(e) => return Err(err(e)),
    };
    let mut meta = read_dson(&bytes).unwrap_or_else(|| {
        // An interrupted opening has no trustworthy applied mod list. Preserve
        // the whole slot for recovery, never treat it as a normal empty loadout.
        let v =
            serde_json::from_slice::<Value>(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
                .unwrap_or_default();
        let data = &v["data"];
        let opening =
            v["version"] == 2 && data["estatename"].is_string() && data["inraid"].is_boolean();
        json!({"recovery": if opening {"opening"} else {"unknown"},
            "estate":if opening {data["estatename"].as_str()} else {None},
            "mode":data["game_mode"].as_str(),"mods":[]})
    });
    meta["token"] = json!(token);
    Ok(meta)
}
fn archive(loc: &Locations, index: usize) -> PathBuf {
    loc.home
        .join("backups")
        .join(format!("steam-{}", loc.account))
        .join(index.to_string())
}
fn copies(loc: &Locations, index: usize) -> Vec<Value> {
    let mut all = vec![];
    for f in fs::read_dir(archive(loc, index))
        .into_iter()
        .flatten()
        .flatten()
    {
        if let Ok(key) = f.file_name().to_string_lossy().parse::<u64>() {
            if f.file_name().to_str() != Some(key.to_string().as_str()) {
                continue;
            }
            if let Some(mut meta) =
                catalog::json_file(&f.path().join("manifest.json")).filter(Value::is_object)
            {
                meta["key"] = json!(key);
                all.push(meta)
            }
        }
    }
    all.sort_by_key(|v| std::cmp::Reverse(v["key"].as_u64()));
    all
}
fn weeks(dir: &Path) -> Option<usize> {
    let path = dir.join("persist.campaign_log.json");
    plain(&path).ok()?;
    if fs::metadata(&path).ok()?.len() > 16_000_000 {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let fields = campaign::fields(&bytes)?;
    let f = fields.iter().find(|f| f.key == "total_weeks")?;
    let start = (f.payload + 3) & !3;
    (start + 4 == f.stop)
        .then(|| number(&bytes, start))
        .flatten()
        .filter(|n| *n < 1_000_000)
}
pub fn summary(loc: &Locations, i: usize) -> Option<Value> {
    let dir = slot(loc, i).ok()?;
    let mut v = describe(&dir).unwrap_or_else(|e| json!({"error":e,"token":"","mods":[]}));
    v["index"] = json!(i);
    v["steam"] = json!(true);
    v["backups"] = json!(copies(loc, i));
    if v["estate"].is_string() && v["recovery"].is_null() {
        v["weeks"] = json!(weeks(&dir));
    }
    Some(v)
}
pub fn list(loc: &Locations) -> Vec<Value> {
    (0..9).filter_map(|i| summary(loc, i)).collect()
}
fn copy_contents(src: &Path, dst: &Path) -> Result<(), String> {
    for entry in contents(src)? {
        let target = dst.join(&entry.name);
        if entry.directory {
            fs::create_dir(target).map_err(err)?;
        } else {
            fs::copy(src.join(entry.name), target).map_err(err)?;
        }
    }
    Ok(())
}
pub fn verify(dir: &Path, token: &str) -> Result<Value, String> {
    let meta = describe(dir)?;
    if token.is_empty() || meta["token"] != token {
        return Err("存档已变化，请重新扫描".into());
    }
    Ok(meta)
}
pub fn backup(loc: &Locations, i: usize, token: &str) -> Result<u64, String> {
    save_copy(loc, i, token, "manual")
}
pub fn automatic(loc: &Locations, i: usize, token: &str) -> Result<u64, String> {
    let key = save_copy(loc, i, token, "automatic")?;
    if let Some(keep @ (5 | 10 | 20 | 50)) =
        catalog::json_file(&loc.home.join("studio.json")).and_then(|v| v["autoBackups"].as_u64())
    {
        // Retention is opt-in. Cleanup failure must not invalidate the new backup.
        let _ = prune(loc, i, keep as usize, key);
    }
    Ok(key)
}
fn prune(loc: &Locations, i: usize, keep: usize, newest: u64) -> Result<(), String> {
    let base = archive(loc, i);
    for dir in base.ancestors().take(4) {
        plain(dir)?;
    }
    let mut count = 0;
    for meta in copies(loc, i) {
        if meta["kind"] != "automatic" || !meta["recovery"].is_null() {
            continue;
        }
        let Some(key) = meta["key"].as_u64() else {
            continue;
        };
        if key > newest {
            continue;
        }
        let dst = base.join(key.to_string());
        let manifest = dst.join("manifest.json");
        let data = dst.join("data");
        if plain(&dst).is_err() || plain(&manifest).is_err() || plain(&data).is_err() {
            continue;
        }
        let Some(token) = meta["token"].as_str() else {
            continue;
        };
        if count == 0 && key != newest {
            return Ok(());
        }
        if count < keep {
            count += 1;
            continue;
        }
        if !fs::read_dir(&dst).map_err(err)?.all(|x| {
            x.is_ok_and(|f| matches!(f.file_name().to_str(), Some("data" | "manifest.json")))
        }) {
            continue;
        }
        if !catalog::json_file(&manifest).is_some_and(|current| {
            current["kind"] == "automatic"
                && current["recovery"].is_null()
                && current["token"] == token
        }) || verify(&data, token).is_err()
        {
            continue;
        }
        let entries = contents(&data)?;
        if fingerprint(&data)? != token {
            continue;
        }
        for entry in entries.into_iter().rev() {
            let file = data.join(entry.name);
            plain(&file)?;
            if entry.directory {
                fs::remove_dir(file)
            } else {
                fs::remove_file(file)
            }
            .map_err(err)?;
        }
        fs::remove_dir(data).map_err(err)?;
        fs::remove_file(manifest).map_err(err)?;
        fs::remove_dir(dst).map_err(err)?;
    }
    Ok(())
}
fn save_copy(loc: &Locations, i: usize, token: &str, kind: &str) -> Result<u64, String> {
    let src = slot(loc, i)?;
    let mut meta = verify(&src, token)?;
    meta["kind"] = json!(kind);
    if token == "empty" {
        return Err("空槽无需备份".into());
    }
    let key = now();
    let base = archive(loc, i);
    fs::create_dir_all(&base).map_err(err)?;
    let dst = base.join(key.to_string());
    fs::create_dir(&dst).map_err(err)?;
    fs::create_dir(dst.join("data")).map_err(err)?;
    copy_contents(&src, &dst.join("data"))?;
    if fingerprint(&dst.join("data"))? != token || fingerprint(&src)? != token {
        return Err("复制过程中存档发生变化".into());
    }
    fs::write(dst.join("manifest.json"), meta.to_string()).map_err(err)?;
    Ok(key)
}
// Never free a slot until a verified, restorable copy exists outside Steam.
pub fn remove_campaign(loc: &Locations, i: usize, token: &str) -> Result<(), String> {
    let path = slot(loc, i)?;
    let key = save_copy(loc, i, token, "protected")?;
    let copy = archive(loc, i).join(key.to_string());
    let manifest = catalog::json_file(&copy.join("manifest.json")).ok_or("备份记录无效")?;
    if manifest["token"] != token {
        return Err("备份校验失败".into());
    }
    let data = copy.join("data");
    verify(&data, token)?;
    let files = contents(&data)?;
    let staged = loc.steam.join(format!(".studio-remove-{i}-{key}"));
    idle()?;
    verify(&path, token)?;
    fs::rename(&path, &staged).map_err(err)?;
    if let Err(e) = verify(&staged, token) {
        if path.exists() || fs::rename(&staged, &path).is_err() {
            return Err(format!("存档发生变化，原档保留在 {}", staged.display()));
        }
        return Err(e);
    }
    // Only unlink files already included in the verified backup.
    for entry in files.into_iter().rev() {
        let target = staged.join(entry.name);
        plain(&target)?;
        if entry.directory {
            fs::remove_dir(target)
        } else {
            fs::remove_file(target)
        }
        .map_err(|e| format!("已备份并移出槽位，清理临时文件失败，请重新扫描：{e}"))?;
    }
    fs::remove_dir(staged).map_err(err)
}
pub fn restore(loc: &Locations, i: usize, token: &str, key: u64) -> Result<(), String> {
    slot(loc, i)?;
    let src = archive(loc, i).join(key.to_string());
    plain(&src)?;
    let meta = catalog::json_file(&src.join("manifest.json")).ok_or("备份记录无效")?;
    let digest = meta["token"].as_str().ok_or("备份缺少校验值")?;
    verify(&src.join("data"), digest)?;
    replace_slot(loc, i, token, &src.join("data"), digest, |_| Ok(()))
}
pub fn replace_slot(
    loc: &Locations,
    i: usize,
    token: &str,
    src: &Path,
    digest: &str,
    prepare: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let path = slot(loc, i)?;
    verify(&path, token)?;
    if token != "empty" {
        save_copy(loc, i, token, "protected")?;
    }
    let parent = path.parent().ok_or("槽位路径无效")?;
    fs::create_dir_all(parent).map_err(err)?;
    let stage = parent.join(format!(".studio-stage-{i}-{}", now()));
    let old = parent.join(format!(".studio-previous-{i}-{}", now()));
    // Cleanup must never operate on a pre-existing directory.
    fs::create_dir(&stage).map_err(err)?;
    let res = (|| {
        copy_contents(src, &stage)?;
        verify(&stage, digest)?;
        prepare(&stage)?;
        verify(&path, token)?;
        let existed = path.exists();
        if existed {
            fs::rename(&path, &old).map_err(err)?;
            if let Err(e) = verify(&old, token) {
                fs::rename(&old, &path)
                    .map_err(|_| format!("存档发生变化，原档保留在 {}", old.display()))?;
                return Err(e);
            }
        }
        if let Err(e) = fs::rename(&stage, &path) {
            if existed {
                fs::rename(&old, &path)
                    .map_err(|_| format!("恢复中断，原档保留在 {}", old.display()))?;
            }
            return Err(err(e));
        }
        if existed {
            if let Err(e) = fs::remove_dir_all(&old) {
                return Err(format!("已恢复，旧副本清理失败 {e}"));
            }
        }
        Ok(())
    })();
    if stage.exists() {
        let _ = fs::remove_dir_all(&stage);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Vec<u8> {
        let mut data = vec![];
        let mut table = vec![];
        for (k, v) in [
            ("estatename", "测试庄园"),
            ("inraid", ""),
            ("raiddungeon", "tutorial"),
            ("totalelapsed", ""),
            ("applied_ugcs_1_0", ""),
            ("0", ""),
            ("name", "777"),
            ("source", "Steam"),
            ("persistent_ugcs", ""),
            ("applied_ugcs_1_0", ""),
            ("0", ""),
            ("name", "777"),
            ("source", "Steam"),
        ] {
            table.extend_from_slice(&0u32.to_le_bytes());
            table.extend_from_slice(&(data.len() as u32).to_le_bytes());
            table.extend_from_slice(&(((k.len() + 1) as u32) << 2).to_le_bytes());
            data.extend_from_slice(k.as_bytes());
            data.push(0);
            if k == "inraid" {
                data.push(1);
            }
            if k == "totalelapsed" {
                while data.len() % 4 != 0 {
                    data.push(0)
                }
                data.extend_from_slice(&123.8_f32.to_le_bytes());
            }
            if !v.is_empty() {
                while data.len() % 4 != 0 {
                    data.push(0)
                }
                data.extend_from_slice(&((v.len() + 1) as u32).to_le_bytes());
                data.extend_from_slice(v.as_bytes());
                data.push(0)
            }
        }
        let mut b = vec![0; 64];
        for (p, v) in [
            (0, 0xb101),
            (8, 64),
            (44, table.len() / 12),
            (48, 64),
            (56, data.len()),
            (60, 64 + table.len()),
        ] {
            b[p..p + 4].copy_from_slice(&(v as u32).to_le_bytes())
        }
        b.extend(table);
        b.extend(data);
        b
    }
    #[test]
    fn parse_and_reject_corruption() {
        let b = example();
        let m = read_dson(&b).unwrap();
        assert_eq!(m["estate"], "测试庄园");
        assert_eq!(m["inRaid"], true);
        assert_eq!(m["dungeon"], "tutorial");
        assert_eq!(m["elapsed"], 123);
        assert_eq!(m["mods"].as_array().unwrap().len(), 1);
        for cut in 0..b.len() {
            assert!(read_dson(&b[..cut]).is_none())
        }
    }
    #[test]
    fn nested_snapshot_is_not_a_campaign_or_free_space() {
        let root =
            std::env::temp_dir().join(format!("dms-snapshot-{}-{}", std::process::id(), now()));
        let nested = root.join("backup/previous");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("persist.game.json"), example()).unwrap();
        assert!(!free(&root).unwrap());
        assert!(describe(&root).is_err());
        fs::write(root.join("persist.game.json"), example()).unwrap();
        let token = fingerprint(&root).unwrap();
        fs::create_dir(nested.join("empty")).unwrap();
        assert!(verify(&root, &token).is_err());
        // Windows hosts without developer mode may lack symlink privileges.
        let link = nested.join("link");
        if std::os::windows::fs::symlink_dir(&root, &link).is_ok() {
            assert!(fingerprint(&root).is_err());
            fs::remove_dir(&link).unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn remove_only_verified_steam_slot_then_restore() {
        let h = std::env::temp_dir().join(format!("dms-remove-{}-{}", std::process::id(), now()));
        let loc = Locations {
            steam: h.join("remote"),
            home: h.join("studio"),
            account: 77,
            ..Default::default()
        };
        fs::create_dir_all(&loc.steam).unwrap();
        for i in [0, 1] {
            let path = slot(&loc, i).unwrap();
            fs::create_dir(&path).unwrap();
            fs::write(path.join("persist.game.json"), example()).unwrap();
        }
        let target = slot(&loc, 0).unwrap();
        let token = fingerprint(&target).unwrap();
        assert_eq!(list(&loc).len(), 9);
        assert!(list(&loc).iter().all(|x| x["steam"] == true));
        assert!(remove_campaign(&loc, 9, &token).is_err());
        assert!(remove_campaign(&loc, 2, "empty").is_err());
        fs::write(target.join("persist.estate.json"), "more").unwrap();
        assert!(remove_campaign(&loc, 0, &token).is_err());
        for folder in [
            "backup",
            "plot_crimson_court_1/进度",
            "plot_crimson_court_2",
        ] {
            fs::create_dir_all(target.join(folder)).unwrap();
        }
        fs::write(
            target.join("backup/persist.game.json"),
            b"not the main save",
        )
        .unwrap();
        let raid = "plot_crimson_court_1/进度/persist.raid.json";
        fs::write(target.join(raid), b"raid 1").unwrap();
        let stale = fingerprint(&target).unwrap();
        fs::write(target.join(raid), b"raid 2").unwrap();
        assert!(remove_campaign(&loc, 0, &stale).is_err());
        let current = fingerprint(&target).unwrap();
        fs::write(&loc.home, b"block backup").unwrap();
        assert!(remove_campaign(&loc, 0, &current).is_err());
        assert_eq!(fingerprint(&target).unwrap(), current);
        fs::remove_file(&loc.home).unwrap();
        remove_campaign(&loc, 0, &current).unwrap();
        assert!(free(&target).unwrap());
        assert_eq!(fingerprint(&slot(&loc, 1).unwrap()).unwrap(), token);
        let key = list(&loc)[0]["backups"][0]["key"].as_u64().unwrap();
        restore(&loc, 0, "empty", key).unwrap();
        assert_eq!(fingerprint(&target).unwrap(), current);
        assert!(target.join("plot_crimson_court_2").is_dir());
        assert_eq!(fs::read(target.join(raid)).unwrap(), b"raid 2");
        fs::write(
            archive(&loc, 0)
                .join(key.to_string())
                .join("data")
                .join(raid),
            b"broken",
        )
        .unwrap();
        assert!(restore(&loc, 0, &current, key).is_err());
        assert_eq!(fingerprint(&target).unwrap(), current);
        fs::remove_dir_all(h).unwrap();
    }
    #[test]
    fn interrupted_opening_can_be_archived_cleared_and_restored() {
        let h = std::env::temp_dir().join(format!("studio-recovery-{}", now()));
        let loc = Locations {
            steam: h.join("remote"),
            home: h.join("studio"),
            account: 8,
            ..Default::default()
        };
        let p = loc.steam.join("profile_0");
        fs::create_dir_all(&p).unwrap();
        let bytes = json!({"version":2,"data":{"estatename":"重试","inraid":true}}).to_string();
        fs::write(p.join("persist.game.json"), &bytes).unwrap();
        fs::write(p.join("persist.roster.json"), "partial").unwrap();
        let meta = describe(&p).unwrap();
        assert_eq!(meta["recovery"], "opening");
        assert_eq!(meta["estate"], "重试");
        remove_campaign(&loc, 0, meta["token"].as_str().unwrap()).unwrap();
        let key = list(&loc)[0]["backups"][0]["key"].as_u64().unwrap();
        restore(&loc, 0, "empty", key).unwrap();
        assert_eq!(describe(&p).unwrap(), meta);
        fs::write(p.join("persist.game.json"), "{").unwrap();
        assert_eq!(describe(&p).unwrap()["recovery"], "unknown");
        assert!(verify(&p, meta["token"].as_str().unwrap()).is_err());
        fs::remove_file(p.join("persist.game.json")).unwrap();
        let partial = describe(&p).unwrap();
        assert_eq!(partial["recovery"], "unknown");
        assert_ne!(partial["token"], "empty");
        fs::remove_dir_all(h).unwrap();
    }
    #[test]
    fn retains_protected_manual_and_legacy_copies() {
        let h = std::env::temp_dir().join(format!("studio-keep-{}", now()));
        let l = Locations {
            home: h.join("local"),
            steam: h.join("remote"),
            account: 7,
            ..Default::default()
        };
        let p = l.steam.join("profile_0");
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("persist.game.json"), example()).unwrap();
        let token = fingerprint(&p).unwrap();
        let mut keys = vec![];
        for kind in [
            "automatic",
            "manual",
            "protected",
            "automatic",
            "automatic",
            "automatic",
            "automatic",
            "automatic",
            "automatic",
            "automatic",
        ] {
            std::thread::sleep(std::time::Duration::from_millis(3));
            keys.push(save_copy(&l, 0, &token, kind).unwrap());
        }
        let dir = |n: usize| archive(&l, 0).join(keys[n].to_string());
        let path = dir(0).join("manifest.json");
        fs::write(path, describe(&p).unwrap().to_string()).unwrap();
        fs::write(dir(3).join("data/extra.txt"), "retain").unwrap();
        let alias = archive(&l, 0).join(format!("0{}", keys[1]));
        fs::create_dir(&alias).unwrap();
        fs::copy(dir(4).join("manifest.json"), alias.join("manifest.json")).unwrap();
        assert_eq!(copies(&l, 0).len(), 10);
        prune(&l, 0, 5, keys[9]).unwrap();
        for n in 0..10 {
            assert_eq!(dir(n).exists(), n != 4);
        }
        std::thread::sleep(std::time::Duration::from_millis(3));
        automatic(&l, 0, &token).unwrap();
        assert!(dir(5).exists());
        fs::write(l.home.join("studio.json"), r#"{"autoBackups":5}"#).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        automatic(&l, 0, &token).unwrap();
        assert!(!dir(5).exists() && !dir(6).exists() && dir(7).exists());
        assert!((0..4).all(|n| dir(n).exists()));
        assert_eq!(fingerprint(&p).unwrap(), token);
        fs::remove_dir_all(h).unwrap();
    }
    #[test]
    fn recover_and_protect() {
        let h = std::env::temp_dir().join(format!("dms-test-{}-{}", std::process::id(), now()));
        let l = Locations {
            home: h.clone(),
            steam: h.join("remote"),
            account: 1,
            ..Default::default()
        };
        fs::create_dir_all(&l.steam).unwrap();
        let p = slot(&l, 0).unwrap();
        assert!(slot(&l, 9).is_err());
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("persist.game.json"), example()).unwrap();
        let t = fingerprint(&p).unwrap();
        let mut legacy = Sha256::new();
        legacy.update(b"persist.game.json");
        legacy.update((example().len() as u64).to_le_bytes());
        legacy.update(example());
        assert_eq!(t, format!("{:x}", legacy.finalize()));
        let k = backup(&l, 0, &t).unwrap();
        fs::write(p.join("other"), b"new").unwrap();
        assert!(restore(&l, 0, &t, k).is_err());
        let next = fingerprint(&p).unwrap();
        restore(&l, 0, &next, k).unwrap();
        assert_eq!(fingerprint(&p).unwrap(), t);
        fs::write(
            archive(&l, 0)
                .join(k.to_string())
                .join("data/persist.game.json"),
            b"bad",
        )
        .unwrap();
        assert!(restore(&l, 0, &t, k).is_err());
        assert_eq!(fingerprint(&p).unwrap(), t);
        fs::remove_dir_all(h).unwrap();
    }
}
