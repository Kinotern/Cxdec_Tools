use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const FORMATS_JSON: &str = "src/bin/formats.json";

// Runs the command-line entry point.
fn main() {
    println!("cargo:rerun-if-changed={FORMATS_JSON}");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let Some(profile_dir) = find_profile_dir(&out_dir) else {
        return;
    };
    let src = Path::new(FORMATS_JSON);
    let dst = profile_dir.join("formats.json");
    if let Err(err) = fs::copy(src, &dst) {
        panic!(
            "failed to copy {} to {}: {err}",
            src.display(),
            dst.display()
        );
    }
}

// Finds profile dir.
fn find_profile_dir(out_dir: &Path) -> Option<PathBuf> {
    let mut current = out_dir;
    while let Some(parent) = current.parent() {
        if current.file_name().and_then(|name| name.to_str()) == Some("build") {
            return Some(parent.to_path_buf());
        }
        current = parent;
    }
    None
}
