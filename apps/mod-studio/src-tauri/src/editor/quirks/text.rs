use super::*;
use quick_xml::{events::Event, Reader};
use saves::number;

fn clean(s: &str) -> String {
    let mut s = s.trim_matches('\0').replace("%%", "%").replace("</c>", "");
    for (left, right) in [("{colour_", "}"), ("{color_", "}")] {
        while let Some(i) = s.find(left) {
            let Some(n) = s[i..].find(right) else { break };
            s.replace_range(i..i + n + 1, "");
        }
    }
    // Compiled colour tags contain a six-byte colour code after <c>.
    let mut rest = s.as_str();
    let mut out = String::new();
    while let Some((head, tail)) = rest.split_once("<c>") {
        out.push_str(head);
        rest = &tail[tail.char_indices().nth(6).map_or(tail.len(), |v| v.0)..];
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn compiled(
    bytes: &[u8],
    v2: bool,
    wanted: &BTreeSet<u32>,
    strings: &mut BTreeMap<u32, String>,
) -> Option<()> {
    let (start, end, table, data) = if v2 {
        (
            4108,
            number(bytes, 0)?,
            number(bytes, 4)?,
            number(bytes, 8)?,
        )
    } else {
        (
            4104,
            number(bytes, 0)?,
            number(bytes, 0)?,
            number(bytes, 4)?,
        )
    };
    if start > end || end > table || table > data || data > bytes.len() || (end - start) % 12 != 0 {
        return None;
    }
    for i in (start..end).step_by(12) {
        let hash = number(bytes, i)? as u32;
        if !wanted.contains(&hash) || strings.contains_key(&hash) {
            continue;
        }
        let index = if v2 {
            let first = end + 8 * number(bytes, i + 4)?;
            if first + 8 > table {
                continue;
            }
            number(bytes, first)?
        } else {
            number(bytes, i + 8)?
        };
        let item = table + 12 * index;
        if item + 12 > data {
            continue;
        }
        let at = data + number(bytes, item)?;
        let len = number(bytes, item + 4)?;
        if len > 65536 {
            continue;
        }
        if let Some(s) = bytes.get(at..at + len) {
            let value = clean(&String::from_utf8_lossy(s));
            if !value.is_empty() {
                strings.insert(hash, value);
            }
        }
    }
    Some(())
}

fn xml(bytes: &[u8], lang: &str, wanted: &BTreeSet<u32>, strings: &mut BTreeMap<u32, String>) {
    let mut parser = Reader::from_reader(bytes);
    let mut active = false;
    let mut key = None;
    loop {
        match parser.read_event() {
            Ok(Event::Start(tag)) => {
                let id = || {
                    tag.attributes()
                        .flatten()
                        .find(|a| a.key.as_ref() == "id")
                        .map(|a| a.value.into_owned())
                        .unwrap_or_default()
                };
                match tag.name().as_ref() {
                    "language" => active = id() == lang,
                    "entry" if active => key = Some(key_id(&id())).filter(|n| wanted.contains(n)),
                    _ => (),
                }
            }
            Ok(Event::End(tag)) => match tag.name().as_ref() {
                "language" => active = false,
                "entry" => key = None,
                _ => (),
            },
            Ok(Event::CData(v)) if key.is_some() => {
                let s = clean(v.as_ref());
                if !s.is_empty() {
                    strings.entry(key.unwrap()).or_insert(s);
                }
            }
            Ok(Event::Text(v)) if key.is_some() => {
                let s = clean(v.as_ref());
                if !s.is_empty() {
                    strings.entry(key.unwrap()).or_insert(s);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => (),
        }
    }
}

pub(super) fn read(
    roots: &[(PathBuf, String)],
    wanted: &BTreeSet<u32>,
    language: Language,
) -> BTreeMap<u32, String> {
    let mut strings = BTreeMap::new();
    let files: Vec<_> = roots
        .iter()
        .map(|(r, _)| files(r, "localization"))
        .collect();
    for lang in match language {
        Language::Chinese => ["schinese", "english"],
        Language::English => ["english", "schinese"],
    } {
        for group in &files {
            for ext in ["loc2", "loc", "xml"] {
                let suffix = format!("{lang}.{ext}");
                for (name, p) in group {
                    let is_xml = ext == "xml";
                    if !(if is_xml {
                        name.ends_with(".xml")
                    } else {
                        name.ends_with(&suffix)
                    }) {
                        continue;
                    }
                    if !is_xml && !wanted.iter().any(|id| !strings.contains_key(id)) {
                        return strings;
                    }
                    if let Ok(buf) = fs::read(p) {
                        if is_xml {
                            xml(&buf, lang, wanted, &mut strings);
                        } else {
                            compiled(&buf, ext == "loc2", wanted, &mut strings);
                        }
                    }
                }
            }
        }
    }
    strings
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_xml_and_rejects_bad_offsets() {
        let mut names = BTreeMap::new();
        let hash = key_id("str_quirk_name_m");
        let ids = BTreeSet::from([hash]);
        xml(r#"<language id="schinese"><entry id="str_quirk_name_m"><![CDATA[{colour_start|x}测试{colour_end}]]></entry></language>"#.as_bytes(),"schinese",&ids,&mut names);
        assert_eq!(names[&hash], "测试");
        assert_eq!(clean("<c>ABCDEF速度</c> +10%%"), "速度 +10%");
        assert!(compiled(&[255; 16], true, &ids, &mut names).is_none());
    }
}
