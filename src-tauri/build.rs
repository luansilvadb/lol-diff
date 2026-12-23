fn main() {
    // The app version comes from package.json, which tauri_build does not track: without this a
    // build over an existing target/ keeps the previous version in the executable.
    println!("cargo:rerun-if-changed=../package.json");
    tauri_build::build()
}
