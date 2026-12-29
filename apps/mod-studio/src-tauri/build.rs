use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=DMS_REQUIRE_DME");
    let required = env::var_os("DMS_REQUIRE_DME").is_some();
    for name in ["SDL2.dll", "LICENSE.txt"] {
        let path = format!("../../../packages/dme/dist/{name}");
        println!("cargo:rerun-if-changed={path}");
        let bytes = match fs::read(path) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => panic!("{e}"),
        };
        assert!(
            !required || !bytes.is_empty(),
            "Missing {name} from the DME build"
        );
        fs::write(out.join(name), bytes).unwrap();
    }
    tauri_build::build()
}
