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
}

#[derive(Default, serde::Serialize)]
struct Totals {
    bytes: u64,
    count: usize,
    largest: u64,
    metadata: u64,
}
impl Totals {
    fn add(&mut self, len: u64, key: &str) {
        // Each unescaped path adds a JSON key, a SHA-256 hex value and punctuation.
        self.metadata += key.len() as u64 + 70;
        self.bytes = self.bytes.saturating_add(len);
        self.count += 1;
        self.largest = self.largest.max(len);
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
        if ids.is_empty()
            || ids.len() > MOD_MAX
            || profile["format"] != "dms-order"
            || profile["missing"] != json!([])
        {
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
        };
        let mut seen = BTreeSet::new();
        let mut titles = BTreeSet::new();
        for (index, id) in ids.iter().enumerate() {
            let id = id.as_str().ok_or(INVALID)?;
            let entry = items.get(id).ok_or("请先处理缺失的模组")?;
            if !seen.insert(id) {
                return Err(INVALID.into());
            }
            if id.starts_with("s:") && !full {
                continue;
            }
            let title = entry.record["title"].as_str().unwrap_or(id).to_owned();
            if !titles.insert(title.to_lowercase()) {
                return Err(format!("重复模组标题 · {title}"));
            }
            job.item(&title)?;
            let root = entry.root.clone();
            safe(root.file_name().and_then(|x| x.to_str()).ok_or(UNSAFE)?)?;
            let files = inventory(&root, job).map_err(|e| format!("{title} · {e}"))?;
            for (name, len) in &files {
                job.file()?;
                job.advance(*len)?;
                let key = safe(&format!("mods/{index}/{name}"))?;
                if name.contains('/') && name.to_lowercase().ends_with("/project.xml") {
                    return Err(format!("{title} · 模组内部包含其他项目，请分开安装"));
                }
                if program(name) {
                    plan.optional.add(*len, &key);
                    if plan.examples.len() < 200 {
                        plan.examples.push(format!("{title} · {name}"));
                    }
                } else {
                    if *len > FILE_MAX {
                        return Err(format!("{FILE_ERROR} · {title} / {name}"));
                    }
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
        let manifest =
            json!({"version":1,"game":262060,"full":self.full,"packed":packed,"programs":programs});
        let rules = json!({"locked":self.profile["locked"],"before":self.profile["before"]});
        [
            ("manifest.json", &manifest),
            ("profile.json", &self.profile),
            ("rules.json", &rules),
        ]
        .into_iter()
        .map(|(name, value)| {
            let data = serde_json::to_vec_pretty(value).map_err(err)?;
            if data.len() > 16_000_000 {
                return Err(INVALID.into());
            }
            Ok((name, data))
        })
        .collect()
    }
    pub fn info(&self, dir: &Path) -> Reply {
        Ok(
            json!({"ticket":self.ticket,"regular":self.regular,"optional":self.optional,"examples":self.examples,"full":self.full,"directory":dir,"free":job::available(dir)?,"limit":LIMIT,"maxFiles":COUNT-4,"maxFile":FILE_MAX}),
        )
    }
    pub fn write(&self, dir: &Path, include: bool, job: &mut Job) -> R<PathBuf> {
        let extra = Totals::default();
        let opt = if include { &self.optional } else { &extra };
        let count = self.regular.count + opt.count;
        let bytes = self.regular.bytes.saturating_add(opt.bytes);
        if opt.largest > FILE_MAX {
            return Err(FILE_ERROR.into());
        }
        if count > COUNT - 4 {
            return Err(COUNT_ERROR.into());
        }
        let unpacked = bytes.saturating_add(self.regular.metadata + opt.metadata);
        if unpacked > LIMIT {
            return Err(SIZE_ERROR.into());
        }
        saves::plain(dir)?;
        job::space(dir, unpacked)?;
        if self.mods.iter().any(|m| dir.starts_with(&m.root)) {
            return Err("请选择模组以外的导出目录".into());
        }
        let file = tempfile::NamedTempFile::new_in(dir).map_err(err)?;
        let mut zip = ZipWriter::new(BufWriter::with_capacity(256 * 1024, file));
        let mut hashes = Hashes::new();
        let mut remaining = LIMIT;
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
                    "png" | "jpg" | "jpeg" | "ogg" | "bank" | "webp" | "mp4"
                ) {
                    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)
                } else {
                    options()
                };
                let mut input = File::open(&path).map_err(err)?;
                zip.start_file(&key, opt).map_err(err)?;
                let before = remaining;
                let hash = pipe(&mut input, &mut zip, &mut remaining, job)?;
                if before - remaining != *len {
                    return Err(format!("文件已变化，请重新预检 · {name}"));
                }
                hashes.insert(key, hash);
            }
        }
        job.phase("seal", 0)?;
        for (name, data) in self.metadata(opt.count > 0)? {
            zip.start_file(name, options()).map_err(err)?;
            hashes.insert(
                name.into(),
                pipe(&mut &data[..], &mut zip, &mut remaining, job)?,
            );
        }
        zip.start_file("checksums.json", options()).map_err(err)?;
        // Stream the checksum table so a million entries don't require another JSON buffer.
        let mut writer = ChecksumWriter {
            out: &mut zip,
            left: remaining.min(FILE_MAX),
            job,
        };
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
    left: u64,
    job: &'a Job,
}
impl<W: Write> Write for ChecksumWriter<'_, W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.job.check().map_err(io::Error::other)?;
        if buf.len() as u64 > self.left {
            return Err(io::Error::other(SIZE_ERROR));
        }
        let n = self.out.write(buf)?;
        self.left -= n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}
