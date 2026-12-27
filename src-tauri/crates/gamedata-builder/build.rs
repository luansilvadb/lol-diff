//! Takes along what `coach progress` keeps with the code, when there is any: a file that is not
//! there yet cannot be named by `include_bytes!`.

use std::path::{Path, PathBuf};

fn main() -> std::io::Result<()> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../coach/data");
    // The folder, not the file: Cargo runs this every time for a file that does not exist.
    println!("cargo::rerun-if-changed={}", folder.display());
    let file = folder.join("progress.json");
    let kept = match file.is_file() {
        true => format!("Some(include_bytes!({:?}))", file),
        false => "None".to_string(),
    };
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default());
    std::fs::write(out.join("kept_progress.rs"), kept)
}
