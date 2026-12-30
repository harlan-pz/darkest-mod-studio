use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};

// Inputs are either indexed PNG paths or components of a standard hero sprite.
// Never accept an arbitrary disk path or return binary files of another type.
fn component(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 160
        && !s.contains(['/', '\\', ':', '\0'])
        && !s.starts_with('.')
        && !s.ends_with([' ', '.'])
}
pub(super) fn sprite(
    game: &Path,
    sources: &Sources,
    hero: &str,
    skin: &str,
    action: &str,
) -> Reply {
    if ![hero, skin, action].iter().all(|s| component(s)) {
        return Err("Invalid sprite".into());
    }
    let mut roots = sources
        .iter()
        .map(|(id, e)| (e.root.clone(), id.clone()))
        .collect::<Vec<_>>();
    roots.extend(
        trinkets::official(game)
            .into_iter()
            .map(|(p, _)| (p, String::new())),
    );
    let find = |rel: &str, limit: u64| {
        let (root, id) = roots.iter().find(|(r, _)| r.join(rel).is_file())?;
        Some((id.clone(), read(root, &root.join(rel), limit)?))
    };
    let dir = format!("heroes/{hero}");
    let base = format!("{hero}.sprite.{action}");
    let folder = format!("{dir}/{hero}_{skin}");
    let portrait = find(&format!("{folder}/{hero}_portrait_roster.png"), 1_000_000)
        .filter(|(_, v)| v.starts_with(b"\x89PNG\r\n\x1a\n"));
    let mut data = json!({"portrait":portrait.as_ref().map(|(_,v)|STANDARD.encode(v)),"portraitId":portrait.map(|(id,_)|id)});
    let Some((image_id, png)) = find(&format!("{folder}/anim/{base}.png"), 24_000_000) else {
        return Ok(data);
    };
    let Some((atlas_id, atlas)) = find(&format!("{dir}/anim/{base}.atlas"), 2_000_000) else {
        return Ok(data);
    };
    let Some((bone_id, skel)) = find(&format!("{dir}/anim/{base}.skel"), 8_000_000) else {
        return Ok(data);
    };
    data["sources"] = json!([image_id, atlas_id, bone_id]);
    if let Ok(mut sheet) = hero_workshop::preview_sheet(&atlas, &png) {
        sheet["skel"] = json!(STANDARD.encode(skel));
        data["sheet"] = sheet;
    }
    Ok(data)
}

#[tauri::command]
pub(crate) async fn impact_preview(
    ids: Vec<String>,
    path: Option<String>,
    pose: Option<[String; 3]>,
    state: State<'_, Data>,
) -> Reply {
    let sources = selected(ids, &state)?;
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(key) = path.filter(|s| s.ends_with(".png")) {
            for (_, e) in sources {
                if let Some(file) = e.files.iter().find(|name| name.to_lowercase() == key) {
                    return catalog::png(&e.root, &e.root.join(file), 12_000_000)
                        .map(Value::String);
                }
            }
        } else if let Some([hero, skin, action]) = pose {
            return sprite(&catalog::locations()?.game, &sources, &hero, &skin, &action);
        }
        Err("Missing preview".into())
    })
    .await
    .map_err(err)?
}
