//! Snapshot the files shared by the portable app and the installer before migration.
use super::*;
use std::io::Write;

const VERSION: &str = env!("CARGO_PKG_VERSION");

// Studio owns these files. Large imported libraries can exceed the resource scanner's JSON limit.
pub fn settings(path: &Path) -> Option<Value> {
    let file = fs::File::open(path).ok()?;
    serde_json::from_reader(std::io::BufReader::new(file)).ok()
}

pub fn protect(root: &Path) -> Result<Option<PathBuf>, String> {
    let prefs = root.join("studio.json");
    let backup = root.join("upgrades").join(format!("before-{VERSION}"));
    if prefs.try_exists().map_err(err)? {
        let data = settings(&prefs)
            .ok_or("配置已损坏，已停止写入。请检查 studio.previous.json 或 upgrades 目录")?;
        if data["version"] != 1 || !data["profiles"].is_array() {
            return Err("不兼容的配置版本，已停止写入".into());
        }
        if data["studioVersion"] != VERSION && !backup.try_exists().map_err(err)? {
            let parent = backup.parent().unwrap();
            fs::create_dir_all(parent).map_err(err)?;
            let stage = tempfile::tempdir_in(parent).map_err(err)?;
            for file in ["studio.json", "studio.previous.json", "game-path.txt"] {
                let src = root.join(file);
                if file == "studio.json" || src.try_exists().map_err(err)? {
                    let original = fs::read(&src).map_err(err)?;
                    let dst = stage.path().join(file);
                    fs::write(&dst, &original).map_err(err)?;
                    if fs::read(&dst).map_err(err)? != original {
                        return Err("升级备份校验失败".into());
                    }
                }
            }
            fs::rename(stage.path(), &backup).map_err(err)?;
        }
        if data["studioVersion"] != VERSION && settings(&backup.join("studio.json")).is_none() {
            return Err("升级备份不完整，请检查 upgrades 目录".into());
        }
    }
    Ok(backup.join("studio.json").is_file().then_some(backup))
}

#[tauri::command]
pub fn export_diagnostic(text: String) -> Result<String, String> {
    let root = home()?.join("exports");
    fs::create_dir_all(&root).map_err(err)?;
    let path = root.join(format!("diagnostic-{}.txt", saves::now()));
    let mut f = fs::File::create_new(&path).map_err(err)?;
    f.write_all(text.as_bytes()).map_err(err)?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command(async)]
pub fn workshop_status(account: u32, ids: Vec<String>) -> Reply {
    let loc = catalog::locations()?;
    if account != loc.account {
        return Err("Steam 账号已切换，请重新扫描".into());
    }
    let active = environment::active_subscriptions(&loc);
    let mut states = serde_json::Map::new();
    for id in ids {
        let num = id
            .strip_prefix("s:")
            .filter(|s| s.parse::<u64>().is_ok_and(|n| n > 0))
            .ok_or("无效的工坊 ID")?;
        let status = if active.as_ref().is_some_and(|a| !a.contains(num)) {
            "subscribe"
        } else if workshop_waiting(&loc, num) {
            "waiting"
        } else {
            "detected"
        };
        states.insert(id, json!(status));
    }
    Ok(Value::Object(states))
}

pub fn workshop_waiting(loc: &Locations, num: &str) -> bool {
    let pending = loc
        .workshop
        .parent()
        .and_then(Path::parent)
        .is_some_and(|w| w.join("downloads").join("262060").join(num).exists());
    pending || !loc.workshop.join(num).join("project.xml").is_file()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workshop_waiting_distinguishes_missing_staged_and_ready_files() {
        let tmp = tempfile::tempdir().unwrap();
        let loc = Locations {
            workshop: tmp.path().join("content/262060"),
            ..Default::default()
        };
        assert!(workshop_waiting(&loc, "123"));
        let item = loc.workshop.join("123");
        fs::create_dir_all(&item).unwrap();
        fs::write(item.join("project.xml"), "<Project/>").unwrap();
        assert!(!workshop_waiting(&loc, "123"));
        fs::create_dir_all(tmp.path().join("downloads/262060/123")).unwrap();
        assert!(workshop_waiting(&loc, "123"));
    }
    #[test]
    fn large_imported_settings_survive_reload_and_upgrade() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("studio.json");
        let mut body = r#"{"version":1,"profiles":[],"extra":""#.to_owned();
        body.push_str(&"x".repeat(16_000_001));
        body.push_str(r#""}"#);
        fs::write(&file, body.as_bytes()).unwrap();
        assert_eq!(settings(&file).unwrap()["version"], 1);
        let backup = protect(temp.path()).unwrap().unwrap();
        assert_eq!(
            fs::read(backup.join("studio.json")).unwrap(),
            body.as_bytes()
        );
    }
    #[test]
    fn snapshot_once_before_upgrading_and_refuse_damaged_config() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        assert_eq!(protect(root).unwrap(), None);
        let file = root.join("studio.json");
        let original =
            json!({"version":1,"profiles":[{"name":"模组"}],"bindings":{"steam-5-1":"模组"}});
        fs::write(&file, original.to_string()).unwrap();
        fs::write(root.join("game-path.txt"), "F:/Games").unwrap();
        let backup = protect(root).unwrap().unwrap();
        fs::write(&file, r#"{"version":1,"profiles":[]}"#).unwrap();
        assert_eq!(protect(root).unwrap().unwrap(), backup);
        assert_eq!(settings(&backup.join("studio.json")).unwrap(), original);
        assert_eq!(
            fs::read_to_string(backup.join("game-path.txt")).unwrap(),
            "F:/Games"
        );
        fs::write(&file, "broken").unwrap();
        assert!(protect(root).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "broken");
    }
}
