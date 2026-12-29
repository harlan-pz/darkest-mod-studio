use super::*;
fn fixture() -> (PathBuf, Library) {
    let p = std::env::temp_dir().join(format!("workshop-{}", stamp()));
    let h = p.join("heroes/test");
    let base = h.join("anim");
    let skin = h.join("test_A/anim");
    fs::create_dir_all(&base).unwrap();
    fs::create_dir_all(&skin).unwrap();
    let atlas="test.sprite.idle.png\nsize: 4, 4\nformat: RGBA8888\nfilter: Linear,Linear\nrepeat: none\n../arm\n  rotate: true\n  xy: 0, 0\n  size: 3, 2\n  orig: 4, 5\n  offset: 1, 2\n  index: -1";
    fs::write(base.join("test.sprite.idle.atlas"), atlas).unwrap();
    let img = Image {
        w: 4,
        h: 4,
        rgba: (0..16).flat_map(|v| [v, 0, 0, 120]).collect(),
    };
    fs::write(skin.join("test.sprite.idle.png"), img.encode().unwrap()).unwrap();
    let lib = Library::scan(&p, &p, vec![]);
    (p, lib)
}
#[test]
fn round_trip() {
    let (p, lib) = fixture();
    let h = &lib.heroes[0];
    let a = &h.actions[0];
    assert!(h.action("../bad").is_err());
    assert_eq!(h.split(None).unwrap()["count"], 1);
    let folder = h.parts(a);
    let sheet = a.load().unwrap();
    let part = folder.join(&sheet.atlas.regions[0].file);
    assert_eq!(part.parent().unwrap(), folder);
    let mut img = Image::decode(&fs::read(&part).unwrap(), 4, 5).unwrap();
    assert_eq!(img.rgba[5 * 4], 17);
    let out = h.pack(None).unwrap();
    let file = Path::new(out["path"].as_str().unwrap()).join(filename(&a.png));
    let original = fs::read(&a.png).unwrap();
    assert_eq!(
        Image::decode(&fs::read(&file).unwrap(), 4, 4).unwrap().rgba,
        Image::decode(&original, 4, 4).unwrap().rgba
    );
    img.rgba[20..24].copy_from_slice(&[254, 0, 0, 128]);
    fs::write(&part, img.encode().unwrap()).unwrap();
    assert_eq!(h.split(None).unwrap()["skipped"], 1);
    let out2 = h.pack(None).unwrap();
    assert_ne!(out["path"], out2["path"]);
    let paint = fs::read(Path::new(out2["path"].as_str().unwrap()).join(filename(&a.png))).unwrap();
    assert_eq!(
        &Image::decode(&paint, 4, 4).unwrap().rgba[32..36],
        &[127, 0, 0, 128]
    );
    img.rgba[3] = 255;
    fs::write(&part, img.encode().unwrap()).unwrap();
    assert!(h.pack(None).is_err());
    fs::write(&part, &original).unwrap();
    assert!(h.pack(None).unwrap_err().contains("4×5"));
    fs::remove_file(&part).unwrap();
    assert!(h.pack(None).is_err());
    assert_eq!(children(&h.dir.join("exports"), true).len(), 2);
    assert_eq!(fs::read(&a.png).unwrap(), original);
    fs::remove_dir_all(p).unwrap()
}
#[test]
#[ignore = "uses installed assets read-only"]
fn installed() {
    let game = PathBuf::from(std::env::var_os("DD_GAME").unwrap());
    let tmp = std::env::temp_dir().join(format!("workshop-{}", stamp()));
    let mods = children(&game.join("mods"), true)
        .into_iter()
        .chain(children(
            &PathBuf::from(std::env::var_os("DD_WORKSHOP").unwrap()),
            true,
        ))
        .map(|p| ("Mod".into(), filename(&p), p))
        .collect();
    let lib = Library::scan(&game, &tmp, mods);
    let mut verified = 0;
    let mut actions = 0;
    let mut issues = vec![];
    for h in &lib.heroes {
        for a in &h.actions {
            actions += 1;
            let atlas = atlas::parse(&fs::read_to_string(&a.atlas).unwrap()).unwrap();
            let data = fs::read(&a.png).unwrap();
            let meta = png::Decoder::new(std::io::Cursor::new(&data))
                .read_info()
                .unwrap();
            if meta.info().size() != (atlas.width as u32, atlas.height as u32) {
                issues.push(filename(&a.png));
            }
            if h.skin == format!("{}_A", h.hero)
                && (h.kind == "原版" || h.hero == "Rurutia" || h.title == "2612142945")
            {
                let mut s = a.load().unwrap();
                let folder = h.parts(a);
                fs::create_dir_all(&folder).unwrap();
                s.split(&folder).unwrap();
                s.merge(&folder).unwrap();
                if s.pma {
                    s.image.alpha(true)
                }
                let before = Image::decode(&data, s.atlas.width, s.atlas.height).unwrap();
                assert!(before.rgba == s.image.rgba, "{:?}", a.png);
                verified += 1;
                fs::remove_dir_all(folder).unwrap()
            }
        }
    }
    assert!(verified > 0);
    println!(
        "{} skins {actions} actions {verified} roundtrips, mismatches {issues:?}",
        lib.heroes.len()
    );
    fs::remove_dir_all(tmp).unwrap()
}
