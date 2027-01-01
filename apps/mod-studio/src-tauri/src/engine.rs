//! DME is installed once per game. Campaigns only select regular mods.
use super::*;
use sha2::{Digest, Sha256};
use std::os::windows::fs::MetadataExt;

const DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/SDL2.dll"));
const LICENSE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/LICENSE.txt"));
const ORIGIN: &str = "_windows/win64";
const BUILD: &str = "27064903";
const FILES: [(&str, &str); 6] = [
    (
        "Darkest.exe",
        "f9d914ca1d7d9ad3ff4f151a46e4853e532ce1f5f109f700b0c1381a3f7e0d12",
    ),
    (
        "fmod.dll",
        "b07035752ed88be7a492c31fc45a7a33e935d003610677d2495beca0aca61514",
    ),
    (
        "fmodstudio.dll",
        "3132a935c312fb6fffc8feb71af070837341eff95ef12f105e7e7d6a4d0993b0",
    ),
    (
        "steam_api64.dll",
        "46688ecd8849a86bf8b807c5de1adbb8b8dddaa48583d68b3518b72c77c15bd0",
    ),
    (
        "steam_appid.txt",
        "25cd05e107709838fcbb57d1513425938ac6659f5bdab2da3643196ab67eaf5b",
    ),
    (
        "SDL2.dll",
        "7ba3aa8b03e43690e2b1d4696a3beb90611224a9fee77ca2d4a19295bb4961dd",
    ),
];
const MARK: &str = "Darkest Mod Studio / DME 2\n";
const FOREIGN: &str = "引擎目录或游戏文件已变更，已停止操作";
const UNSUPPORTED: &str = "游戏文件与支持的 Steam 版本不符";
const BACKUP: &str = "SDL2.original.dll";
const TARGET: &str = "SDL2.dll";
const ORIGINAL: &str = FILES[5].1;
fn previous_version(hash: &str) -> Option<&'static str> {
    match hash {
        "62c70324ac35c726b33bf0ab52ce5204719c1bb0e44c251c2e34023087b32f47" => Some("1.0.3"),
        "db5832953f517606a4a1f60382a0ec64254f8f4461dc4d94ff61211d75b7b7b1" => Some("1.0.2"),
        _ => None,
    }
}

fn bundled() -> bool {
    DLL.starts_with(b"MZ") && !LICENSE.is_empty()
}
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn plain(p: &Path, dir: bool) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| {
        m.file_attributes() & 0x400 == 0 && if dir { m.is_dir() } else { m.is_file() }
    })
}
fn digest(p: &Path) -> Result<String, String> {
    if !plain(p, false) {
        return Err(FOREIGN.into());
    }
    Ok(sha(&fs::read(p).map_err(err)?))
}
fn origin(game: &Path) -> Result<PathBuf, String> {
    let dir = game.join(ORIGIN);
    if !plain(game, true) || !plain(&game.join("_windows"), true) || !plain(&dir, true) {
        return Err(FOREIGN.into());
    }
    Ok(dir)
}
fn compatible(game: &Path) -> bool {
    origin(game).is_ok_and(|dir| {
        FILES[..5]
            .iter()
            .all(|(name, hash)| digest(&dir.join(name)).as_deref() == Ok(*hash))
    })
}
fn owned(game: &Path) -> Result<String, String> {
    let dir = game.join("DME");
    if !plain(&dir, true) {
        return Err(FOREIGN.into());
    }
    for e in fs::read_dir(&dir).map_err(err)? {
        let e = e.map_err(err)?;
        if !plain(&e.path(), false)
            || ![BACKUP, "studio.dme", "LICENSE.txt"]
                .iter()
                .any(|s| e.file_name() == *s)
        {
            return Err(FOREIGN.into());
        }
    }
    let marker = dir.join("studio.dme");
    if !plain(&marker, false) || digest(&dir.join(BACKUP))? != ORIGINAL {
        return Err(FOREIGN.into());
    }
    let text = fs::read_to_string(marker).map_err(err)?;
    let hash = text
        .strip_prefix(MARK)
        .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or(FOREIGN)?;
    let live = digest(&origin(game)?.join(TARGET))?;
    if live != hash && live != ORIGINAL {
        return Err(FOREIGN.into());
    }
    Ok(live)
}

fn write_new(path: &Path, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(err)?;
    f.write_all(data).and_then(|_| f.sync_all()).map_err(err)
}
// Stage on the same volume. The live file is never deleted ahead of replacement.
fn replace(game: &Path, expected: &str, data: &[u8]) -> Result<(), String> {
    let target = origin(game)?.join(TARGET);
    let stage = game.join(format!(".dme-{}-{}.tmp", std::process::id(), saves::now()));
    write_new(&stage, data)?;
    let result = (|| {
        if digest(&stage)? != sha(data) || digest(&target)? != expected {
            return Err(FOREIGN.into());
        }
        fs::rename(&stage, &target).map_err(err)
    })();
    if result.is_err() {
        let _ = fs::remove_file(stage);
    }
    result
}
fn install(game: &Path) -> Result<(), String> {
    if !bundled() {
        return Err("此安装包未包含 DME".into());
    }
    if !compatible(game) {
        return Err(UNSUPPORTED.into());
    }
    let dir = game.join("DME");
    if dir.try_exists().map_err(err)? {
        return Err(FOREIGN.into());
    }
    let target = origin(game)?.join(TARGET);
    if !plain(&target, false) {
        return Err(FOREIGN.into());
    }
    let original = fs::read(&target).map_err(err)?;
    if sha(&original) != ORIGINAL {
        return Err(UNSUPPORTED.into());
    }
    let stage = game.join(format!(
        ".dme-backup-{}-{}",
        std::process::id(),
        saves::now()
    ));
    fs::create_dir(&stage).map_err(err)?;
    let result = (|| {
        write_new(&stage.join(BACKUP), &original)?;
        write_new(&stage.join("LICENSE.txt"), LICENSE)?;
        write_new(
            &stage.join("studio.dme"),
            format!("{MARK}{}", sha(DLL)).as_bytes(),
        )?;
        if digest(&stage.join(BACKUP))? != ORIGINAL {
            return Err(FOREIGN.into());
        }
        fs::rename(&stage, &dir).map_err(err)
    })();
    if result.is_err() {
        for file in [BACKUP, "LICENSE.txt", "studio.dme"] {
            let _ = fs::remove_file(stage.join(file));
        }
        let _ = fs::remove_dir(stage);
        return result;
    }
    owned(game)?;
    replace(game, ORIGINAL, DLL)?;
    if owned(game)? != sha(DLL) {
        return Err(FOREIGN.into());
    }
    Ok(())
}
fn uninstall(game: &Path) -> Result<(), String> {
    let live = owned(game)?;
    let dir = game.join("DME");
    let original = fs::read(dir.join(BACKUP)).map_err(err)?;
    if sha(&original) != ORIGINAL {
        return Err(FOREIGN.into());
    }
    if live != ORIGINAL {
        replace(game, &live, &original)?;
    }
    if owned(game)? != ORIGINAL {
        return Err(FOREIGN.into());
    }
    let stage = game.join(format!(
        ".dme-removed-{}-{}",
        std::process::id(),
        saves::now()
    ));
    fs::rename(&dir, &stage).map_err(err)?;
    for file in ["LICENSE.txt", "studio.dme", BACKUP] {
        let p = stage.join(file);
        if p.try_exists().map_err(err)? {
            fs::remove_file(p).map_err(err)?;
        }
    }
    fs::remove_dir(stage).map_err(err)
}
pub(super) fn check_dependencies(
    game: &Path,
    items: &Catalog,
    ids: &[String],
) -> Result<(), String> {
    if ids
        .iter()
        .filter_map(|id| items.get(id))
        .any(|item| item.record["requiresDme"] == true)
        && (!bundled()
            || !owned(game).is_ok_and(|hash| hash == sha(DLL) || previous_version(&hash).is_some())
            || !compatible(game))
    {
        return Err("所选模组需要 DME，请先在「引擎扩展」中安装匹配的版本".into());
    }
    Ok(())
}
fn manage(game: &Path, action: &str) -> Reply {
    match action {
        "status" => (),
        "install" => install(game)?,
        "uninstall" => uninstall(game)?,
        _ => return Err("未知操作".into()),
    }
    let dir = game.join("DME");
    let present = dir.try_exists().map_err(err)?;
    let current = if present {
        owned(game)
    } else {
        origin(game).and_then(|p| digest(&p.join(TARGET)))
    };
    let safe = current.is_ok() && (present || current.as_deref() == Ok(ORIGINAL));
    let compatible = compatible(game);
    let old = current.as_deref().ok().and_then(previous_version);
    let previous = present && compatible && old.is_some();
    let valid = previous || (present && compatible && bundled() && current.ok() == Some(sha(DLL)));
    Ok(
        json!({"installed":present,"compatible":compatible,"owned":safe,"valid":valid,
        "bundled":bundled(),"path":game,"backup":dir.join(BACKUP),"build":BUILD,"previous":previous,"version":old.unwrap_or("1.0.4")}),
    )
}
#[tauri::command]
pub(super) fn engine(action: String, state: State<Data>) -> Reply {
    let _lock = state.ops.lock().map_err(err)?;
    let l = catalog::locations()?;
    if action != "status" {
        idle()?;
    }
    manage(&l.game, &action)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mod_dependencies_are_checked_only_for_selected_entries() {
        let tmp = std::env::temp_dir().join(format!(
            "dme-catalog-{}-{}",
            std::process::id(),
            saves::now()
        ));
        let dir = tmp.join("mods/TestRule");
        fs::create_dir_all(dir.join("dme")).unwrap();
        fs::write(
            dir.join("project.xml"),
            "<project><Title>Test Rule</Title></project>",
        )
        .unwrap();
        fs::write(dir.join("dme/loot.ini"), "[DME]\nversion=1").unwrap();
        let lua = tmp.join("mods/TestLua");
        fs::create_dir_all(lua.join("dme")).unwrap();
        fs::write(
            lua.join("project.xml"),
            "<project><Title>Lua Example</Title></project>",
        )
        .unwrap();
        fs::write(lua.join("dme/manifest.json"), r#"{"api":"1"}"#).unwrap();
        let locations = Locations {
            game: tmp.clone(),
            workshop: tmp.join("empty"),
            official: tmp.join("official"),
            ..Default::default()
        };
        let (items, notes) = catalog::scan(&locations);
        assert!(notes.is_empty());
        assert_eq!(items["l:TestLua"].record["requiresDme"], true);
        assert_eq!(items["l:TestLua"].record["cats"], json!(["机制"]));
        assert_eq!(items["l:TestRule"].record["cats"], json!(["机制", "饰品"]));
        assert!(check_dependencies(&tmp, &items, &["l:TestLua".to_string()]).is_err());
        let id = "l:TestRule".to_string();
        assert_eq!(items[&id].record["requiresDme"], true);
        assert_eq!(
            items[&id].launch,
            json!({"name":"Test Rule","source":"mod_local_source"})
        );
        assert!(check_dependencies(&tmp, &items, &[]).is_ok());
        assert!(check_dependencies(&tmp, &items, &[id]).is_err());
        fs::remove_dir_all(tmp).unwrap();
    }
    #[test]
    fn foreign_and_missing_files_are_preserved() {
        let tmp = std::env::temp_dir().join(format!("dme-{}-{}", std::process::id(), saves::now()));
        fs::create_dir(&tmp).unwrap();
        assert!(install(&tmp).is_err());
        assert!(manage(&tmp, "enable").is_err());
        let dir = tmp.join("DME");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("keep"), "data").unwrap();
        assert!(uninstall(&tmp).is_err());
        assert_eq!(fs::read(dir.join("keep")).unwrap(), b"data");
        fs::remove_dir_all(tmp).unwrap();
    }
    #[test]
    #[ignore = "Requires local Steam binaries, copied to a disposable directory"]
    fn steam_copy() {
        let src = PathBuf::from(std::env::var_os("DME_TEST_GAME").unwrap());
        let tmp =
            std::env::temp_dir().join(format!("dme-copy-{}-{}", std::process::id(), saves::now()));
        fs::create_dir(&tmp).unwrap();
        fs::create_dir_all(tmp.join(ORIGIN)).unwrap();
        for (file, _) in FILES {
            // Also allow a verified Studio installation as a read-only fixture.
            let input = if file == TARGET && src.join("DME").exists() {
                owned(&src).unwrap();
                src.join("DME").join(BACKUP)
            } else {
                src.join(ORIGIN).join(file)
            };
            fs::copy(input, tmp.join(ORIGIN).join(file)).unwrap();
        }
        let target = tmp.join(ORIGIN).join(TARGET);
        let orig = fs::read(&target).unwrap();
        assert_eq!(manage(&tmp, "install").unwrap()["valid"], true);
        assert!(install(&tmp).is_err());
        fs::write(&target, b"third party").unwrap();
        assert!(uninstall(&tmp).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"third party");
        fs::write(&target, DLL).unwrap();
        let backup = tmp.join("DME").join(BACKUP);
        fs::write(&backup, b"bad").unwrap();
        assert!(uninstall(&tmp).is_err());
        fs::write(&backup, &orig).unwrap();
        assert_eq!(manage(&tmp, "uninstall").unwrap()["installed"], false);
        assert_eq!(fs::read(&target).unwrap(), orig);
        install(&tmp).unwrap();
        fs::write(&target, &orig).unwrap();
        uninstall(&tmp).unwrap();
        assert!(compatible(&tmp) && !tmp.join("DME").exists());
        fs::remove_dir_all(tmp).unwrap();
    }
}
