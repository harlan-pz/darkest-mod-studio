//! Steam profiles read the client's file index. Creating a userdata directory alone
//! can silently start the vanilla tutorial. Only register newly seeded empty slots.
use super::*;
use libloading::Library;
use std::ffi::{c_char, c_void, CString};
use std::time::{Duration, Instant};

pub const SWITCH: &str = "--dms-register-opening";
const NAMES: [&str; 9] = [
    "estate",
    "loading_screen",
    "map",
    "progression",
    "raid",
    "roster",
    "town",
    "upgrades",
    "game",
];

// Skipping the tutorial creates both the quest credit and the first town visit.
// A normal opening leaves both to the game. Always register game last.
fn opening_files(skip_road: bool) -> impl Iterator<Item = &'static str> {
    NAMES
        .into_iter()
        .filter(move |key| skip_road || !matches!(*key, "progression" | "town"))
}

#[test]
fn steam_opening_registers_first_visit_only_when_skipping() {
    for skip in [false, true] {
        let files = opening_files(skip).collect::<Vec<_>>();
        assert_eq!(files.contains(&"town"), skip);
        assert_eq!(files.contains(&"progression"), skip);
        assert_eq!(files.last(), Some(&"game"));
    }
}
const FAILED: &str = "Steam 无法核实开局文件，已取消启动。请等待同步完成后重新扫描并核对槽位。";

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkshopReadiness {
    pub selected: usize,
    pub visible: usize,
    pub complete: bool,
    pub ready: Vec<u64>,
    pub pending: Vec<u64>,
    pub unresolved: Vec<u64>,
    pub timed_out: bool,
    pub wait_ms: u64,
}

pub struct Warmup {
    stage: Option<tempfile::TempDir>,
    child: Option<std::process::Child>,
    pub readiness: Option<WorkshopReadiness>,
}

impl Drop for Warmup {
    fn drop(&mut self) {
        if let Some(stage) = &self.stage {
            let _ = fs::write(stage.path().join("stop"), []);
        }
        if let Some(mut child) = self.child.take() {
            let stage = self.stage.take();
            std::thread::spawn(move || {
                let _ = child.wait();
                drop(stage);
            });
        }
    }
}

pub fn prepare<'a>(
    l: &Locations,
    index: usize,
    rules: Option<&campaign::Rules>,
    ids: &[String],
    mods: impl IntoIterator<Item = &'a catalog::Entry>,
) -> Result<Option<Warmup>, String> {
    let workshop = ids
        .iter()
        .filter_map(|id| id.strip_prefix("s:"))
        .filter_map(|s| s.parse::<u64>().ok())
        .collect::<Vec<_>>();
    if rules.is_none() && workshop.is_empty() {
        return Ok(None);
    }
    let stage = tempfile::Builder::new()
        .prefix("opening-")
        .tempdir_in(&l.home)
        .map_err(err)?;
    let source = stage.path().join("files");
    fs::write(
        stage.path().join("workshop.json"),
        json!(workshop).to_string(),
    )
    .map_err(err)?;
    if let Some(rules) = rules {
        campaign::seed(l, &source, rules, mods)?;
    }
    // Keep SteamAppId and the Steam API lifetime scoped to the helper process.
    let mut helper = Command::new(std::env::current_exe().map_err(err)?)
        .current_dir(&l.game)
        .env("SteamAppId", "262060")
        .args([SWITCH, &l.account.to_string(), &index.to_string()])
        .arg(stage.path().file_name().unwrap())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(err)?;
    loop {
        if stage.path().join("ready").is_file() {
            break;
        }
        if let Some(status) = helper.try_wait().map_err(err)? {
            if status.success() && stage.path().join("ready").is_file() {
                break;
            }
            return Err(fs::read_to_string(stage.path().join("error.txt"))
                .unwrap_or_else(|_| FAILED.into()));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let readiness = fs::read(stage.path().join("workshop-status.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    // Keep the helper and its Steam application context alive across the game handoff.
    let warmup = Warmup {
        stage: Some(stage),
        child: Some(helper),
        readiness,
    };
    if rules.is_none() {
        return Ok(Some(warmup));
    }
    let slot = saves::slot(l, index)?;
    for entry in fs::read_dir(source).map_err(err)? {
        let file = entry.map_err(err)?;
        if fs::read(slot.join(file.file_name())).map_err(err)?
            != fs::read(file.path()).map_err(err)?
        {
            return Err(FAILED.into());
        }
    }
    Ok(Some(warmup))
}

pub fn helper() -> Result<(), String> {
    let mut args = std::env::args().skip(2);
    let account = args
        .next()
        .and_then(|x| x.parse::<u32>().ok())
        .ok_or(FAILED)?;
    let index = args
        .next()
        .and_then(|x| x.parse::<usize>().ok())
        .ok_or(FAILED)?;
    let key = args.next().ok_or(FAILED)?;
    if !key.starts_with("opening-")
        || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || args.next().is_some()
    {
        return Err(FAILED.into());
    }
    let stage = home()?.join(key);
    saves::plain(&stage)?;
    let result = register(account, index, &stage.join("files"));
    if let Err(reason) = &result {
        let _ = fs::write(stage.join("error.txt"), reason);
    }
    result
}

// EItemState flags. Require Subscribed + Installed, reject pending updates.
fn installed(flags: u32) -> bool {
    flags & 5 == 5 && flags & (8 | 16 | 32) == 0
}

// Item state and subscription enumeration are separate Steamworks queries.
// Require a complete enumeration containing every requested Workshop ID.
fn listed(total: u32, returned: u32, ids: &mut [u64], expected: &[u64]) -> bool {
    if returned != total || total as usize != ids.len() {
        return false;
    }
    ids.sort_unstable();
    expected.iter().all(|id| ids.binary_search(id).is_ok())
}

fn classify_workshop(
    expected: &[u64],
    subscriptions: &[u64],
    complete: bool,
    known_pending: &BTreeSet<u64>,
    mut state: impl FnMut(u64) -> (u32, bool),
) -> WorkshopReadiness {
    let mut result = WorkshopReadiness {
        selected: expected.len(),
        complete,
        ..Default::default()
    };
    for &id in expected {
        let visible = subscriptions.binary_search(&id).is_ok();
        if visible {
            result.visible += 1;
        }
        let (flags, info) = if visible { state(id) } else { (0, false) };
        if complete && visible && installed(flags) && info {
            result.ready.push(id);
        } else if known_pending.contains(&id) || (visible && flags & (8 | 16 | 32) != 0) {
            result.pending.push(id);
        } else {
            result.unresolved.push(id);
        }
    }
    result
}

#[test]
fn workshop_enumeration_must_include_the_loadout() {
    assert!(!listed(3, 2, &mut [42, 11, 0], &[42]));
    assert!(!listed(2, 2, &mut [42, 11], &[11, 7]));
    assert!(listed(3, 3, &mut [42, 7, 11], &[11, 42]));
}
#[test]
fn workshop_state_must_be_ready() {
    assert!(installed(5));
    for state in [0, 1, 4, 13, 21, 37] {
        assert!(!installed(state))
    }
}

#[test]
fn large_workshop_requires_verified_visibility_but_downloads_can_continue() {
    let expected: Vec<_> = (1..=375).collect();
    let none = BTreeSet::new();
    let cold = classify_workshop(&expected, &[], true, &none, |_| (5, true));
    assert_eq!(cold.ready.len(), 0);
    assert_eq!(cold.unresolved.len(), 375);
    let incomplete = classify_workshop(&expected, &expected, false, &none, |_| (5, true));
    assert_eq!(incomplete.unresolved.len(), 375);
    let ready = classify_workshop(&expected, &expected, true, &none, |_| (5, true));
    assert_eq!(ready.ready.len(), 375);
    assert!(ready.unresolved.is_empty());
    let downloading = BTreeSet::from([374, 375]);
    let partial = classify_workshop(&expected, &expected, true, &downloading, |id| {
        if id >= 374 {
            (17, false)
        } else {
            (5, true)
        }
    });
    assert_eq!(partial.ready.len(), 373);
    assert_eq!(partial.pending, vec![374, 375]);
    assert!(partial.unresolved.is_empty());
}

fn register(account: u32, index: usize, source: &Path) -> Result<(), String> {
    let l = catalog::locations()?;
    if l.account != account || !l.running {
        return Err("请登录对应的 Steam 账号后重新扫描".into());
    }
    let slot = saves::slot(&l, index)?;
    idle()?;
    let base = source.parent().ok_or(FAILED)?;
    let expected: Vec<u64> =
        serde_json::from_slice(&fs::read(base.join("workshop.json")).map_err(err)?).map_err(err)?;
    let seed = source.try_exists().map_err(err)?;
    if seed {
        saves::verify(&slot, "empty")?;
        saves::plain(source)?;
    }
    let mut batch = Vec::new();
    let skip_road = seed
        && source
            .join("persist.progression.json")
            .try_exists()
            .map_err(err)?;
    for key in opening_files(skip_road).filter(|_| seed) {
        let file = format!("persist.{key}.json");
        let path = source.join(&file);
        saves::plain(&path)?;
        let bytes = fs::read(path).map_err(err)?;
        if bytes.is_empty() || bytes.len() > 100 * 1024 * 1024 {
            return Err(FAILED.into());
        }
        batch.push((
            CString::new(format!("profile_{index}/{file}")).map_err(err)?,
            slot.join(file),
            bytes,
        ));
    }
    type Interface = *mut c_void;
    type Getter = unsafe extern "C" fn() -> Interface;
    type FileCheck = unsafe extern "C" fn(Interface, *const c_char) -> bool;
    type WriteFile = unsafe extern "C" fn(Interface, *const c_char, *const c_void, i32) -> bool;
    // Steamworks flat C API from the game's 64-bit installation. Resolve every
    // symbol before initialization. All buffers remain alive for synchronous calls.
    unsafe {
        let dll = Library::new(
            l.game
                .join("_windows")
                .join("win64")
                .join("steam_api64.dll"),
        )
        .map_err(err)?;
        let init = dll
            .get::<unsafe extern "C" fn() -> bool>(b"SteamAPI_Init")
            .map_err(err)?;
        let shutdown = dll
            .get::<unsafe extern "C" fn()>(b"SteamAPI_Shutdown")
            .map_err(err)?;
        let storage = dll
            .get::<Getter>(b"SteamAPI_SteamRemoteStorage_v016")
            .map_err(err)?;
        let user = dll.get::<Getter>(b"SteamAPI_SteamUser_v021").map_err(err)?;
        let utils = dll
            .get::<Getter>(b"SteamAPI_SteamUtils_v010")
            .map_err(err)?;
        let steam_id = dll
            .get::<unsafe extern "C" fn(Interface) -> u64>(b"SteamAPI_ISteamUser_GetSteamID")
            .map_err(err)?;
        let app_id = dll
            .get::<unsafe extern "C" fn(Interface) -> u32>(b"SteamAPI_ISteamUtils_GetAppID")
            .map_err(err)?;
        let exists = dll
            .get::<FileCheck>(b"SteamAPI_ISteamRemoteStorage_FileExists")
            .map_err(err)?;
        let write = dll
            .get::<WriteFile>(b"SteamAPI_ISteamRemoteStorage_FileWrite")
            .map_err(err)?;
        let remove = dll
            .get::<FileCheck>(b"SteamAPI_ISteamRemoteStorage_FileDelete")
            .map_err(err)?;
        let ugc = dll.get::<Getter>(b"SteamAPI_SteamUGC_v016").map_err(err)?;
        let count = dll
            .get::<unsafe extern "C" fn(Interface) -> u32>(
                b"SteamAPI_ISteamUGC_GetNumSubscribedItems",
            )
            .map_err(err)?;
        let enumerate = dll
            .get::<unsafe extern "C" fn(Interface, *mut u64, u32) -> u32>(
                b"SteamAPI_ISteamUGC_GetSubscribedItems",
            )
            .map_err(err)?;
        let state = dll
            .get::<unsafe extern "C" fn(Interface, u64) -> u32>(b"SteamAPI_ISteamUGC_GetItemState")
            .map_err(err)?;
        let info=dll.get::<unsafe extern "C" fn(Interface,u64,*mut u64,*mut c_char,u32,*mut u32)->bool>(b"SteamAPI_ISteamUGC_GetItemInstallInfo").map_err(err)?;
        let callbacks = dll
            .get::<unsafe extern "C" fn()>(b"SteamAPI_RunCallbacks")
            .map_err(err)?;
        if !init() {
            return Err("Steam 存储初始化失败，请重新登录后再试".into());
        }
        let result = (|| {
            let (remote, player, app) = (storage(), user(), utils());
            if remote.is_null()
                || player.is_null()
                || app.is_null()
                || steam_id(player) as u32 != account
                || app_id(app) != 262060
            {
                return Err(FAILED.into());
            }
            if !expected.is_empty() {
                let api = ugc();
                let start = Instant::now();
                let known_pending: BTreeSet<_> = expected
                    .iter()
                    .copied()
                    .filter(|id| {
                        let num = id.to_string();
                        protection::workshop_waiting(&l, &num)
                    })
                    .collect();
                let mut readiness =
                    classify_workshop(&expected, &[], false, &known_pending, |_| (0, false));
                if !api.is_null() {
                    let mut stable = 0;
                    let mut subscriptions = Vec::new();
                    loop {
                        callbacks();
                        let total = count(api);
                        if total > 1_000_000 {
                            break;
                        }
                        subscriptions.resize(total as usize, 0u64);
                        let returned = if total == 0 {
                            0
                        } else {
                            enumerate(api, subscriptions.as_mut_ptr(), total)
                        };
                        let complete = listed(total, returned, &mut subscriptions, &[]);
                        if !complete {
                            subscriptions.truncate(returned.min(total) as usize);
                            subscriptions.sort_unstable();
                        }
                        readiness = classify_workshop(
                            &expected,
                            &subscriptions,
                            complete,
                            &known_pending,
                            |id| {
                                let mut path = [0i8; 2048];
                                let mut size = 0;
                                let mut stamp = 0;
                                let flags = state(api, id);
                                (
                                    flags,
                                    installed(flags)
                                        && info(
                                            api,
                                            id,
                                            &mut size,
                                            path.as_mut_ptr(),
                                            path.len() as u32,
                                            &mut stamp,
                                        ),
                                )
                            },
                        );
                        if complete && readiness.unresolved.is_empty() {
                            stable += 1
                        } else {
                            stable = 0
                        }
                        if stable >= 6 {
                            break;
                        }
                        if start.elapsed() >= Duration::from_secs(30) {
                            // Allow the game to attempt the selected loadout after the bounded wait.
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(250));
                    }
                    readiness.timed_out = stable < 6;
                } else {
                    readiness.timed_out = true;
                }
                readiness.wait_ms = start.elapsed().as_millis() as u64;
                fs::write(
                    base.join("workshop-status.json"),
                    serde_json::to_vec(&readiness).map_err(err)?,
                )
                .map_err(err)?;
            }
            if !seed {
                return Ok(());
            }
            saves::verify(&slot, "empty")?;
            if batch
                .iter()
                .any(|(name, _, _)| exists(remote, name.as_ptr()))
            {
                return Err("Steam 仍记录了此槽位的文件，请同步并重新扫描或选择其他空槽".into());
            }
            // Publish persist.game.json last. On error remove only files created
            // by this batch that have not changed since our write.
            for (i, (name, path, bytes)) in batch.iter().enumerate() {
                let written = !exists(remote, name.as_ptr())
                    && write(
                        remote,
                        name.as_ptr(),
                        bytes.as_ptr().cast(),
                        bytes.len() as i32,
                    );
                if !written
                    || !exists(remote, name.as_ptr())
                    || fs::read(path).as_ref().ok() != Some(bytes)
                {
                    for (n, p, b) in batch[..i + usize::from(written)].iter().rev() {
                        if fs::read(p).as_ref().ok() == Some(b) {
                            remove(remote, n.as_ptr());
                        }
                    }
                    return Err(FAILED.into());
                }
            }
            Ok(())
        })();
        if result.is_ok() {
            if fs::write(base.join("ready"), []).is_err() {
                shutdown();
                return Err(FAILED.into());
            }
            if !expected.is_empty() {
                // Keep the application context through the initial mount phase.
                for _ in 0..1200 {
                    if base.join("stop").exists() || !base.exists() {
                        break;
                    }
                    callbacks();
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
        shutdown();
        result
    }
}
