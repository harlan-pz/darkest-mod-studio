//! DME is installed once per game. Campaigns only select regular mods.
use super::*;
use sha2::{Digest, Sha256};
use std::os::windows::fs::MetadataExt;

const DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/SDL2.dll"));
const LICENSE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/LICENSE.txt"));
const ORIGIN: &str = "_windows/win64";
const BUILD: &str = "27064903";
const APP_ID: &str = "steam_appid.txt";
const BINARIES: [(&str, &str); 4] = [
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
];
const MARK: &str = "Darkest Mod Studio / DME 2\n";
const FOREIGN: &str = "引擎目录或游戏文件已变更，已停止操作";
const UNSUPPORTED: &str = "游戏文件与支持的 Steam 版本不符";
const BACKUP: &str = "SDL2.original.dll";
const TARGET: &str = "SDL2.dll";
const ORIGINAL: &str = "7ba3aa8b03e43690e2b1d4696a3beb90611224a9fee77ca2d4a19295bb4961dd";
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
#[derive(Debug, serde::Serialize)]
struct Issue {
    path: String,
    reason: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    actual: Option<String>,
}
impl Issue {
    fn new(path: &str, reason: &'static str) -> Self {
        Self {
            path: path.into(),
            reason,
            expected: None,
            actual: None,
        }
    }
    fn mismatch(path: &str, expected: &str, actual: String) -> Self {
        Self {
            expected: Some(expected.into()),
            actual: Some(actual),
            ..Self::new(path, "SHA-256 校验不符")
        }
    }
}
fn io_reason(e: std::io::Error) -> &'static str {
    match e.kind() {
        std::io::ErrorKind::NotFound => "路径不存在",
        std::io::ErrorKind::PermissionDenied => "没有读取权限",
        _ => "无法读取",
    }
}
fn check_path(p: &Path, dir: bool) -> Result<(), &'static str> {
    let m = fs::symlink_metadata(p).map_err(io_reason)?;
    if m.file_attributes() & 0x400 != 0 {
        return Err("不支持链接或重解析点");
    }
    if (dir && !m.is_dir()) || (!dir && !m.is_file()) {
        return Err("路径类型不符");
    }
    Ok(())
}
fn plain(p: &Path, dir: bool) -> bool {
    check_path(p, dir).is_ok()
}
fn read_checked(game: &Path, path: &str) -> Result<Vec<u8>, Issue> {
    let p = game.join(path);
    check_path(&p, false)
        .and_then(|_| fs::read(p).map_err(io_reason))
        .map_err(|reason| Issue::new(path, reason))
}
fn verify_hash(game: &Path, path: &str, expected: &str) -> Result<(), Issue> {
    let actual = sha(&read_checked(game, path)?);
    if actual != expected {
        return Err(Issue::mismatch(path, expected, actual));
    }
    Ok(())
}
fn digest(p: &Path) -> Result<String, String> {
    if !plain(p, false) {
        return Err(FOREIGN.into());
    }
    Ok(sha(&fs::read(p).map_err(err)?))
}
fn check_origin(game: &Path) -> Result<(), Issue> {
    for path in [".", "_windows", ORIGIN] {
        let dir = if path == "." {
            game.to_owned()
        } else {
            game.join(path)
        };
        check_path(&dir, true).map_err(|reason| Issue::new(path, reason))?;
    }
    Ok(())
}
fn origin(game: &Path) -> Result<PathBuf, String> {
    check_origin(game).map_err(|_| FOREIGN)?;
    Ok(game.join(ORIGIN))
}
fn check_app_id(game: &Path) -> Result<(), Issue> {
    let path = format!("{ORIGIN}/{APP_ID}");
    let data = read_checked(game, &path)?;
    let text = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&data);
    if text.trim_ascii() != b"262060" {
        return Err(Issue::new(&path, "Steam 应用 ID 应为 262060"));
    }
    Ok(())
}
fn game_issues(game: &Path) -> Vec<Issue> {
    if let Err(issue) = check_origin(game) {
        return vec![issue];
    }
    BINARIES
        .iter()
        .map(|(name, hash)| verify_hash(game, &format!("{ORIGIN}/{name}"), hash))
        .chain(std::iter::once(check_app_id(game)))
        .filter_map(Result::err)
        .collect()
}
fn compatible(game: &Path) -> bool {
    game_issues(game).is_empty()
}
fn inspect_owned(game: &Path) -> Result<String, Issue> {
    let dir = game.join("DME");
    check_path(&dir, true).map_err(|reason| Issue::new("DME", reason))?;
    let dir_error = |e| Issue::new("DME", io_reason(e));
    for e in fs::read_dir(&dir).map_err(dir_error)? {
        let e = e.map_err(dir_error)?;
        if !plain(&e.path(), false)
            || ![BACKUP, "studio.dme", "LICENSE.txt"]
                .iter()
                .any(|s| e.file_name() == *s)
        {
            return Err(Issue::new("DME", "备份目录含未知文件或链接"));
        }
    }
    verify_hash(game, &format!("DME/{BACKUP}"), ORIGINAL)?;
    let marker = "DME/studio.dme";
    let data = read_checked(game, marker)?;
    let text = std::str::from_utf8(&data).unwrap_or_default();
    let hash = text
        .strip_prefix(MARK)
        .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| Issue::new(marker, "安装记录无效"))?;
    check_origin(game)?;
    let path = format!("{ORIGIN}/{TARGET}");
    let live = sha(&read_checked(game, &path)?);
    if live != hash && live != ORIGINAL {
        return Err(Issue::mismatch(&path, hash, live));
    }
    Ok(live)
}
fn owned(game: &Path) -> Result<String, String> {
    inspect_owned(game).map_err(|_| FOREIGN.into())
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
    let mut issues = game_issues(game);
    let compatible = issues.is_empty();
    let target = format!("{ORIGIN}/{TARGET}");
    let current = if present {
        inspect_owned(game)
    } else {
        check_origin(game)
            .and_then(|_| verify_hash(game, &target, ORIGINAL))
            .map(|_| ORIGINAL.to_string())
    };
    let safe = current.is_ok();
    let old = current.as_deref().ok().and_then(previous_version);
    let previous = present && compatible && old.is_some();
    let mut valid = previous;
    match current {
        Err(issue) if !issues.iter().any(|i| i.path == issue.path) => issues.push(issue),
        Ok(hash) if present && old.is_none() && bundled() => {
            let expected = sha(DLL);
            if hash == expected {
                valid = compatible;
            } else {
                issues.push(Issue::mismatch(&target, &expected, hash));
            }
        }
        _ => (),
    }
    Ok(
        json!({"installed":present,"compatible":compatible,"owned":safe,"valid":valid,
        "bundled":bundled(),"path":game,"backup":dir.join(BACKUP),"build":BUILD,
        "actualBuild":environment::steam_build(game), "issues":issues, "studioVersion":env!("CARGO_PKG_VERSION"),
        "previous":previous,"version":old.unwrap_or("1.0.4")}),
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
    fn steam_build_belongs_to_selected_game() {
        let tmp = tempfile::tempdir().unwrap();
        let game = tmp.path().join("common/DarkestDungeon");
        let manifest = tmp.path().join("appmanifest_262060.acf");
        assert_eq!(environment::steam_build(&game), None);
        let acf = r#""appid" "262060"
        "installdir" "darkestdungeon"
        "TargetBuildID" "123"
        "buildid" "98765432""#;
        fs::write(&manifest, acf).unwrap();
        assert_eq!(environment::steam_build(&game).as_deref(), Some("98765432"));
        assert_eq!(environment::steam_build(&game.with_file_name("copy")), None);
        for bad in [acf.replace("98765432", "abc"), acf.replace("262060", "42")] {
            fs::write(&manifest, bad).unwrap();
            assert_eq!(environment::steam_build(&game), None);
        }
    }
    #[test]
    fn app_id_allows_only_whitespace_and_optional_utf8_bom() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(ORIGIN);
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join(APP_ID);
        for good in ["262060", " \t262060\r\n", "\u{feff}262060\n"] {
            fs::write(&file, good).unwrap();
            assert!(check_app_id(tmp.path()).is_ok());
        }
        for bad in ["", "26206", "2620600", "262 060", "262060\n42", "262060\0"] {
            fs::write(&file, bad).unwrap();
            assert!(check_app_id(tmp.path()).is_err());
        }
    }
    #[test]
    fn reports_each_bad_file_without_changing_it() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(ORIGIN);
        fs::create_dir_all(dir.join("fmod.dll")).unwrap();
        fs::write(dir.join("Darkest.exe"), "wrong").unwrap();
        fs::write(dir.join(APP_ID), "other").unwrap();
        let status = manage(tmp.path(), "status").unwrap();
        assert_eq!(status["compatible"], false);
        assert_eq!(status["owned"], false);
        assert!(status["actualBuild"].is_null());
        assert_eq!(status["build"], BUILD);
        let issues = status["issues"].as_array().unwrap();
        assert_eq!(issues.len(), 6);
        assert_eq!(issues[0]["expected"], BINARIES[0].1);
        assert_eq!(issues[0]["actual"], sha(b"wrong"));
        assert_eq!(issues[1]["reason"], "路径类型不符");
        assert_eq!(issues[2]["reason"], "路径不存在");
        assert_eq!(issues[4]["reason"], "Steam 应用 ID 应为 262060");
        assert_eq!(issues[5]["path"], "_windows/win64/SDL2.dll");
        assert!(install(tmp.path()).is_err());
        assert_eq!(fs::read(dir.join("Darkest.exe")).unwrap(), b"wrong");
    }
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
        for file in BINARIES
            .map(|(name, _)| name)
            .into_iter()
            .chain([APP_ID, TARGET])
        {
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
        let app_id = tmp.join(ORIGIN).join(APP_ID);
        fs::write(&app_id, "262061").unwrap();
        let status = manage(&tmp, "status").unwrap();
        assert_eq!(status["issues"].as_array().unwrap().len(), 1);
        assert!(install(&tmp).is_err());
        fs::write(app_id, "\u{feff} 262060\r\n").unwrap();
        assert_eq!(manage(&tmp, "status").unwrap()["issues"], json!([]));
        assert_eq!(manage(&tmp, "install").unwrap()["valid"], true);
        assert!(install(&tmp).is_err());
        fs::write(&target, b"third party").unwrap();
        assert!(uninstall(&tmp).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"third party");
        fs::write(&target, DLL).unwrap();
        let backup = tmp.join("DME").join(BACKUP);
        fs::write(&backup, b"bad").unwrap();
        assert_eq!(
            manage(&tmp, "status").unwrap()["issues"][0]["path"],
            "DME/SDL2.original.dll"
        );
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
