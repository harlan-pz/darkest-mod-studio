#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod campaign;
mod catalog;
mod editor;
mod engine;
mod environment;
mod saves;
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
    let p = home()?.join("studio.json");
    if !data["profiles"].is_array() || data["version"] != 1 {
        return Err("无效的配置".into());
    }
    if p.exists() && catalog::json_file(&p).is_some() {
        fs::copy(&p, p.with_extension("previous.json")).map_err(err)?;
    }
    atomic(&p, &data.to_string())?;
    Ok(json!(true))
}
#[tauri::command]
fn export_json(data: Value) -> Result<String, String> {
    if !data["mods"].is_array() {
        return Err("不支持的导出格式".into());
    }
    let base = home()?.join("exports");
    fs::create_dir_all(&base).map_err(err)?;
    let file = base.join(format!(
        "{}-{}.json",
        if data["version"] == 3 {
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
    let prefs = catalog::json_file(&p);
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
    json!({"items":items.values().map(|x|&x.record).collect::<Vec<_>>(),"notes":n,"collisions":paths,"slots":saves::list(l),"game":l.game,"workshop":l.workshop,"account":l.account,"home":l.home,"official":catalog::official_profiles(l),"saved":prefs,"baseBuffs":base,"installedDlc":campaign::installed(&l.game),"dlcIcons":campaign::icons(&l.game),"environment":{"client":l.client,"running":l.running,"manual":l.manual,"workshop":l.workshop.is_dir()}})
}
#[tauri::command]
async fn scan(state: State<'_, Data>) -> Reply {
    let (items, result) = tauri::async_runtime::spawn_blocking(|| -> Result<_, String> {
        let loc = catalog::locations()?;
        let (items, notes) = catalog::scan(&loc);
        let result = summary(&loc, &items, notes);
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
#[tauri::command]
fn reveal(id: String, workshop: bool, state: State<Data>) -> Reply {
    let e = state.items.lock().map_err(err)?;
    let mut cmd = Command::new("explorer.exe");
    if id == "@game" {
        cmd.arg(catalog::locations()?.game);
    } else if id == "@home" {
        cmd.arg(home()?);
    } else {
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
fn build_options(items: &Catalog, ids: &[String]) -> Reply {
    let mut used = BTreeSet::new();
    let mut mods = vec![];
    for id in ids {
        let e = items
            .get(id)
            .ok_or_else(|| format!("缺少模组 {id}，请重新扫描"))?;
        if !used.insert(e.launch.to_string()) {
            return Err("存在重复的模组名称或工坊 ID".into());
        }
        if !e.root.join("project.xml").is_file() {
            return Err("模组已被移除，请重新扫描".into());
        }
        mods.push(&e.launch);
    }
    Ok(json!({"version":1,"mods":mods}))
}
fn start(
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
    let options = build_options(items, ids)?;
    let slot = saves::slot(l, i)?;
    saves::verify(&slot, token)?;
    let exe = l.game.join("_windows/win64/Darkest.exe");
    if !exe.is_file() {
        return Err("找不到游戏程序".into());
    }
    engine::check_dependencies(&l.game, items, ids)?;
    let mut cmd = Command::new(exe);
    let dir = l.home.join("launches");
    fs::create_dir_all(&dir).map_err(err)?;
    let file = dir.join(format!("{}.json", saves::now()));
    fs::write(&file, options.to_string()).map_err(err)?;
    if token != "empty" {
        saves::backup(l, i, token)?;
    }
    saves::verify(&slot, token)?;
    cmd.env("SteamAppId", "262060").arg("-skipvalidation");
    let profile = format!("steam_profile_{i}");
    cmd.current_dir(&l.game)
        .args(["-skipfeflow", "-profile", &profile, "-mod_profile"])
        .arg(&file);
    if let Some(c) = rules {
        if ids.iter().any(|id| {
            items[id]
                .files
                .iter()
                .any(|f| f.to_lowercase().starts_with("scripts/starting_save/"))
        }) {
            return Err("该方案包含自定义开局文件，请取消自定义战役设置或停用对应模组".into());
        }
        if c.unlock_buildings {
            cmd.arg("-skiptutorial");
        }
        campaign::seed(l, &slot, c)?;
    }
    let pid = match cmd.spawn() {
        Ok(child) => child.id(),
        Err(e) => {
            if rules.is_some() {
                let failed = slot.with_file_name(format!(".studio-start-failed-{}", saves::now()));
                fs::rename(&slot, &failed)
                    .map_err(|_| format!("启动失败，开局文件保留在 {}", slot.display()))?;
            }
            return Err(err(e));
        }
    };
    Ok(json!({"pid":pid,"file":file}))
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
#[tauri::command]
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
fn launch_result(file: String) -> Reply {
    let l = catalog::locations()?;
    let log = fs::read(l.game.join("app.log")).map_err(err)?;
    let text = String::from_utf8_lossy(&log).replace('\\', "/");
    let file = file.replace('\\', "/");
    let count = text
        .lines()
        .find(|s| s.contains("-mod_profile: applied ") && s.contains(&file))
        .and_then(|s| {
            s.split("applied ")
                .nth(1)?
                .split_whitespace()
                .next()?
                .parse::<u32>()
                .ok()
        });
    Ok(json!(count))
}
fn main() {
    tauri::Builder::default()
        .manage(Data::default())
        .invoke_handler(tauri::generate_handler![
            scan,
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
            launch_result
        ])
        .run(tauri::generate_context!())
        .expect("启动失败")
}
#[cfg(test)]
mod tests {
    use super::*;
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
        let v = build_options(&items, &ids).unwrap();
        assert_eq!(v["mods"][0]["name"], "7");
        assert_eq!(v["mods"][1]["name"], "甲");
        assert!(build_options(&items, &["s:7".into(), "s:7".into()]).is_err());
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
