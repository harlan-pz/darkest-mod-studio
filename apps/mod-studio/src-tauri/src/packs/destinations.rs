//! Local launches use project titles. Folder names alone cannot distinguish two copies.
use super::*;

pub(super) struct Destinations<'a> {
    mods: PathBuf,
    folders: BTreeMap<String, &'a catalog::Entry>,
    titles: BTreeMap<String, Vec<&'a catalog::Entry>>,
    taken: BTreeSet<String>,
    used: BTreeSet<String>,
}
pub(super) struct Destination<'a> {
    pub folder: String,
    pub title: String,
    pub existing: Option<&'a catalog::Entry>,
}
fn numbered(base: &str, n: usize) -> String {
    if n == 1 {
        return base.into();
    }
    let suffix = format!("-{n}");
    let mut name = String::new();
    let mut available = 255 - suffix.len();
    for ch in base.chars() {
        if ch.len_utf16() > available {
            break;
        }
        name.push(ch);
        available -= ch.len_utf16();
    }
    name + &suffix
}
impl<'a> Destinations<'a> {
    pub fn new(loc: &Locations, items: &'a Catalog) -> Self {
        let mut plan = Self {
            mods: loc.game.join("mods"),
            folders: BTreeMap::new(),
            titles: BTreeMap::new(),
            taken: BTreeSet::new(),
            used: BTreeSet::new(),
        };
        for (id, entry) in items {
            if !id.starts_with("l:") {
                continue;
            }
            // A nested project's ID can shadow a newly installed top-level folder.
            let folder = entry.record["folder"]
                .as_str()
                .unwrap_or_default()
                .to_lowercase();
            if entry.record["nested"] == true {
                plan.used.insert(folder);
                continue;
            }
            let title = entry.record["title"]
                .as_str()
                .unwrap_or_default()
                .to_lowercase();
            plan.taken.insert(title.clone());
            plan.titles.entry(title).or_default().push(entry);
            plan.folders.insert(folder, entry);
        }
        plan
    }
    pub fn resolve(
        &mut self,
        requested: &str,
        title: &str,
        allow_title_match: bool,
        job: &Job,
    ) -> R<Destination<'a>> {
        let key = title.to_lowercase();
        let same = self.titles.get(&key).map(Vec::as_slice).unwrap_or_default();
        // Preserve the existing update workflow for a single unambiguous loose mod.
        let base = if allow_title_match && same.len() == 1 && same[0].record["title"] == title {
            same[0].record["folder"].as_str().ok_or(INVALID)?
        } else {
            requested
        };
        for n in 1usize.. {
            job.check()?;
            let mut folder = numbered(base, n);
            let lower = folder.to_lowercase();
            if self.used.contains(&lower) {
                continue;
            }
            let alias = format!("{title} [{folder}]");
            let existing = self.folders.get(&lower).copied();
            let result = if let Some(old) = existing {
                folder = old.record["folder"].as_str().ok_or(INVALID)?.into();
                let old_title = old.record["title"].as_str().ok_or(INVALID)?;
                if old_title == alias {
                    alias
                } else if old_title == title && same.len() == 1 {
                    title.to_owned()
                } else if old_title == title && !self.taken.contains(&alias.to_lowercase()) {
                    alias
                } else {
                    continue;
                }
            } else {
                if self.mods.join(&folder).try_exists().map_err(err)? {
                    continue;
                }
                if !self.taken.contains(&key) {
                    title.to_owned()
                } else if !self.taken.contains(&alias.to_lowercase()) {
                    alias
                } else {
                    continue;
                }
            };
            self.used.insert(lower);
            self.taken.insert(result.to_lowercase());
            return Ok(Destination {
                folder,
                title: result,
                existing,
            });
        }
        unreachable!()
    }
}

// Operate only on the verified temporary copy. Retain the original BOM, comments,
// whitespace and other metadata outside the direct <Title> element.
pub(super) fn retitle(source: &Path, title: &str, digest: &mut Hashes, size: &mut u64) -> R<()> {
    use quick_xml::{events::Event, Reader};
    let (path, hash) = digest
        .iter_mut()
        .find(|(k, _)| k.eq_ignore_ascii_case("project.xml"))
        .ok_or(INVALID)?;
    let file = source.join(path);
    saves::plain(&file)?;
    let mut text = fs::read_to_string(&file).map_err(err)?;
    if format!("{:x}", Sha256::digest(text.as_bytes())) != *hash {
        return Err(INVALID.into());
    }
    let body = text.trim_start_matches('\u{feff}');
    let offset = text.len() - body.len();
    let mut reader = Reader::from_str(body);
    let mut depth = 0usize;
    let range = loop {
        match reader.read_event().map_err(err)? {
            Event::Start(e) if depth == 1 && e.local_name().as_ref() == "Title" => {
                let span = reader.read_to_end(e.name()).map_err(err)?;
                break (offset + span.start as usize)..(offset + span.end as usize);
            }
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.checked_sub(1).ok_or(INVALID)?,
            Event::Eof => return Err(INVALID.into()),
            _ => {}
        }
    };
    let before = text.len() as u64;
    text.replace_range(range, &quick_xml::escape::escape(title));
    fs::write(&file, &text).map_err(err)?;
    *hash = format!("{:x}", Sha256::digest(text.as_bytes()));
    *size = *size - before + text.len() as u64;
    Ok(())
}
