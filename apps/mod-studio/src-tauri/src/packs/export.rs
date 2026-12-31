use super::*;
use std::io::BufWriter;

struct Source {
    index: usize,
    root: PathBuf,
    title: String,
    files: Vec<(String, u64)>,
}
pub(super) struct Plan {
    pub ticket: u64,
    full: bool,
    profile: Value,
    mods: Vec<Source>,
    regular: Totals,
    optional: Totals,
    examples: Vec<String>,
    unavailable: Vec<usize>,
    duplicates: Vec<String>,
}

#[derive(Default, serde::Serialize)]
struct Totals {
    bytes: u64,
    count: usize,
    metadata: u64,
}
impl Totals {
    fn add(&mut self, len: u64, key: &str) {
        // Each unescaped path adds a JSON key, a SHA-256 hex value and punctuation.
        self.metadata += key.len() as u64 + 70;
        self.bytes = self.bytes.saturating_add(len);
        self.count += 1;
    }
}
fn inventory(root: &Path, job: &mut Job) -> R<Vec<(String, u64)>> {
    let mut list = Vec::new();
    for (name, path) in files(root, job)? {
        job.check()?;
        let len = fs::metadata(&path).map_err(err)?.len();
        list.push((name, len));
    }
    list.sort_unstable();
    Ok(list)
}

impl Plan {
    pub fn inspect(items: &Catalog, profile: &Value, full: bool, job: &mut Job) -> R<Self> {
        let ids = profile["ids"].as_array().ok_or(INVALID)?;
        if ids.is_empty() || profile["format"] != "dms-order" || !profile["missing"].is_array() {
            return Err(INVALID.into());
        }
        job.phase("inspect", 0)?;
        let mut plan = Self {
            ticket: saves::now(),
            full,
            profile: profile.clone(),
            mods: vec![],
            regular: Totals::default(),
            optional: Totals::default(),
            examples: vec![],
            unavailable: vec![],
            duplicates: vec![],
        };
        let mut seen = BTreeSet::new();
        let mut titles = BTreeMap::<String, Vec<String>>::new();
        for (index, id) in ids.iter().enumerate() {
            let id = id.as_str().ok_or(INVALID)?;

            if !seen.insert(id) {
                return Err(INVALID.into());
            }
            if id.starts_with("s:") && !full {
                continue;
            }
            let Some(entry) = items
                .get(id)
                .filter(|e| e.root.join("project.xml").is_file())
            else {
                plan.unavailable.push(index);
                continue;
            };
            let title = entry.record["title"].as_str().unwrap_or(id).to_owned();
            titles
                .entry(title.to_lowercase())
                .or_default()
                .push(format!("{title} · {id}"));
            job.item(&title)?;
            let root = entry.root.clone();
            safe(root.file_name().and_then(|x| x.to_str()).ok_or(UNSAFE)?)?;
            let files = inventory(&root, job).map_err(|e| format!("{title} · {e}"))?;
            for (name, len) in &files {
                job.file()?;
                job.advance(*len)?;
                let key = safe(&format!("mods/{index}/{name}"))?;
                if program(name) {
                    plan.optional.add(*len, &key);
                    if plan.examples.len() < 200 {
                        plan.examples.push(format!("{title} · {name}"));
                    }
                } else {
                    plan.regular.add(*len, &key);
                }
            }
            plan.mods.push(Source {
                index,
                root,
                title,
                files,
            });
        }
        plan.duplicates = titles
            .into_values()
            .filter(|group| group.len() > 1)
            .flatten()
            .collect();
        plan.regular.metadata += 1;
        for (name, data) in plan.metadata(false)? {
            plan.regular.metadata += name.len() as u64 + 70 + data.len() as u64;
        }
        Ok(plan)
    }
    fn metadata(&self, programs: bool) -> R<Vec<(&'static str, Vec<u8>)>> {
        let mut packed = vec![];
        for source in &self.mods {
            let i = source.index;
            let folder = source
                .root
                .file_name()
                .and_then(|x| x.to_str())
                .ok_or(UNSAFE)?;
            packed.push(json!({"id":self.profile["ids"][i],"folder":folder,"index":i}));
        }
        let manifest = json!({"version":1,"game":262060,"full":self.full,"packed":packed,"programs":programs,"unavailable":self.unavailable});
        let rules = json!({"locked":self.profile["locked"],"before":self.profile["before"]});
        [
            ("manifest.json", &manifest),
            ("profile.json", &self.profile),
            ("rules.json", &rules),
        ]
        .into_iter()
        .map(|(name, value)| {
            let data = serde_json::to_vec_pretty(value).map_err(err)?;
            Ok((name, data))
        })
        .collect()
    }
    pub fn info(&self, dir: &Path) -> Reply {
        Ok(
            json!({"ticket":self.ticket,"regular":self.regular,"optional":self.optional,"examples":self.examples,"full":self.full,"directory":dir,"free":job::available(dir)?,"duplicates":self.duplicates,"unavailable":self.unavailable.iter().map(|i|&self.profile["ids"][*i]).chain(self.profile["missing"].as_array().into_iter().flatten()).collect::<Vec<_>>()}),
        )
    }
    pub fn write(&self, dir: &Path, include: bool, job: &mut Job) -> R<PathBuf> {
        let extra = Totals::default();
        let opt = if include { &self.optional } else { &extra };
        let bytes = self.regular.bytes.checked_add(opt.bytes).ok_or(INVALID)?;
        saves::plain(dir)?;
        // Compression can make the final file much smaller than the source tree.
        job::space(dir, 1)?;
        if self.mods.iter().any(|m| dir.starts_with(&m.root)) {
            return Err("请选择模组以外的导出目录".into());
        }
        let file = tempfile::NamedTempFile::new_in(dir).map_err(err)?;
        let mut zip = ZipWriter::new(BufWriter::with_capacity(256 * 1024, file));
        let mut hashes = Hashes::new();

        job.phase("pack", bytes)?;
        for source in &self.mods {
            let i = source.index;
            job.item(&source.title)?;
            if inventory(&source.root, job)? != source.files {
                return Err(format!("文件已变化，请重新预检 · {}", source.title));
            }
            for (name, len) in &source.files {
                if !include && program(name) {
                    continue;
                }
                job.file()?;
                let path = source.root.join(name);
                let key = format!("mods/{i}/{name}");
                let opt = if matches!(
                    extension(&path).as_str(),
                    "png"
                        | "jpg"
                        | "jpeg"
                        | "ogg"
                        | "bank"
                        | "webp"
                        | "mp4"
                        | "zip"
                        | "rar"
                        | "7z"
                        | "dmspack"
                ) {
                    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)
                } else {
                    options()
                };
                let mut input = File::open(&path).map_err(err)?;
                // Reserve a ZIP64 local header before streaming data that may cross 4 GiB.
                zip.start_file(&key, opt.large_file(*len >= 1 << 31))
                    .map_err(err)?;
                let mut remaining = *len;
                let hash = pipe(&mut input, &mut zip, &mut remaining, job)?;
                if remaining != 0 {
                    return Err(format!("文件已变化，请重新预检 · {name}"));
                }
                hashes.insert(key, hash);
            }
        }
        job.phase("seal", 0)?;
        for (name, data) in self.metadata(opt.count > 0)? {
            zip.start_file(name, options().large_file(data.len() >= 1 << 31))
                .map_err(err)?;
            let mut remaining = data.len() as u64;
            hashes.insert(
                name.into(),
                pipe(&mut &data[..], &mut zip, &mut remaining, job)?,
            );
        }
        zip.start_file(
            "checksums.json",
            options().large_file(self.regular.metadata + opt.metadata >= 1 << 31),
        )
        .map_err(err)?;
        // Stream checksums without creating another full JSON buffer.
        let mut writer = ChecksumWriter { out: &mut zip, job };
        serde_json::to_writer(&mut writer, &hashes).map_err(err)?;
        let file = zip.finish().map_err(err)?.into_inner().map_err(err)?;
        job.check()?;
        let target = dir.join(format!(
            "{}-{}.dmspack",
            if self.full { "offline" } else { "light" },
            saves::now()
        ));
        file.persist_noclobber(&target).map_err(err)?;
        Ok(target)
    }
}

struct ChecksumWriter<'a, W> {
    out: &'a mut W,
    job: &'a Job,
}
impl<W: Write> Write for ChecksumWriter<'_, W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.job.check().map_err(io::Error::other)?;
        self.out.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}
