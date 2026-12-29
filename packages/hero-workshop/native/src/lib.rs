mod atlas;
use atlas::{safe, Atlas, Image};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let meta = fs::metadata(path).map_err(|e| format!("{} · {e}", path.display()))?;
    if !meta.is_file() || meta.len() > limit {
        return Err(format!("文件过大或无效 {}", path.display()));
    }
    fs::read(path).map_err(err)
}
fn children(p: &Path, dirs: bool) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.file_type()
                .is_ok_and(|t| if dirs { t.is_dir() } else { t.is_file() })
        })
        .map(|e| e.path())
        .collect();
    files.sort();
    files
}
fn filename(p: &Path) -> String {
    p.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[derive(Serialize)]
struct Action {
    name: String,
    #[serde(skip)]
    png: PathBuf,
    #[serde(skip)]
    atlas: PathBuf,
    #[serde(skip)]
    bone: PathBuf,
    #[serde(skip)]
    folder: String,
}
#[derive(Serialize)]
struct Hero {
    id: String,
    source: String,
    kind: String,
    title: String,
    hero: String,
    skin: String,
    actions: Vec<Action>,
    #[serde(skip)]
    dir: PathBuf,
}
#[derive(Default)]
pub struct Library {
    heroes: Vec<Hero>,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    List,
    Preview {
        id: String,
        action: String,
        edited: bool,
    },
    Split {
        id: String,
        action: Option<String>,
    },
    Pack {
        id: String,
        action: Option<String>,
    },
    Open {
        id: String,
        action: Option<String>,
        output: bool,
    },
}
pub enum Response {
    Data(Value),
    Open(PathBuf),
}
impl Library {
    pub fn scan(game: &Path, home: &Path, mods: Vec<(String, String, PathBuf)>) -> Self {
        let mut roots = vec![("原版".to_string(), "原版".to_string(), game.to_path_buf())];
        for p in children(&game.join("dlc"), true) {
            if p.join("heroes").is_dir() {
                roots.push(("DLC".to_string(), filename(&p), p))
            }
        }
        roots.extend(mods);
        let mut heroes = vec![];
        for (kind, title, root) in roots {
            for h in children(&root.join("heroes"), true) {
                let hero = filename(&h);
                let shared = h.join("anim");
                let source = digest(h.to_string_lossy().as_bytes());
                for s in children(&h, true) {
                    let skin = filename(&s);
                    let mut actions = vec![];
                    for png in children(&s.join("anim"), false) {
                        let file = filename(&png);
                        if !file.to_lowercase().ends_with(".png") {
                            continue;
                        }
                        let Some((_, name)) = file[..file.len() - 4].split_once(".sprite.") else {
                            continue;
                        };
                        let mut base = shared.join(&file);
                        if !base.with_extension("atlas").is_file() && kind != "原版" {
                            base = game.join("heroes").join(&hero).join("anim").join(&file);
                        }
                        let atlas = base.with_extension("atlas");
                        if !atlas.is_file() {
                            continue;
                        }
                        actions.push(Action {
                            name: name.to_owned(),
                            folder: format!("{}-{}", safe(name), &digest(file.as_bytes())[..8]),
                            png,
                            atlas,
                            bone: base.with_extension("skel"),
                        });
                    }
                    if actions.is_empty() {
                        continue;
                    }
                    actions.sort_by_key(|a| match a.name.as_str() {
                        "idle" => 0,
                        "walk" => 1,
                        "combat" => 2,
                        "defend" => 3,
                        _ => 4,
                    });
                    let id = digest(s.to_string_lossy().as_bytes());
                    let dir =
                        home.join("hero-workshop")
                            .join(format!("{}-{}", safe(&skin), &id[..12]));
                    heroes.push(Hero {
                        id,
                        source: source.clone(),
                        kind: kind.clone(),
                        title: title.clone(),
                        hero: hero.clone(),
                        skin,
                        actions,
                        dir,
                    });
                }
            }
        }
        Self { heroes }
    }
    fn find(&self, id: &str) -> Result<&Hero> {
        self.heroes
            .iter()
            .find(|h| h.id == id)
            .ok_or_else(|| "角色已变化，请重新扫描".into())
    }
    pub fn handle(&self, req: Request) -> Result<Response> {
        let data = match req {
            Request::List => {
                let entries = self.heroes.iter().map(|h| {
                    json!({
                        "item": h, "ready": h.ready(),
                        "output": h.dir.join("exports").is_dir()
                    })
                });
                Value::Array(entries.collect())
            }
            Request::Preview { id, action, edited } => {
                let h = self.find(&id)?;
                let a = h.action(&action)?;
                let mut sheet = a.load()?;
                if edited {
                    sheet.merge(&h.parts(a))?
                }
                let skel = read(&a.bone, 16_000_000).ok().map(|b| STANDARD.encode(b));
                json!({
                    "atlas": sheet.atlas, "image": STANDARD.encode(sheet.image.encode()?),
                    "skel": skel, "pma": sheet.pma
                })
            }
            Request::Split { id, action } => self.find(&id)?.split(action)?,
            Request::Pack { id, action } => self.find(&id)?.pack(action)?,
            Request::Open { id, action, output } => {
                let h = self.find(&id)?;
                let path = if output {
                    h.dir.join("exports")
                } else if let Some(a) = action {
                    h.parts(h.action(&a)?)
                } else {
                    h.dir.join("parts")
                };
                if !path.is_dir() {
                    return Err("工作目录不存在，请先拆分或拼装".into());
                }
                return Ok(Response::Open(path));
            }
        };
        Ok(Response::Data(data))
    }
}
struct Sheet {
    image: Image,
    atlas: Atlas,
    pma: bool,
    signature: String,
}
impl Action {
    fn load(&self) -> Result<Sheet> {
        let bytes = read(&self.atlas, 2_000_000)?;
        let png = read(&self.png, 128_000_000)?;
        decode_sheet(&bytes, &png)
    }
}

/// Decode an in-memory page without granting callers access to editor operations.
pub fn preview_sheet(bytes: &[u8], png: &[u8]) -> Result<Value> {
    let sheet = decode_sheet(bytes, png)?;
    Ok(json!({"atlas": sheet.atlas, "image": STANDARD.encode(sheet.image.encode()?)}))
}

fn decode_sheet(bytes: &[u8], png: &[u8]) -> Result<Sheet> {
    let mut atlas = atlas::parse(std::str::from_utf8(bytes).map_err(err)?)?;
    let (width, height) = png::Decoder::new(std::io::Cursor::new(&png))
        .read_info()
        .map_err(err)?
        .info()
        .size();
    // Some stock skins have different padding from the shared page.
    atlas.width = width as usize;
    atlas.height = height as usize;
    if atlas.regions.iter().any(|r| {
        r.x + if r.rotate { r.h } else { r.w } > atlas.width
            || r.y + if r.rotate { r.w } else { r.h } > atlas.height
    }) {
        return Err("贴图尺寸与图集不匹配，部件超出图片边界".into());
    }
    let mut image = Image::decode(png, atlas.width, atlas.height)?;
    let pma = image.premultiplied();
    if pma {
        image.alpha(false)
    }
    Ok(Sheet {
        image,
        atlas,
        pma,
        signature: format!("{}:{}", digest(bytes), digest(png)),
    })
}
impl Sheet {
    fn merge(&mut self, p: &Path) -> Result<()> {
        let meta: Value =
            serde_json::from_slice(&read(&p.join("atlas.json"), 4_000_000)?).map_err(err)?;
        if meta["source"] != self.signature {
            return Err("原图或图集已更新，请将旧部件目录移走后重新拆分".into());
        }
        for region in &self.atlas.regions {
            let file = p.join(&region.file);
            let data = read(&file, 128_000_000)?;
            let part = Image::decode(&data, region.ow, region.oh)
                .map_err(|e| format!("{} · {e}", region.file))?;
            region.paste(&mut self.image, &part)?;
        }
        Ok(())
    }
    fn split(&self, p: &Path) -> Result<()> {
        for r in &self.atlas.regions {
            fs::write(p.join(&r.file), r.extract(&self.image).encode()?).map_err(err)?
        }
        fs::write(
            p.join("atlas.json"),
            serde_json::to_vec_pretty(
                &json!({"source":self.signature,"pma":self.pma,"atlas":self.atlas}),
            )
            .map_err(err)?,
        )
        .map_err(err)
    }
}
// All writes start in a fresh, private sibling. Never truncate an edited part or a previous export.
fn publish(dest: &Path, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let parent = dest.parent().ok_or("无效输出路径")?;
    fs::create_dir_all(parent).map_err(err)?;
    let tmp = parent.join(format!(".tmp-{}", stamp()));
    fs::create_dir(&tmp).map_err(err)?;
    let result = write(&tmp).and_then(|_| fs::rename(&tmp, dest).map_err(err));
    if result.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    result
}
fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
impl Hero {
    fn action(&self, name: &str) -> Result<&Action> {
        self.actions
            .iter()
            .find(|a| a.name == name)
            .ok_or_else(|| "动作已变化，请重新扫描".into())
    }
    fn parts(&self, a: &Action) -> PathBuf {
        self.dir.join("parts").join(&a.folder)
    }
    fn ready(&self) -> Vec<&str> {
        self.actions
            .iter()
            .filter(|a| self.parts(a).join("atlas.json").is_file())
            .map(|a| a.name.as_str())
            .collect()
    }
    fn select(&self, action: Option<String>) -> Result<Vec<&Action>> {
        match action {
            Some(a) => Ok(vec![self.action(&a)?]),
            None => Ok(self.actions.iter().collect()),
        }
    }
    fn split(&self, action: Option<String>) -> Result<Value> {
        let mut count = 0;
        let mut skipped = 0;
        let mut errors = vec![];
        for a in self.select(action)? {
            let dest = self.parts(a);
            if dest.exists() {
                if dest.join("atlas.json").is_file() {
                    skipped += 1
                } else {
                    errors.push(format!("{} 目录缺少 atlas.json，已保留原文件", a.name))
                }
                continue;
            }
            match publish(&dest, |tmp| a.load()?.split(tmp)) {
                Ok(()) => count += 1,
                Err(e) => errors.push(format!("{} · {e}", a.name)),
            }
        }
        Ok(
            json!({"count":count,"skipped":skipped,"errors":errors,"ready":self.ready(),"path":self.dir.join("parts")}),
        )
    }
    fn pack(&self, action: Option<String>) -> Result<Value> {
        let whole = action.is_none();
        let actions = self.select(action)?;
        let dest = self.dir.join("exports").join(format!(
            "{}-{}",
            stamp(),
            if whole { "all" } else { "single" }
        ));
        let relative = Path::new("heroes")
            .join(&self.hero)
            .join(&self.skin)
            .join("anim");
        publish(&dest, |tmp| {
            let out = tmp.join(&relative);
            fs::create_dir_all(&out).map_err(err)?;
            for a in &actions {
                let mut sheet = a.load().map_err(|e| format!("{} · {e}", a.name))?;
                sheet
                    .merge(&self.parts(a))
                    .map_err(|e| format!("{} · {e}", a.name))?;
                if sheet.pma {
                    sheet.image.alpha(true)
                }
                fs::write(out.join(filename(&a.png)), sheet.image.encode()?).map_err(err)?;
            }
            Ok(())
        })?;
        Ok(json!({"count":actions.len(),"path":dest.join(relative),"ready":self.ready()}))
    }
}

#[cfg(test)]
mod tests;
