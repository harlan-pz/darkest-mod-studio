//! Keep process, log, save and DME snapshots tied to one launch.
use super::*;
use std::{
    collections::BTreeMap,
    io::{Read, Seek, SeekFrom},
    process::Child,
    time::SystemTime,
};

pub struct Session {
    pub retried: Vec<u64>,
    pub warmups: Vec<steam_opening::Warmup>,
    pub workshop_init: Vec<steam_opening::WorkshopReadiness>,
    pub workshop_init_error: Option<String>,
    pub started: std::time::Instant,
    pub child: Child,
    pub game: PathBuf,
    pub slot: PathBuf,
    pub file: Option<PathBuf>,
    pub report: PathBuf,
    pub expected: Value,
    pub old_log: Option<SystemTime>,
    pub old_save: Option<SystemTime>,
    pub account: u32,
    pub index: usize,
    pub previous_token: String,
    pub last: Option<Value>,
    pub confirmed: Option<Value>,
    pub gameplay: bool,
}
pub fn stamp(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

// A valid snapshot can still describe an intermediate loadout. Only publish
// a discrepancy after the game has reached its interactive campaign state.
fn observe_mounts(
    last: &mut Option<Value>,
    confirmed: &mut Option<Value>,
    list: Value,
    gameplay: bool,
    running: bool,
) {
    if running {
        *last = Some(list.clone());
        if gameplay && (confirmed.is_none() || list != json!([])) {
            *confirmed = Some(list);
        }
    } else if last.is_none() {
        *last = Some(list);
    }
}

fn mounts(text: &str, pid: u32) -> Option<Value> {
    let mut lines = text.lines();
    let (owner, total) = lines.next()?.split_once('\t')?;
    if owner.parse::<u32>().ok()? != pid {
        return None;
    }
    let mut mods = vec![];
    for line in lines {
        let (source, name) = line.split_once('\t')?;
        if name.is_empty() || !matches!(source, "mod_local_source" | "Steam") {
            return None;
        }
        mods.push(json!({"source":source,"name":name}));
    }
    (mods.len() == total.parse::<usize>().ok()?).then(|| json!(mods))
}

fn compare(expected: &Value, actual: &Value) -> Value {
    let (Some(want), Some(got)) = (expected.as_array(), actual.as_array()) else {
        return Value::Null;
    };
    let missing = want.iter().filter(|m| !got.contains(m)).collect::<Vec<_>>();
    let extra = got.iter().filter(|m| !want.contains(m)).collect::<Vec<_>>();
    json!({"matched":want==got,"count":got.len(),"missing":missing,"extra":extra})
}
fn gameplay_started(text: &str) -> bool {
    text.lines().any(|line| {
        let Some((stamp, msg)) = line.split_once("] [INFO] [General] ") else {
            return false;
        };
        stamp.starts_with('[')
            && stamp.len() == 20
            && matches!(
                msg.trim(),
                "TownController: m_IsInputActive=1" | "DungeonController: m_IsInputActive=1"
            )
    })
}
// The same exit code can occur during loading, play or shutdown. Only use
// this launch's log. A mount or a save write does not prove the game was playable.
fn exit_phase(text: &str, complete: bool, seconds: u64) -> Option<&'static str> {
    let info = text.lines().filter_map(|line| {
        let (stamp, msg) = line.split_once("] [INFO] [General] ")?;
        (stamp.starts_with('[') && stamp.len() == 20).then(|| msg.trim())
    });
    // The last handler removed on both town and dungeon exits in Steam x64
    // captures. Other handlers are also removed during loading. PNG errors
    // may follow this sequence, but later gameplay invalidates the signal.
    let mut tail = info.clone().rev();
    if tail.next() == Some("Network::MultiplayerAPI::RemoveGameCommandHandler: Success: 1")
        && tail.next() == Some("Network::MultiplayerAPI::RemoveGameCommandHandler test 7366256")
        && tail.next() == Some("Network::MultiplayerAPI::RemoveGameCommandHandler 7366256")
    {
        return Some("shutdown");
    }
    let mut started = false;
    for msg in info {
        match msg {
            "TownController: m_IsInputActive=1" | "DungeonController: m_IsInputActive=1" => {
                return Some("gameplay");
            }
            "Game started... Windows plinth_main" => started = true,
            _ => {}
        }
    }
    // Missing middle chunks may contain the controller activation.
    (started && complete && seconds < 60).then_some("startup")
}

fn messages(text: &str) -> Value {
    let mut errors = BTreeMap::<String, usize>::new();
    let mut count = 0;
    for line in text.lines() {
        if let Some((_, message)) = line.split_once("[ERROR] ") {
            count += 1;
            let label = message
                .strip_prefix("[General] ")
                .unwrap_or(message)
                .trim()
                .chars()
                .take(260)
                .collect::<String>();
            if errors.len() < 80 || errors.contains_key(&label) {
                *errors.entry(label).or_default() += 1;
            }
        }
    }
    json!({"count":count,"messages":errors})
}
impl Session {
    pub fn poll(&mut self) -> Reply {
        let pid = self.child.id();
        let exit = self.child.try_wait().map_err(err)?;
        let elapsed = exit.map(|_| self.started.elapsed().as_secs());
        let log = self.game.join("app.log");
        let mut text = String::new();
        let mut complete = false;
        if stamp(&log) != self.old_log {
            if let Ok(mut f) = fs::File::open(log) {
                let mut bytes = vec![];
                let _ = (&mut f).take(2_000_000).read_to_end(&mut bytes);
                if let Ok(size) = f.metadata().map(|m| m.len()) {
                    complete = bytes.len() as u64 == size;
                    if size > 2_000_000 {
                        let _ =
                            f.seek(SeekFrom::Start(2_000_000.max(size.saturating_sub(512_000))));
                        bytes.push(b'\n');
                        let _ = f.take(512_000).read_to_end(&mut bytes);
                        complete = bytes.len() as u64 == size + 1;
                    }
                }
                text = String::from_utf8_lossy(&bytes).replace('\\', "/");
            }
        }
        let phase = elapsed
            .filter(|_| exit.is_some_and(|status| !status.success()))
            .and_then(|seconds| exit_phase(&text, complete, seconds));
        let applied = self
            .file
            .as_ref()
            .and_then(|f| launch_report(&text, &f.to_string_lossy().replace('\\', "/")));
        self.gameplay |= gameplay_started(&text);
        if self.gameplay || exit.is_some() {
            self.warmups.clear();
        }
        let shutting_down = exit_phase(&text, complete, 0) == Some("shutdown");
        if let Ok(raw) = fs::read_to_string(&self.report) {
            if let Some(list) = mounts(&raw, pid) {
                observe_mounts(
                    &mut self.last,
                    &mut self.confirmed,
                    list,
                    self.gameplay,
                    !shutting_down && exit.is_none(),
                );
            }
        }
        let actual = self
            .confirmed
            .as_ref()
            .map(|list| compare(&self.expected, list));
        let mount_pending_count = self
            .last
            .as_ref()
            .filter(|_| actual.is_none())
            .and_then(Value::as_array)
            .map(Vec::len);
        let path = self.slot.join("persist.game.json");
        let changed = stamp(&path) != self.old_save;
        let fresh = self.previous_token == "empty";
        let save = if changed || (exit.is_some() && fresh) {
            fs::read(&path)
                .ok()
                .and_then(|bytes| saves::read_dson(&bytes))
        } else {
            None
        };
        let updated = exit
            .and_then(|_| catalog::locations().ok())
            .filter(|l| {
                l.account == self.account
                    && saves::slot(l, self.index).ok().as_ref() == Some(&self.slot)
            })
            .and_then(|l| saves::summary(&l, self.index));
        let persisted = save.as_ref().map(|s| compare(&self.expected, &s["mods"]));
        Ok(
            json!({"pid":pid,"finished":exit.is_some(),"exitCode":exit.and_then(|s|s.code()),"failed":exit.is_some_and(|s|!s.success()),
          "exitPhase":phase,"elapsedSeconds":elapsed,"workshopRetry":self.retried,"workshopInit":self.workshop_init,"workshopInitError":self.workshop_init_error,
          "account":self.account,"slot":updated,"previousToken":self.previous_token,
          "incomplete":exit.is_some() && fresh && save.is_none(),"expected":self.expected.as_array().map(Vec::len),
          "actual":actual,"mountPendingCount":mount_pending_count,"persisted":persisted,"profile":applied,"errors":messages(&text)}),
        )
    }
}

#[tauri::command(async)]
pub fn launch_result(pid: u32, state: State<Data>) -> Reply {
    let mut session = state.session.lock().map_err(err)?;
    session
        .as_mut()
        .filter(|s| s.child.id() == pid)
        .ok_or("启动记录已过期")?
        .poll()
}

#[cfg(test)]
mod tests {
    use super::*;
    const START: &str =
        "[2026-12-30 10:59:46] [INFO] [General] Game started... Windows plinth_main\n";
    const TOWN: &str = "[2026-12-30 10:59:53] [INFO] [General] TownController: m_IsInputActive=1\n";
    const CLEANUP: &str = "\
[2026-12-30 10:59:54] [INFO] [General] Network::MultiplayerAPI::RemoveGameCommandHandler 7366256\r\n\r\n\
[2026-12-30 10:59:54] [INFO] [General] Network::MultiplayerAPI::RemoveGameCommandHandler test 7366256\r\n\
[2026-12-30 10:59:54] [INFO] [General] Network::MultiplayerAPI::RemoveGameCommandHandler: Success: 1\r\n";

    #[test]
    fn long_loading_snapshots_are_not_confirmed_until_gameplay() {
        let mods = json!((1..=384)
            .map(|id| json!({"source":"Steam","name":id.to_string()}))
            .collect::<Vec<_>>());
        let partial = json!(&mods.as_array().unwrap()[..9]);
        let mut last = None;
        let mut confirmed = None;
        for _ in 0..100 {
            observe_mounts(
                &mut last,
                &mut confirmed,
                partial.clone(),
                gameplay_started(START),
                true,
            );
            assert!(confirmed.is_none());
            assert_eq!(last.as_ref().unwrap().as_array().unwrap().len(), 9);
        }
        observe_mounts(
            &mut last,
            &mut confirmed,
            mods.clone(),
            gameplay_started(TOWN),
            true,
        );
        assert_eq!(compare(&mods, confirmed.as_ref().unwrap())["matched"], true);
        observe_mounts(&mut last, &mut confirmed, json!([]), true, false);
        assert_eq!(confirmed, Some(mods.clone()));
        let mut last = None;
        let mut confirmed = None;
        observe_mounts(&mut last, &mut confirmed, partial.clone(), false, true);
        observe_mounts(&mut last, &mut confirmed, partial.clone(), false, false);
        assert!(confirmed.is_none());
        observe_mounts(&mut last, &mut confirmed, partial, true, true);
        assert_eq!(
            compare(&mods, confirmed.as_ref().unwrap())["missing"]
                .as_array()
                .unwrap()
                .len(),
            375
        );
    }

    #[test]
    fn shutdown_requires_terminal_cleanup_not_playtime_or_a_single_handler() {
        let log = format!(
            "{START}{TOWN}{CLEANUP}[2026-12-30 10:59:54] [ERROR] [General] Error loading PNG\n"
        );
        assert_eq!(exit_phase(&log, true, 8), Some("shutdown"));
        assert_eq!(exit_phase(&log, false, 7200), Some("shutdown"));
        assert_eq!(
            exit_phase(&format!("{log}{TOWN}"), true, 9),
            Some("gameplay")
        );
        assert_eq!(
            exit_phase(&log.replace("7366256", "1667854960"), true, 9),
            Some("gameplay")
        );
    }

    #[test]
    fn startup_needs_positive_evidence_and_a_complete_short_log() {
        assert_eq!(exit_phase(START, true, 3), Some("startup"));
        assert_eq!(exit_phase(START, false, 3), None);
        assert_eq!(exit_phase(START, true, 60), None);
        assert_eq!(exit_phase("", true, 2), None);
        assert_eq!(exit_phase("", false, 7200), None);
        for town in [TOWN.to_owned(), TOWN.replace("Town", "Dungeon")] {
            assert_eq!(
                exit_phase(&format!("{START}{town}"), true, 5),
                Some("gameplay")
            );
        }
    }

    #[test]
    #[ignore = "uses local recorded game logs from DMS_LAUNCH_FIXTURE"]
    fn recorded_exit_phases() {
        let root = PathBuf::from(std::env::var_os("DMS_LAUNCH_FIXTURE").unwrap());
        let log = fs::read_to_string(root.join("full25.log")).unwrap();
        let town = log.find("TownController: m_IsInputActive=1").unwrap();
        let cleanup = log
            .rfind("Network::MultiplayerAPI::RemoveGameCommandHandler 7366256")
            .unwrap();
        assert_eq!(exit_phase(&log[..town], true, 7), Some("startup"));
        assert_eq!(exit_phase(&log[..cleanup], true, 13), Some("gameplay"));
        assert_eq!(exit_phase(&log, true, 14), Some("shutdown"));
    }

    #[test]
    #[ignore = "uses recorded game output from DMS_LAUNCH_FIXTURE"]
    fn recorded_launch_and_resume() {
        let root = PathBuf::from(std::env::var_os("DMS_LAUNCH_FIXTURE").unwrap());
        let options = catalog::json_file(&root.join("full.json")).unwrap();
        let want = &options["mods"];
        assert_eq!(want.as_array().unwrap().len(), 25);
        for run in ["full25", "resume25"] {
            let text = fs::read_to_string(root.join(format!("{run}.mounts"))).unwrap();
            let pid = text.split_once('\t').unwrap().0.parse().unwrap();
            let actual = mounts(&text, pid).unwrap();
            assert_eq!(compare(want, &actual)["matched"], true);
            let log = fs::read_to_string(root.join(format!("{run}.log"))).unwrap();
            if run == "full25" {
                assert_eq!(launch_report(&log, "full.json").unwrap()["applied"], 25);
                assert!(messages(&log)["messages"].to_string().contains("pirouette"));
            } else {
                assert!(launch_report(&log, "full.json").is_none());
            }
        }
        let persisted =
            saves::read_dson(&fs::read(root.join("resume25/persist.game.json")).unwrap()).unwrap();
        assert_eq!(compare(want, &persisted["mods"])["matched"], true);
        assert_eq!(persisted["rules"]["dlc"].as_array().unwrap().len(), 10);
    }
    #[test]
    #[ignore = "requires a real skipped mod capture in DMS_LAUNCH_FIXTURE"]
    fn recorded_partial_application() {
        let root = PathBuf::from(std::env::var_os("DMS_LAUNCH_FIXTURE").unwrap());
        let log = fs::read_to_string(root.join("negative.log")).unwrap();
        let manifest = catalog::json_file(&root.join("negative.json")).unwrap();
        let report = launch_report(&log, "negative.json").unwrap();
        let raw = fs::read_to_string(root.join("negative.mounts")).unwrap();
        let pid = raw.split_once('\t').unwrap().0.parse().unwrap();
        let actual = mounts(&raw, pid).unwrap();
        let result = compare(&manifest["mods"], &actual);
        assert_eq!(result["matched"], false);
        assert_eq!(report["applied"], 24);
        assert_eq!(report["applied"], result["count"]);
        assert_eq!(
            result["missing"],
            json!([{"name":"9999999999999","source":"Steam"}])
        );
        assert_eq!(report["skipped"], json!(["'9999999999999' (Steam)"]));
    }
    #[test]
    fn require_pid_length_and_exact_order() {
        let text = "77\t2\nSteam\t1689234891\nmod_local_source\t本地 项\n";
        assert!(mounts(text, 78).is_none());
        assert!(mounts("77\t2\nSteam\t1\n", 77).is_none());
        let list = mounts(text, 77).unwrap();
        assert_eq!(compare(&list, &list)["matched"], true);
        assert_eq!(compare(&list, &json!([list[1], list[0]]))["matched"], false);
        assert_eq!(
            compare(&list, &json!([list[1]]))["missing"][0]["name"],
            "1689234891"
        );
        assert_eq!(
            messages("[ERROR] [General] missing\n[ERROR] [General] missing")["messages"]["missing"],
            2
        );
    }
}
