use super::*;
use serde::de::{Deserializer, Error, MapAccess, Visitor};

#[derive(Default)]
pub(super) struct Staged {
    pub hash: String,
    pub len: u64,
    pub verified: bool,
}

// Compare entries one at a time. Reject duplicate, missing and unexpected names.
struct Verify<'a> {
    stage: &'a mut Stage,
    job: &'a mut Job,
}
impl<'de> Visitor<'de> for Verify<'_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("checksums.json")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut count = 0;
        while let Some((name, hash)) = map.next_entry::<String, String>()? {
            self.job.file().map_err(A::Error::custom)?;
            let Some(file) = self.stage.hashes.get_mut(&name) else {
                return Err(A::Error::custom(INVALID));
            };
            if file.verified || file.hash != hash {
                return Err(A::Error::custom(INVALID));
            }
            file.verified = true;
            count += 1;
        }
        if count != self.stage.hashes.len() {
            return Err(A::Error::custom(INVALID));
        }
        Ok(())
    }
}
impl Stage {
    pub(super) fn verify(&mut self, job: &mut Job) -> R<()> {
        job.phase("verify", 0)?;
        self.hashes.remove("checksums.json").ok_or(INVALID)?;
        let input = File::open(self.root.path().join("checksums.json")).map_err(err)?;
        let mut de =
            serde_json::Deserializer::from_reader(io::BufReader::with_capacity(256 * 1024, input));
        de.deserialize_map(Verify { stage: self, job })
            .map_err(err)?;
        de.end().map_err(err)
    }
    pub(super) fn digest(&mut self, source: &Path) -> R<(Hashes, u64)> {
        let prefix = format!(
            "{}/",
            source
                .strip_prefix(self.root.path())
                .map_err(err)?
                .to_str()
                .ok_or(UNSAFE)?
                .replace('\\', "/")
        );
        let mut hashes = Hashes::new();
        let mut size = 0;
        for (name, file) in self.hashes.range_mut(prefix.clone()..) {
            let Some(rel) = name.strip_prefix(&prefix) else {
                break;
            };
            size += file.len;
            hashes.insert(rel.to_owned(), std::mem::take(&mut file.hash));
        }
        if hashes.is_empty() {
            return Err(INVALID.into());
        }
        Ok((hashes, size))
    }
}
