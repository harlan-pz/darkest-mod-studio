use crate::*;
use windows::{
    core::{w, PWSTR},
    Win32::{
        Foundation::{CloseHandle, ERROR_CANCELLED, HWND},
        System::{Com::*, Threading::*},
        UI::Shell::{
            FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS,
            SIGDN_FILESYSPATH,
        },
    },
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

#[derive(Clone, Default)]
pub struct Locations {
    pub game: PathBuf,
    pub workshop: PathBuf,
    pub steam: PathBuf,
    pub account: u32,
    pub official: PathBuf,
    pub home: PathBuf,
    pub running: bool,
    pub client: bool,
    pub manual: bool,
}

fn steam_process(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // Verify the client PID recorded by Steam, including after an unclean exit.
    unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut name = vec![0u16; 32768];
        let mut n = name.len() as u32;
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(name.as_mut_ptr()),
            &mut n,
        );
        let _ = CloseHandle(handle);
        result.is_ok()
            && String::from_utf16_lossy(&name[..n as usize])
                .to_ascii_lowercase()
                .ends_with("\\steam.exe")
    }
}
fn steam_info() -> (PathBuf, bool, u32) {
    let key = RegKey::predef(HKEY_CURRENT_USER);
    let path = key
        .open_subkey(r"Software\Valve\Steam")
        .and_then(|k| k.get_value::<String, _>("SteamPath"))
        .unwrap_or_default();
    let active = key.open_subkey(r"Software\Valve\Steam\ActiveProcess").ok();
    let number = |k: &str| {
        active
            .as_ref()
            .and_then(|a| a.get_value::<u32, _>(k).ok())
            .unwrap_or(0)
    };
    let running = steam_process(number("pid"));
    (
        PathBuf::from(path.replace('/', "\\")),
        running,
        if running { number("ActiveUser") } else { 0 },
    )
}

fn values<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = PathBuf> + 'a {
    text.lines().filter_map(move |line| {
        let mut fields = line.split('"').skip(1);
        if !fields.next()?.eq_ignore_ascii_case(key) {
            return None;
        }
        Some(PathBuf::from(
            fields.nth(1)?.replace(r"\\", r"\").replace('/', r"\"),
        ))
    })
}

// Only attribute a Steam build to the installation named by this library.
// File checks still apply even when Steam's manifest is absent or out of date.
pub(super) fn steam_build(game: &Path) -> Option<String> {
    let common = game.parent()?;
    if !common.file_name()?.eq_ignore_ascii_case("common") {
        return None;
    }
    let manifest = fs::read_to_string(common.parent()?.join("appmanifest_262060.acf")).ok()?;
    let field = |key| {
        values(&manifest, key)
            .next()?
            .into_os_string()
            .into_string()
            .ok()
    };
    if field("appid")? != "262060"
        || !game
            .file_name()?
            .eq_ignore_ascii_case(&field("installdir")?)
    {
        return None;
    }
    let id = field("buildid")?.parse::<u64>().ok()?;
    (id > 0).then(|| id.to_string())
}
fn valid(game: &Path) -> bool {
    game.is_absolute()
        && game.join("pin").exists()
        && game.join("heroes").is_dir()
        && game.join("_windows/win64/Darkest.exe").is_file()
}
fn in_library(steamapps: &Path) -> Option<PathBuf> {
    let manifest = fs::read_to_string(steamapps.join("appmanifest_262060.acf")).unwrap_or_default();
    let common = steamapps.join("common");
    let matched = values(&manifest, "installdir")
        .filter(|p| {
            p.components().count() == 1
                && matches!(p.components().next(), Some(std::path::Component::Normal(_)))
        })
        .chain(std::iter::once(PathBuf::from("DarkestDungeon")))
        .map(|name| common.join(name))
        .find(|p| valid(p));
    matched
}
fn libraries(steam: &Path) -> Vec<PathBuf> {
    if !steam.is_absolute() {
        return vec![];
    }
    let mut roots = vec![steam.join("steamapps")];
    for vdf in ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"] {
        if let Ok(text) = fs::read_to_string(steam.join(vdf)) {
            for root in values(&text, "path").filter(|p| p.is_absolute()) {
                let apps = root.join("steamapps");
                if !roots.contains(&apps) {
                    roots.push(apps);
                }
            }
        }
    }
    roots
}
fn automatic(roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .filter(|r| r.join("appmanifest_262060.acf").is_file())
        .chain(roots.iter())
        .find_map(|r| in_library(r))
}
fn selected(dir: &Path) -> Option<PathBuf> {
    if !dir.is_absolute() {
        return None;
    }
    if valid(dir) {
        return Some(dir.into());
    }
    [dir.to_owned(), dir.join("steamapps")]
        .into_iter()
        .find_map(|r| in_library(&r))
}
fn resolve(roots: &[PathBuf], pref: &Path) -> Option<(PathBuf, bool)> {
    if let Ok(s) = fs::read_to_string(pref) {
        let path = PathBuf::from(s.trim().replace('/', "\\"));
        if valid(&path) {
            return Some((path, true));
        }
    }
    automatic(roots).map(|g| (g, false))
}
fn find_workshop(steamapps: &Path, roots: &[PathBuf]) -> PathBuf {
    let path = |root: &Path| root.join("workshop").join("content").join("262060");
    let standard = path(steamapps);
    if standard.is_dir() {
        return standard;
    }
    roots
        .iter()
        .map(|p| path(p))
        .find(|p| p.is_dir())
        .unwrap_or(standard)
}

// Steam can keep downloaded files from another account or a manual download.
// Only trust a complete subscription cache in the current client's format.
fn subscriptions(text: &str) -> Option<BTreeSet<String>> {
    let mut lines = text.lines().map(str::trim).filter(|s| !s.is_empty());
    if lines.next()? != "\"subscribedfiles\"" || lines.next()? != "{" {
        return None;
    }
    let mut ids = BTreeSet::new();
    let mut app = false;
    let mut id = None;
    let mut disabled = false;
    let mut depth = 1;
    for line in lines {
        match line {
            "{" if depth == 1 => depth = 2,
            "}" if depth == 2 => {
                let item = id.take()?;
                if !disabled {
                    ids.insert(item);
                }
                disabled = false;
                depth = 1;
            }
            "}" if depth == 1 && app => return Some(ids),
            "{" | "}" => return None,
            _ => {
                let mut fields = line.split('"').skip(1);
                match fields.next()? {
                    "appid" => app = fields.nth(1)? == "262060",
                    "publishedfileid" if depth == 2 => {
                        id = Some(fields.nth(1)?.parse::<u64>().ok()?.to_string());
                    }
                    "disabled_locally" if depth == 2 => disabled = fields.nth(1)? == "1",
                    _ => {}
                }
            }
        }
    }
    None
}

pub fn active_subscriptions(l: &Locations) -> Option<BTreeSet<String>> {
    let account = l.steam.parent()?.parent()?;
    let cache = account.join("ugc").join("262060_subscriptions.vdf");
    subscriptions(&fs::read_to_string(cache).ok()?)
}

pub fn locations() -> Result<Locations, String> {
    let (steam, running, account) = steam_info();
    let client = steam.is_absolute() && steam.join("steam.exe").is_file();
    let home = home()?;
    let roots = libraries(&steam);
    let (game, manual) = resolve(&roots, &home.join("game-path.txt")).ok_or(if !client {
        "未找到 Steam 客户端，请先安装并登录 Steam。"
    } else if !running {
        "请先启动 Steam，登录后重新检测游戏库。"
    } else {
        "在 Steam 游戏库中没有找到完整的《暗黑地牢 1》。请检查安装进度，或选择游戏目录。"
    })?;
    let steamapps = game.parent().and_then(Path::parent).ok_or("游戏路径无效")?;
    let workshop = find_workshop(steamapps, &roots);
    Ok(Locations {
        game,
        manual,
        workshop,
        home,
        client,
        running,
        account,
        official: dirs::data_dir()
            .ok_or("缺少应用数据目录")?
            .join("Godot/app_userdata/DD1 Mod Manager"),
        steam: steam.join(format!("userdata/{account}/262060/remote")),
    })
}

// This COM apartment and the dialog live on the picker thread only.
fn choose(owner: usize, english: bool) -> windows::core::Result<Option<String>> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            dialog.SetTitle(if english {
                w!("Choose the DarkestDungeon folder or a Steam library")
            } else {
                w!("选择 DarkestDungeon 文件夹或 Steam 游戏库")
            })?;
            if let Err(e) = dialog.Show(Some(HWND(owner as _))) {
                if e.code() == ERROR_CANCELLED.to_hresult() {
                    return Ok(None);
                }
                return Err(e);
            }
            let raw = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = raw.to_string();
            CoTaskMemFree(Some(raw.0.cast()));
            Ok(Some(path?))
        })();
        CoUninitialize();
        result
    }
}
#[tauri::command]
pub async fn pick_game(
    window: tauri::WebviewWindow,
    state: State<'_, Data>,
    english: Option<bool>,
) -> Reply {
    let owner = window.hwnd().map_err(err)?.0 as usize;
    let Some(path) = std::thread::spawn(move || choose(owner, english.unwrap_or(false)))
        .join()
        .map_err(|_| "无法打开目录选择器")?
        .map_err(err)?
    else {
        return Ok(json!(false));
    };
    let game = selected(Path::new(&path)).ok_or(
        "该目录没有完整的游戏。请选择包含 heroes、pin 和 _windows 的 DarkestDungeon 文件夹。",
    )?;
    let _guard = state.ops.lock().map_err(err)?;
    atomic(&home()?.join("game-path.txt"), &game.to_string_lossy())?;
    Ok(json!(true))
}
#[tauri::command]
pub fn reset_game(state: State<Data>) -> Reply {
    let _guard = state.ops.lock().map_err(err)?;
    automatic(&libraries(&steam_info().0)).ok_or("自动检测没有找到游戏，已保留现有目录。")?;
    let file = home()?.join("game-path.txt");
    if file.exists() {
        fs::remove_file(file).map_err(err)?;
    }
    Ok(json!(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an installed game in a Steam library"]
    fn local_catalog_without_override() {
        let game = automatic(&libraries(&steam_info().0)).expect("game not detected");
        assert!(valid(&game));
        println!("Steam library auto-detection: {}", game.display());
    }
    #[test]
    fn subscriptions_exclude_disabled_items_and_ignore_incomplete_caches() {
        let text = r#""subscribedfiles"
        {
            "appid" "262060"
            "0"
            {
                "publishedfileid" "1689234891"
                "disabled_locally" "0"
            }
            "1"
            {
                "disabled_locally" "1"
                "publishedfileid" "911382213"
            }
        }"#;
        assert_eq!(
            subscriptions(text).unwrap(),
            BTreeSet::from(["1689234891".into()])
        );
        assert!(subscriptions(text.trim_end_matches('}')).is_none());
        assert!(subscriptions(&text.replace("262060", "999")).is_none());
    }
    #[test]
    fn explorer_workshop_paths_in_same_and_other_libraries() {
        let tmp = std::env::temp_dir().join(format!("studio-workshop-{}", std::process::id()));
        let apps = tmp.join(r"库 A\steamapps");
        let other = tmp.join(r"库 B\steamapps");
        let roots = [other.clone(), apps.clone()];
        for root in [&other, &apps] {
            let expected = root.join(r"workshop\content\262060");
            fs::create_dir_all(&expected).unwrap();
            // Path equality accepts mixed separators, but Explorer needs the literal argument.
            assert_eq!(
                find_workshop(&apps, &roots).as_os_str(),
                expected.as_os_str()
            );
        }
        fs::remove_dir_all(tmp).unwrap();
    }
    #[test]
    fn secondary_library_unicode_override_and_moved_game() {
        let tmp = std::env::temp_dir().join(format!(
            "studio-library-{}-{}",
            std::process::id(),
            saves::now()
        ));
        let apps = tmp.join("库 A/steamapps");
        let game = apps.join("common/庄园");
        fs::create_dir_all(game.join("heroes")).unwrap();
        fs::create_dir_all(game.join("_windows/win64")).unwrap();
        fs::write(game.join("pin"), "").unwrap();
        fs::create_dir_all(tmp.join("steamapps")).unwrap();
        fs::write(
            tmp.join("steamapps/libraryfolders.vdf"),
            format!(
                "\"path\"  \"{}\"",
                tmp.join("库 A").display().to_string().replace('\\', r"\\")
            ),
        )
        .unwrap();
        fs::write(
            apps.join("appmanifest_262060.acf"),
            "\"installdir\" \"庄园\"",
        )
        .unwrap();
        let roots = libraries(&tmp);
        let pref = tmp.join("game-path.txt");
        assert!(resolve(&roots, &pref).is_none());
        assert!(selected(&game).is_none());
        fs::write(game.join("_windows/win64/Darkest.exe"), "").unwrap();
        assert_eq!(resolve(&roots, &pref), Some((game.clone(), false)));
        assert_eq!(selected(&tmp.join("库 A")), Some(game.clone()));
        assert_eq!(selected(&game), Some(game.clone()));
        fs::write(&pref, game.to_string_lossy().as_bytes()).unwrap();
        assert_eq!(resolve(&roots, &pref), Some((game.clone(), true)));
        fs::write(&pref, "Z:\\unavailable").unwrap();
        assert_eq!(resolve(&roots, &pref), Some((game, false)));
        fs::remove_dir_all(tmp).unwrap();
    }
}
