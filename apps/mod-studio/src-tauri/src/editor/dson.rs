use crate::{
    campaign::{fields, string, Field},
    saves::number,
};
use std::collections::BTreeMap;

fn align(n: usize) -> usize {
    (n + 3) & !3
}
fn put(b: &mut [u8], p: usize, v: usize) {
    b[p..p + 4].copy_from_slice(&(v as u32).to_le_bytes());
}

// Ordinary edits change only leaf payloads. Quirk edits use Writer below.
pub(super) struct File<'a> {
    b: &'a [u8],
    fields: Vec<Field<'a>>,
    table: usize,
    data: usize,
    ends: Vec<usize>,
    changed: BTreeMap<usize, Vec<u8>>,
}
impl<'a> File<'a> {
    pub fn read(b: &'a [u8]) -> Option<Self> {
        let fields = fields(b)?;
        let table = number(b, 48)?;
        let data = number(b, 60)?;
        if fields.first()?.key != "base_root" || fields[0].start != data {
            return None;
        }
        let mut ends = vec![0; fields.len()];
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for (i, f) in fields.iter().enumerate() {
            while stack.last().is_some_and(|p| p.1 == i) {
                stack.pop();
            }
            if i > 0 && stack.is_empty() {
                return None;
            }
            let flags = number(b, table + 12 * i + 8)?;
            if flags & 1 != 0 {
                let obj = (flags >> 11) & 0xfffff;
                let pos = 64 + 16 * obj;
                let end = i + 1 + number(b, pos + 12)?;
                if pos >= table
                    || number(b, pos + 4)? != i
                    || f.payload != f.stop
                    || end > stack.last().map_or(fields.len(), |p| p.1)
                    || number(b, pos)? != stack.last().map_or(u32::MAX as usize, |p| p.0)
                {
                    return None;
                }
                ends[i] = end;
                stack.push((obj, end));
            }
        }
        Some(Self {
            b,
            fields,
            table,
            data,
            ends,
            changed: BTreeMap::new(),
        })
    }
    pub fn key(&self, i: usize) -> &str {
        self.fields[i].key
    }
    pub fn children(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let end = self.ends[i];
        std::iter::successors(Some(i + 1), move |&j| {
            (j < end).then(|| self.ends[j].max(j + 1))
        })
        .take_while(move |&j| j < end)
    }
    pub fn get(&self, i: usize, name: &str) -> Option<usize> {
        let mut it = self.children(i).filter(|&j| self.key(j) == name);
        let idx = it.next()?;
        it.next().is_none().then_some(idx)
    }
    pub fn num(&self, i: usize) -> Option<u32> {
        let f = self.fields[i];
        let start = align(f.payload);
        if start + 4 != f.stop {
            return None;
        }
        Some(number(self.b, start)? as u32)
    }
    pub fn text(&self, i: usize) -> Option<String> {
        string(self.b, self.fields[i])
    }
    pub fn blob(&self, i: usize) -> Option<&'a [u8]> {
        let f = self.fields[i];
        let start = align(f.payload);
        let len = number(self.b, start)?;
        if start + 4 + len != f.stop {
            return None;
        }
        self.b.get(start + 4..f.stop)
    }
    pub fn set_num(&mut self, i: usize, n: u32) -> Option<()> {
        self.num(i)?;
        self.changed.insert(i, n.to_le_bytes().to_vec());
        Some(())
    }
    pub fn set_blob(&mut self, i: usize, data: &[u8]) -> Option<()> {
        self.blob(i)?;
        let mut payload = (data.len() as u32).to_le_bytes().to_vec();
        payload.extend(data);
        self.changed.insert(i, payload);
        Some(())
    }
    pub fn set_text(&mut self, i: usize, value: &str) -> Option<()> {
        self.text(i)?;
        let mut text = value.as_bytes().to_vec();
        text.push(0);
        self.set_blob(i, &text)
    }
    pub fn finish(self) -> Option<Vec<u8>> {
        if self.changed.is_empty() {
            return Some(self.b.to_vec());
        }
        let mut out = self.b[..self.data].to_vec();
        for (i, f) in self.fields.iter().enumerate() {
            let offset = out.len() - self.data;
            put(&mut out, self.table + 12 * i + 4, offset);
            out.extend(&self.b[f.start..f.payload]);
            if let Some(payload) = self.changed.get(&i) {
                out.resize(align(out.len()), 0);
                out.extend(payload);
            } else if out.len() % 4 == f.payload % 4 || f.stop - f.payload <= 1 {
                out.extend(&self.b[f.payload..f.stop]);
            } else {
                // A resized string may shift the next aligned scalar or array.
                let start = align(f.payload);
                if start + 4 > f.stop {
                    return None;
                }
                out.resize(align(out.len()), 0);
                out.extend(&self.b[start..f.stop]);
            }
        }
        let size = out.len() - self.data;
        put(&mut out, 56, size);
        Some(out)
    }
}

// Changing the number of quirks shifts object numbers as well as field offsets.
// Rebuild only the nested hero file, retaining every other field and its bytes.
struct Writer<'a> {
    book: &'a serde_json::Value,
    objects: Vec<u8>,
    fields: Vec<u8>,
    bytes: Vec<u8>,
}
impl Writer<'_> {
    fn field(&mut self, key: &str, flags: usize, hash: usize) {
        for n in [hash, self.bytes.len(), flags] {
            self.fields.extend((n as u32).to_le_bytes());
        }
        self.bytes.extend(key.as_bytes());
        self.bytes.push(0);
    }
    fn object(&mut self, parent: usize) -> usize {
        let pos = self.objects.len();
        for n in [parent, self.fields.len() / 12, 0, 0] {
            self.objects.extend((n as u32).to_le_bytes());
        }
        pos / 16
    }
    fn end(&mut self, obj: usize, count: usize) -> Option<()> {
        let pos = obj * 16;
        let child_fields = self.fields.len() / 12 - number(&self.objects, pos + 4)? - 1;
        put(&mut self.objects, pos + 8, count);
        put(&mut self.objects, pos + 12, child_fields);
        Some(())
    }
    fn add(&mut self, parent: usize, id: &str, locked: bool) -> Option<()> {
        let obj = self.object(parent);
        self.field(
            id,
            (obj << 11) | ((id.len() + 1) << 2) | 1,
            super::key_id(id) as usize,
        );
        for (key, boolean) in [
            ("is_new", true),
            ("is_locked", true),
            ("trinketId", false),
            ("mission_count", false),
            ("replaces_quirk", false),
            ("replaces_quirk_viewed", true),
            ("evolution_duration_remaining", false),
        ] {
            self.field(key, (key.len() + 1) << 2, super::key_id(key) as usize);
            if boolean {
                self.bytes.push((key == "is_locked" && locked) as u8)
            } else {
                self.bytes.resize(align(self.bytes.len()), 0);
                let n = if key == "evolution_duration_remaining" {
                    self.book["entries"][id]["duration"].as_u64().unwrap_or(0) as u32
                } else {
                    0
                };
                self.bytes.extend(n.to_le_bytes());
            }
        }
        self.end(obj, 7)
    }
    fn copy(
        &mut self,
        f: &File<'_>,
        i: usize,
        parent: usize,
        group: usize,
        next: &serde_json::Map<String, serde_json::Value>,
        depth: usize,
    ) -> Option<()> {
        if depth > 80 {
            return None;
        }
        let field = f.fields[i];
        let entry = f.table + 12 * i;
        let flags = number(f.b, entry + 8)?;
        let hash = number(f.b, entry)?;
        if flags & 1 == 0 {
            self.field(field.key, flags, hash);
            let mut pos = field.payload;
            if field.stop - pos > 1 {
                pos = align(pos);
                self.bytes.resize(align(self.bytes.len()), 0);
            }
            self.bytes.extend(f.b.get(pos..field.stop)?);
            return Some(());
        }
        let obj = self.object(parent);
        self.field(field.key, (flags & 0x800007ff) | (obj << 11), hash);
        let mut count = 0;
        for child in f.children(i) {
            let id = f.key(child);
            if i == group && !next.contains_key(id) {
                continue;
            }
            let start = self.fields.len() / 12;
            self.copy(f, child, obj, group, next, depth + 1)?;
            if i == group {
                let flag = f.get(child, "is_locked")?;
                f.boolean(flag)?;
                let offset = number(&self.fields, (start + flag - child) * 12 + 4)?;
                *self.bytes.get_mut(offset + "is_locked".len() + 1)? = next[id].as_bool()? as u8;
            }
            count += 1;
        }
        if i == group {
            for (id, lock) in next {
                if f.get(group, id).is_none() {
                    self.add(obj, id, lock.as_bool()?)?;
                    count += 1;
                }
            }
        }
        self.end(obj, count)
    }
}

impl File<'_> {
    fn boolean(&self, i: usize) -> Option<bool> {
        let field = self.fields[i];
        match self.b.get(field.payload..field.stop)? {
            [0] => Some(false),
            [1] => Some(true),
            _ => None,
        }
    }
    pub fn quirks(&self) -> Option<serde_json::Value> {
        let group = self.get(0, "quirks")?;
        if self.ends[group] == 0 {
            return None;
        }
        let mut result = serde_json::Map::new();
        for i in self.children(group) {
            let locked = self.boolean(self.get(i, "is_locked")?)?;
            if result
                .insert(self.key(i).to_owned(), locked.into())
                .is_some()
            {
                return None;
            }
        }
        Some(result.into())
    }
    pub fn with_quirks(
        &self,
        next: &serde_json::Value,
        book: &serde_json::Value,
    ) -> Option<Vec<u8>> {
        let mut w = Writer {
            book,
            objects: vec![],
            fields: vec![],
            bytes: vec![],
        };
        w.copy(
            self,
            0,
            u32::MAX as usize,
            self.get(0, "quirks")?,
            next.as_object()?,
            0,
        )?;
        let mut out = self.b[..64].to_vec();
        let table = 64 + w.objects.len();
        for (offset, value) in [
            (16, w.objects.len()),
            (20, w.objects.len() / 16),
            (44, w.fields.len() / 12),
            (48, table),
            (56, w.bytes.len()),
            (60, table + w.fields.len()),
        ] {
            put(&mut out, offset, value);
        }
        out.extend(w.objects);
        out.extend(w.fields);
        out.extend(w.bytes);
        if File::read(&out)?.quirks()? != *next {
            return None;
        }
        Some(out)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn rebuild_empty_quirks_and_keep_following_object() {
        let lib = json!({"entries":{"addon":{"duration":13}}});
        let mut w = Writer {
            book: &lib,
            objects: vec![],
            fields: vec![],
            bytes: vec![],
        };
        let root = w.object(u32::MAX as usize);
        w.field("base_root", 41, super::super::key_id("base_root") as usize);
        for name in ["quirks", "skills"] {
            let obj = w.object(root);
            w.field(
                name,
                (obj << 11) | ((name.len() + 1) << 2) | 1,
                super::super::key_id(name) as usize,
            );
            w.end(obj, 0).unwrap();
        }
        w.end(root, 2).unwrap();
        let mut raw = vec![0u8; 64];
        for (i, v) in [
            (0, 0xb101),
            (8, 64),
            (16, 48),
            (20, 3),
            (24, 64),
            (44, 3),
            (48, 112),
            (56, w.bytes.len()),
            (60, 148),
        ] {
            put(&mut raw, i, v)
        }
        raw.extend(w.objects);
        raw.extend(w.fields);
        raw.extend(w.bytes);
        let added = File::read(&raw)
            .unwrap()
            .with_quirks(&json!({"addon":true}), &lib)
            .unwrap();
        let f = File::read(&added).unwrap();
        let q = f.get(f.get(0, "quirks").unwrap(), "addon").unwrap();
        assert_eq!(
            f.num(f.get(q, "evolution_duration_remaining").unwrap()),
            Some(13)
        );
        let unlocked = f.with_quirks(&json!({"addon":false}), &lib).unwrap();
        let f = File::read(&unlocked).unwrap();
        assert_eq!(f.quirks().unwrap(), json!({"addon":false}));
        assert_eq!(f.with_quirks(&json!({}), &lib).unwrap(), raw);
    }
}
