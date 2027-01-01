#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod campaign;
mod catalog;
mod checks;
mod editor;
mod engine;
mod environment;
mod monitor;
mod packs;
mod protection;
mod saves;
mod steam_opening;
mod workshop;
use catalog::{Catalog, Locations};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};
use tauri::State;
type Reply = Result<Value, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Default)]
struct Data {
    transfers: packs::Transfers,
    session: Mutex<Option<monitor::Session>>,
    items: Mutex<Catalog>,
    trinket_images: Mutex<editor::trinkets::Images>,
    monster_images: Mutex<editor::trinkets::Images>,
    ops: Mutex<()>,
}
fn home() -> Result<PathBuf, String> {
    let p = dirs::data_local_dir()
        .ok_or("找不到本地数据目录")?
        .join("DarkestModStudio");
    fs::create_dir_all(&p).map_err(err)?;
    Ok(p)
}
fn atomic(dst: &Path, data: &str) -> Result<(), String> {
    let tmp = dst.with_extension("new");
    fs::write(&tmp, data).map_err(err)?;
    fs::rename(tmp, dst).map_err(err)
}
#[tauri::command]
fn save_data(data: Value, state: State<Data>) -> Reply {
    let _lock = state.ops.lock().map_err(err)?;
    write_settings(&home()?, data)
}
fn write_settings(root: &Path, mut data: Value) -> Reply {
    protection::protect(root)?;

    let p = root.join("studio.json");
    if !data["profiles"].is_array() || data["version"] != 1 {
        return Err("无效的配置".into());
    }
    data["studioVersion"] = json!(env!("CARGO_PKG_VERSION"));
    if p.exists() && protection::settings(&p).is_some() {
        fs::copy(&p, p.with_extension("previous.json")).map_err(err)?;
    }
    atomic(&p, &data.to_string())?;
    Ok(json!(true))
}
#[tauri::command]
fn export_json(data: Value) -> Result<String, String> {
    if !data["mods"].is_array() && data["format"] != "dms-rules" {
        return Err("不支持的导出格式".into());
    }
    let base = home()?.join("exports");
    fs::create_dir_all(&base).map_err(err)?;
    let file = base.join(format!(
        "{}-{}.json",
        if data["format"] == "dms-order" {
            "order"
        } else if data["format"] == "dms-rules" {
            "rules"
        } else if data["version"] == 3 {
            "profile"
        } else {
            "launch"
        },
        saves::now()
    ));
    fs::write(&file, serde_json::to_vec_pretty(&data).map_err(err)?).map_err(err)?;
    Ok(file.to_string_lossy().into())
}
fn summary(l: &Locations, items: &Catalog, notes: Vec<String>) -> Value {
    let mut paths = std::collections::BTreeMap::<String, Vec<&String>>::new();
    for (id, item) in items {
        for file in &item.files {
            paths.entry(file.to_lowercase()).or_default().push(id);
        }
    }
    paths.retain(|_, ids| ids.len() > 1);
    let mut n = notes;
    let p = l.home.join("studio.json");
    let prefs = protection::settings(&p);
    if p.exists() && prefs.is_none() {
        n.push("配置损坏，请先检查 studio.previous.json".to_owned());
    }
    let mut base = BTreeSet::new();
    for file in walkdir::WalkDir::new(l.game.join("shared/buffs"))
        .into_iter()
        .chain(walkdir::WalkDir::new(l.game.join("dlc")).into_iter())
        .flatten()
        .filter(|f| f.file_name().to_string_lossy().ends_with(".buffs.json"))
    {
        if let Some(v) = catalog::json_file(file.path()) {
            for buff in v["buffs"].as_array().into_iter().flatten() {
                if let Some(id) = buff["id"].as_str() {
                    base.insert(format!("buffs:{id}"));
                }
            }
        }
    }
    json!({"subscribed": environment::active_subscriptions(l),"items":items.values().map(|x|&x.record).collect::<Vec<_>>(),"notes":n,"collisions":paths,"slots":saves::list(l),"game":l.game,"workshop":l.workshop,"account":l.account,"home":l.home,"official":catalog::official_profiles(l),"saved":prefs,"baseBuffs":base,"installedDlc":campaign::installed(&l.game),"dlcIcons":campaign::icons(&l.game),"environment":{"client":l.client,"running":l.running,"manual":l.manual,"workshop":l.workshop.is_dir()}})
}
#[tauri::command]
async fn scan(state: State<'_, Data>) -> Reply {
    let (items, result) = tauri::async_runtime::spawn_blocking(|| -> Result<_, String> {
        let backup = protection::protect(&home()?)?;
        let loc = catalog::locations()?;
        let (items, notes) = catalog::scan(&loc);
        let mut result = summary(&loc, &items, notes);
        result["upgradeBackup"] = json!(backup);
        Ok((items, result))
    })
    .await
    .map_err(err)??;
    *state.items.lock().map_err(err)? = items;
    Ok(result)
}
#[tauri::command]
fn media(id: String, index: usize, state: State<Data>) -> Result<String, String> {
    let e = state.items.lock().map_err(err)?;
    catalog::picture(e.get(&id).ok_or("找不到模组")?, index)
}
#[tauri::command]
fn files(id: String, state: State<Data>) -> Reply {
    let e = state.items.lock().map_err(err)?;
    Ok(json!(e.get(&id).ok_or("找不到模组")?.files))
}
fn project_url(id: &str) -> Option<&'static str> {
    match id {
        "@github" => Some("https://github.com/harlan-pz/darkest-mod-studio"),
        "@guide-zh" => {
            Some("https://github.com/harlan-pz/darkest-mod-studio/blob/main/docs/guide.zh-CN.md")
        }
        "@guide-en" => {
            Some("https://github.com/harlan-pz/darkest-mod-studio/blob/main/docs/guide.en.md")
        }
        _ => None,
    }
}
#[tauri::command]
fn reveal(id: String, workshop: bool, state: State<Data>) -> Reply {
    let mut cmd = Command::new("explorer.exe");
    if let Some(url) = project_url(&id) {
        cmd.arg(url);
    } else if id == "@game" {
        cmd.arg(catalog::locations()?.game);
    } else if id == "@exports" {
        cmd.arg(home()?.join("exports"));
    } else if id == "@home" {
        cmd.arg(home()?);
    } else {
        let e = state.items.lock().map_err(err)?;
        let item = e.get(&id).ok_or("找不到模组")?;
        if workshop {
            let num = item.record["published"]
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|v| *v > 0)
                .ok_or("没有工坊 ID")?;
            cmd.arg(format!(
                "https://steamcommunity.com/sharedfiles/filedetails/?id={num}"
            ));
        } else {
            cmd.arg(&item.root);
        }
    }
    cmd.spawn().map_err(err)?;
    Ok(json!(true))
}
fn idle() -> Result<(), String> {
    let base = std::env::var_os("SystemRoot").ok_or("无法检查游戏进程")?;
    let p = Command::new(PathBuf::from(base).join("System32/tasklist.exe"))
        .args(["/FI", "IMAGENAME eq Darkest.exe", "/FO", "CSV", "/NH"])
        .creation_flags(0x08000000)
        .output()
        .map_err(err)?;
    if !p.status.success()
        || String::from_utf8_lossy(&p.stdout)
            .to_lowercase()
            .contains("darkest.exe")
    {
        return Err("请先退出游戏并等待同步完成".into());
    }
    Ok(())
}
fn build_options(items: &Catalog, ids: &[String]) -> Value {
    let mut mods = vec![];
    for id in ids {
        if let Some(entry) = items.get(id) {
            mods.push(entry.launch.clone());
        } else if let Some(name) = id
            .strip_prefix("s:")
            .filter(|name| name.parse::<u64>().is_ok())
        {
            mods.push(json!({"source":"Steam","name":name}));
        }
        // An unresolved local ID has no reliable title to put in the game's list.
    }
    json!({"version":1,"mods":mods})
}
fn check_workshop(l: &Locations, items: &Catalog, ids: &[String]) -> Result<(), String> {
    let Some(active) = environment::active_subscriptions(l) else {
        return Ok(());
    };
    let missing: Vec<_> = ids
        .iter()
        .filter_map(|id| {
            let num = id.strip_prefix("s:")?;
            (!active.contains(num)).then(|| {
                let title = items
                    .get(id)
                    .and_then(|item| item.record["title"].as_str())
                    .unwrap_or(num);
                format!("{title} ({num})")
            })
        })
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "当前 Steam 账号未订阅或已禁用以下模组，请在创意工坊订阅或启用，等待同步后重新扫描：{}",
            missing.join("、")
        ));
    }
    Ok(())
}

fn needs_profile(saved: &Value, options: &Value) -> bool {
    saved["empty"] == true || saved["mods"] != options["mods"]
}

fn check_sunward_dlc(saved: &Value, rules: Option<&campaign::Rules>) -> Result<(), String> {
    // The transition animation is needed even on the Old Road.
    let missing = if saved["empty"] == true {
        !rules.is_some_and(|r| r.dlc.iter().any(|id| id == "color_of_madness"))
    } else {
        saved["rules"]["dlc"]
            .as_array()
            .is_some_and(|list| !list.iter().any(|id| id == "color_of_madness"))
    };
    if missing {
        return Err(
            "朝日群岛需要「疯狂之色」。请在战役大厅的模组页启用该 DLC，已有战役需先保存更改。"
                .into(),
        );
    }
    Ok(())
}

fn opening_issues(
    l: &Locations,
    items: &Catalog,
    ids: &[String],
    rules: &campaign::Rules,
) -> Vec<Value> {
    let mut issues = Vec::new();
    if let Err(issue) = campaign::check_opening(&l.game, ids.iter().filter_map(|id| items.get(id)))
    {
        let fallback = !issue.party_mismatch || rules.skip_road;
        issues.push(json!({"block":false,"kind":if fallback {"template_fallback"} else {"template"},"owner":issue.owner,"detail":issue.detail}));
        if fallback {
            return issues;
        }
    }
    // Exercise custom template conversion in a disposable directory before offering launch.
    // A failed conversion can use the game's native opening, with no seeded slot to undo.
    let prepared = tempfile::tempdir().map_err(err).and_then(|dir| {
        campaign::seed(
            l,
            &dir.path().join("opening"),
            rules,
            ids.iter().filter_map(|id| items.get(id)),
        )
    });
    if let Err(detail) = prepared {
        issues.push(json!({"block":false,"kind":"template_fallback","detail":detail}));
    }
    issues
}

fn start(
    state: &Data,
    l: &Locations,
    items: &Catalog,
    i: usize,
    token: &str,
    ids: &[String],
    rules: Option<&campaign::Rules>,
) -> Reply {
    if rules.is_some() && token != "empty" {
        return Err("自定义开局只适用于空槽".into());
    }
    let options = build_options(items, ids);
    let slot = saves::slot(l, i)?;
    let saved = saves::verify(&slot, token)?;
    if saved["recovery"].is_string() {
        return Err("未完成的开局只能备份、清空或恢复".into());
    }
    let exe = l.game.join("_windows/win64/Darkest.exe");
    if !exe.is_file() {
        return Err("找不到游戏程序".into());
    }
    let mut cmd = Command::new(exe);
    if token != "empty" {
        saves::automatic(l, i, token)?;
    }
    saves::verify(&slot, token)?;
    cmd.env("SteamAppId", "262060").arg("-skipvalidation");
    let profile = format!("steam_profile_{i}");
    cmd.current_dir(&l.game)
        .args(["-skipfeflow", "-profile", &profile]);
    // Reapplying an unchanged list can discard entries the game's profile importer skips.
    let dir = l.home.join("launches");
    fs::create_dir_all(&dir).map_err(err)?;
    let run = dir.join(format!("{}", saves::now()));
    let report = run.with_extension("mounts");
    cmd.env("DMS_MOUNT_REPORT", &report);
    let log = l.game.join("app.log");
    let mut old_log = monitor::stamp(&log);
    let old_save = monitor::stamp(&slot.join("persist.game.json"));
    let file = if needs_profile(&saved, &options) {
        let file = run.with_extension("json");
        fs::write(&file, options.to_string()).map_err(err)?;
        cmd.arg("-mod_profile").arg(&file);
        Some(file)
    } else {
        None
    };
    if let Some(c) = rules {
        if c.unlock_buildings {
            cmd.arg("-skiptutorial");
        }
    }
    let (warmup, mut workshop_init_error) =
        match steam_opening::prepare(l, i, rules, ids, ids.iter().filter_map(|id| items.get(id))) {
            Ok(warmup) => (warmup, None),
            Err(reason) if rules.is_none() => (None, Some(reason)),
            Err(reason) => return Err(reason),
        };
    let mut workshop_init = Vec::new();
    if let Some(readiness) = warmup.as_ref().and_then(|w| w.readiness.clone()) {
        workshop_init.push(readiness);
    }
    let mut warmups: Vec<_> = warmup.into_iter().collect();
    let current = catalog::locations()?;
    if current.account != l.account || current.game != l.game || current.steam != l.steam {
        return Err("Steam 账号或游戏路径已变化，请重新扫描".into());
    }
    if rules.is_none() {
        saves::verify(&slot, token)?;
    }
    let workshop_file = file
        .as_ref()
        .filter(|_| ids.iter().any(|id| id.starts_with("s:")));
    // A custom start has already been registered once. A retry must neither
    // re-seed it nor treat that just-created slot as empty.
    let baseline = if workshop_file.is_some() {
        saves::describe(&slot)?["token"]
            .as_str()
            .ok_or("无法确认存档状态")?
            .to_owned()
    } else {
        String::new()
    };
    if rules.is_none() && workshop_file.is_some() && baseline != token {
        return Err("存档已变化，请重新扫描".into());
    }
    let mut retried = Vec::new();
    let mut started;
    let child = loop {
        started = std::time::Instant::now();
        let mut child = match cmd.spawn() {
            Ok(child) => child,
            Err(e) => {
                if rules.is_some() {
                    // Keep the seeded slot visible to backup and recovery.
                    return Err(format!(
                        "启动失败，开局文件保留在 {}。请重新扫描后备份并清空该槽。{e}",
                        slot.display()
                    ));
                }
                return Err(err(e));
            }
        };
        let Some(path) = workshop_file else {
            break child;
        };
        if !retried.is_empty() {
            break child;
        }
        let missed = workshop::check_import(
            &mut child,
            &log,
            path,
            options["mods"].as_array().unwrap(),
            &slot,
            &baseline,
            started,
            workshop_init
                .last()
                .map(|r| r.pending.as_slice())
                .unwrap_or(&[]),
        )?;
        if missed.is_empty() {
            break child;
        }
        retried = missed;
        std::thread::sleep(std::time::Duration::from_millis(900));
        idle()?;
        let current = catalog::locations()?;
        if current.account != l.account || current.game != l.game || current.steam != l.steam {
            return Err("Steam 账号或游戏路径已变化，请重新扫描".into());
        }
        saves::verify(&slot, &baseline)?;
        if fs::read(path).map_err(err)? != options.to_string().as_bytes() {
            return Err("启动清单已变化，请重新扫描".into());
        }
        // Re-query Steam after a failed handoff, keeping the first context alive
        // until the second helper is ready. Never seed the campaign twice.
        match steam_opening::prepare(&current, i, None, ids, std::iter::empty()) {
            Ok(next_warmup) => {
                if let Some(readiness) = next_warmup.as_ref().and_then(|w| w.readiness.clone()) {
                    workshop_init.push(readiness);
                }
                warmups.extend(next_warmup);
            }
            Err(reason) => workshop_init_error = Some(reason),
        }
        idle()?;
        let current = catalog::locations()?;
        if current.account != l.account || current.game != l.game || current.steam != l.steam {
            return Err("Steam 账号或游戏路径已变化，请重新扫描".into());
        }
        saves::verify(&slot, &baseline)?;
        if fs::read(path).map_err(err)? != options.to_string().as_bytes() {
            return Err("启动清单已变化，请重新扫描".into());
        }
        old_log = monitor::stamp(&log);
    };
    let pid = child.id();
    *state.session.lock().map_err(err)? = Some(monitor::Session {
        started,
        retried,
        warmups,
        workshop_init,
        workshop_init_error,
        child,
        slot,
        game: l.game.clone(),
        report,
        file,
        old_log,
        old_save,
        expected: options["mods"].clone(),
        account: l.account,
        index: i,
        previous_token: token.to_owned(),
        last: None,
        confirmed: None,
        gameplay: false,
    });
    Ok(json!({"pid":pid}))
}
#[derive(serde::Deserialize)]
struct Request {
    action: String,
    account: u32,
    steam: bool,
    index: usize,
    token: String,
    key: Option<u64>,
    ids: Vec<String>,
    rules: Option<campaign::Rules>,
    edits: Option<editor::Changes>,
    #[serde(default)]
    english: bool,
}
#[tauri::command(async)]
fn operate(req: Request, state: State<Data>) -> Reply {
    let _lock = state.ops.lock().map_err(err)?;
    let l = catalog::locations()?;
    if !req.steam {
        return Err("仅支持 Steam 战役".into());
    }
    if req.account != l.account || l.account == 0 {
        return Err("Steam 账号发生变化，重新登录并扫描".into());
    }
    idle()?;
    if matches!(
        req.action.as_str(),
        "inspect_save" | "edit_save" | "options" | "preflight"
    ) {
        let saved = saves::verify(&saves::slot(&l, req.index)?, &req.token)?;
        if saved["recovery"].is_string() {
            return Err("未完成的开局只能备份、清空或恢复".into());
        }
        if req.action == "preflight" {
            let items = state.items.lock().map_err(err)?;
            let mut issues = checks::inspect(&l, &items, &req.ids, &saved, req.rules.as_ref());
            for id in &req.ids {
                if items
                    .get(id)
                    .is_some_and(|item| !item.root.join("project.xml").is_file())
                {
                    issues.push(
                        json!({"block":true,"kind":"missing","owner":id,"detail":"project.xml"}),
                    );
                }
            }
            if let Err(reason) = engine::check_dependencies(&l.game, &items, &req.ids) {
                issues.push(json!({"block":false,"kind":"engine","detail":reason}));
            }
            if req.ids.iter().any(|id| id.starts_with("s:"))
                && environment::active_subscriptions(&l).is_none()
            {
                issues.push(json!({"block":false,"kind":"cache","detail":"无法读取 Steam 订阅缓存，请在启动后核对实际挂载。"}));
            }
            if let Some(rules) = &req.rules {
                issues.extend(opening_issues(&l, &items, &req.ids, rules));
            }
            if let Err(reason) = check_workshop(&l, &items, &req.ids) {
                issues.push(json!({"block":true,"kind":"steam","detail":reason}));
            }
            let active = environment::active_subscriptions(&l);
            let pending: Vec<_> = req
                .ids
                .iter()
                .filter_map(|id| {
                    let num = id
                        .strip_prefix("s:")
                        .filter(|s| s.parse::<u64>().is_ok_and(|n| n > 0))?;
                    (active.as_ref().is_none_or(|a| a.contains(num))
                        && protection::workshop_waiting(&l, num))
                    .then_some((id, num))
                })
                .collect();
            if !pending.is_empty() {
                // The selected IDs remain in the plan; only Steam decides whether they mount.
                issues.retain(|issue| {
                    !(issue["kind"] == "missing"
                        && pending
                            .iter()
                            .any(|(id, _)| issue["owner"].as_str() == Some(id.as_str())))
                });
                let labels = pending
                    .iter()
                    .map(|(id, num)| {
                        let title = items
                            .get(*id)
                            .and_then(|m| m.record["title"].as_str())
                            .unwrap_or(num);
                        format!("{title} ({num})")
                    })
                    .collect::<Vec<_>>();
                issues.push(json!({"block":false,"kind":"workshop_pending","count":pending.len(),
                    "detail":format!("以下所选工坊项目可能仍在下载、更新或等待同步。建议在 Steam 下载页面确认完成后重新扫描。可以继续启动，游戏可能跳过这些模组，已有战役的内容可能受影响。\n{}", labels.join("、"))}));
            }
            if req.ids.iter().any(|id| {
                items
                    .get(id)
                    .is_some_and(|e| e.record["published"] == "1689234891")
            }) {
                if let Err(reason) = check_sunward_dlc(&saved, req.rules.as_ref()) {
                    issues.push(json!({"block":true,"kind":"dlc","detail":reason}));
                }
            }
            return Ok(json!(issues));
        }
    }
    match req.action.as_str() {
        "inspect_save" => {
            let items = state.items.lock().map_err(err)?;
            return editor::inspect(&l, req.index, &req.token, &items, req.english);
        }
        "edit_save" => {
            let items = state.items.lock().map_err(err)?;
            return editor::apply(
                &l,
                req.index,
                &req.token,
                req.edits.as_ref().ok_or("未提供存档修改")?,
                &items,
            );
        }
        "remove_campaign" => saves::remove_campaign(&l, req.index, &req.token)?,
        "options" => campaign::apply(
            &l,
            req.index,
            &req.token,
            req.rules.as_ref().ok_or("缺少战役规则")?,
        )?,
        "backup" => {
            saves::backup(&l, req.index, &req.token)?;
        }
        "restore" => saves::restore(&l, req.index, &req.token, req.key.ok_or("未选备份")?)?,
        "launch" => {
            let guard = state.items.lock().map_err(err)?;
            return start(
                &state,
                &l,
                &guard,
                req.index,
                &req.token,
                &req.ids,
                req.rules.as_ref(),
            );
        }
        _ => return Err("未知操作".into()),
    }
    Ok(json!(saves::list(&l)))
}
#[tauri::command]
fn promote_nested(id: String, state: State<Data>) -> Reply {
    let _lock = state.ops.lock().map_err(err)?;
    idle()?;
    let items = state.items.lock().map_err(err)?;
    catalog::promote(&catalog::locations()?, items.get(&id).ok_or("找不到模组")?)?;
    Ok(json!(true))
}
#[tauri::command]
fn repair_folder(id: String, target: String, data: Value, state: State<Data>) -> Reply {
    let _lock = state.ops.lock().map_err(err)?;
    idle()?;
    let items = state.items.lock().map_err(err)?;
    let loc = catalog::locations()?;
    if items.contains_key(&format!("l:{target}")) {
        return Err("顶层已有同名目录，请先更名".into());
    }
    let item = items.get(&id).ok_or("找不到模组")?;
    catalog::repair_folder(&loc, item, &target, || write_settings(&loc.home, data))
}
fn launch_report(text: &str, file: &str) -> Option<Value> {
    let mut skipped = vec![];
    for line in text.lines() {
        let Some((_, msg)) = line.split_once("-mod_profile: ") else {
            continue;
        };
        if msg.starts_with("accepted ") {
            skipped.clear();
        } else if let Some(item) = msg
            .strip_prefix("mod ")
            .and_then(|s| s.strip_suffix(" is not installed; skipping"))
        {
            skipped.push(item);
        } else if let Some(rest) = msg.strip_prefix("applied ") {
            if rest.contains(file) {
                let applied = rest.split_whitespace().next()?.parse::<u32>().ok()?;
                return Some(json!({"applied":applied, "skipped":skipped}));
            }
            skipped.clear();
        }
    }
    None
}
fn main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|v| v == steam_opening::SWITCH)
    {
        std::process::exit(if steam_opening::helper().is_ok() {
            0
        } else {
            1
        });
    }
    tauri::Builder::default()
        .manage(Data::default())
        .on_window_event(|window, event| {
            use tauri::Manager;
            if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = event {
                if let Ok(mut paths_in) = window.state::<Data>().transfers.drop.lock() {
                    *paths_in = paths.clone();
                }
                if let Some(webview) = window.get_webview_window(window.label()) {
                    let _ = webview.eval("window.dispatchEvent(new Event('studio-drop'))");
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            scan,
            packs::transfer,
            editor::impact::impact_report,
            editor::impact::preview::impact_preview,
            engine::engine,
            editor::trinkets::trinkets,
            editor::trinkets::trinket_icons,
            editor::monsters::monsters,
            editor::monsters::monster_icons,
            files,
            media,
            environment::pick_game,
            environment::reset_game,
            save_data,
            export_json,
            operate,
            reveal,
            promote_nested,
            repair_folder,
            protection::export_diagnostic,
            protection::workshop_status,
            monitor::launch_result
        ])
        .run(tauri::generate_context!())
        .expect("启动失败")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_links_are_fixed_and_localized() {
        let repo = "https://github.com/harlan-pz/darkest-mod-studio";
        assert_eq!(project_url("@github"), Some(repo));
        for (id, lang) in [("@guide-zh", "zh-CN"), ("@guide-en", "en")] {
            let url = format!("{repo}/blob/main/docs/guide.{lang}.md");
            assert_eq!(project_url(id), Some(url.as_str()));
        }
        for id in ["@home", "s:1689234891", "https://example.org", "@guide-fr"] {
            assert_eq!(project_url(id), None);
        }
    }
    #[test]
    fn keep_saved_order_only_for_an_exact_resume() {
        let steam = json!({"name":"1689234891","source":"Steam"});
        let local = json!({"name":"Strong Start","source":"mod_local_source"});
        let saved = json!({"mods":[local,steam]});
        assert!(!needs_profile(
            &saved,
            &json!({"version":1,"mods":[local,steam]})
        ));
        assert!(needs_profile(&saved, &json!({"mods":[steam,local]})));
        assert!(needs_profile(&saved, &json!({"mods":[]})));
        assert!(needs_profile(
            &json!({"empty":true,"mods":[]}),
            &json!({"mods":[]})
        ));
    }
    #[test]
    fn sunward_requires_active_dlc_when_known() {
        assert!(check_sunward_dlc(&json!({"empty":true}), None).is_err());
        assert!(check_sunward_dlc(&json!({"rules":{"dlc":[]}}), None).is_err());
        assert!(check_sunward_dlc(&json!({"rules":{"dlc":["color_of_madness"]}}), None).is_ok());
        assert!(check_sunward_dlc(&json!({"rules":null}), None).is_ok());
    }
    #[test]
    fn partial_launch_lists_only_this_launchs_skipped_items() {
        let log = "[WARNING] -mod_profile: mod 'previous' (Steam) is not installed; skipping\n\
                   [INFO] -mod_profile: accepted 'test.json'; loadout will be applied before mods mount\n\
                   [WARNING] -mod_profile: mod '1689234891' (Steam) is not installed; skipping\n\
                   [INFO] -mod_profile: applied 6 mods from 'test.json'";
        assert_eq!(
            launch_report(log, "test.json"),
            Some(json!({"applied":6,"skipped":["'1689234891' (Steam)"]}))
        );
        assert!(launch_report(log, "other.json").is_none());
    }
    #[test]
    fn order_and_source() {
        let mut items = Catalog::new();
        let dir = std::env::temp_dir().join(format!("dms-options-{}", saves::now()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("project.xml"), "").unwrap();
        for (id, name, steam) in [("s:7", "7", true), ("l:test", "甲", false)] {
            items.insert(
                id.into(),
                catalog::Entry {
                    root: dir.clone(),
                    launch: json!({"name":name,"source":if steam{"Steam"}else{"mod_local_source"}}),
                    record: json!({"steam":steam}),
                    ..Default::default()
                },
            );
        }
        let ids = vec!["s:7".into(), "l:test".into()];
        let v = build_options(&items, &ids);
        assert_eq!(v["mods"][0]["name"], "7");
        assert_eq!(v["mods"][1]["name"], "甲");
        let repeated = build_options(&items, &["s:7".into(), "s:7".into()]);
        assert_eq!(repeated["mods"], json!([v["mods"][0], v["mods"][0]]));
        let missing = build_options(&items, &["s:99".into(), "l:gone".into(), "s:7".into()]);
        assert_eq!(
            missing["mods"],
            json!([{"source":"Steam","name":"99"}, v["mods"][0]])
        );
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    #[ignore = "requires an installed game"]
    fn local_catalog() {
        let l = catalog::locations().unwrap();
        let (c, notes) = catalog::scan(&l);
        let v = summary(&l, &c, notes);
        println!("found {} mods, warnings: {}", c.len(), v["notes"]);
        for slot in v["slots"].as_array().unwrap() {
            if slot["empty"] != true {
                println!(
                    "slot {} steam={} mods={} error={}",
                    slot["index"],
                    slot["steam"],
                    slot["mods"].as_array().unwrap().len(),
                    slot["error"]
                )
            }
        }
        assert!(!c.is_empty());
    }
}
