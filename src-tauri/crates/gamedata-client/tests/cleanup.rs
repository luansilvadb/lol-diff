//! What the cleanup removes, and all it must leave alone.

mod common;

use common::{folder, names, sample, tree, write, write_base};
use gamedata_client::Bases;

#[test]
fn other_releases_and_leftovers_go_and_nothing_else_is_touched() {
    let dir = folder("cleanup-root");
    let root = dir.join("root");
    write_base(&root.join("3"), 3, &sample());
    write_base(&root.join("4"), 4, &sample());
    for gone in ["1", "2", "5.partial-77", "5.partial-77.old"] {
        write(&root.join(gone).join("champions.json"), b"half");
    }
    let kept = ["img", "texts", "007", "5.partial", "5.partial-x", "5.partial-7.bak", "5.backup", "notes.partial-1", "-1"];
    for name in kept {
        write(&root.join(name).join("mine.txt"), b"mine");
    }
    write(&root.join("champions.json"), b"[]");
    write(&root.join("8"), b"a file, not a folder of this crate");
    Bases::new(&root, dir.join("none")).clean().unwrap();
    let mut left: Vec<&str> = kept.to_vec();
    left.extend(["4", "8", "champions.json"]);
    left.sort();
    assert_eq!(names(&root), left);
}

#[test]
fn with_the_bundled_base_in_use_every_release_under_the_root_goes() {
    let dir = folder("cleanup-bundled");
    write_base(&dir.join("bundled"), 4, &sample());
    write_base(&dir.join("root/3"), 3, &sample());
    write_base(&dir.join("root/4"), 4, &sample());
    let before = tree(&dir.join("bundled"));
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    bases.clean().unwrap();
    assert_eq!(names(&dir.join("root")), Vec::<String>::new());
    assert_eq!(tree(&dir.join("bundled")), before);
}

#[test]
fn a_local_base_that_wins_leaves_the_releases_of_the_installed_app() {
    let dir = folder("cleanup-local");
    write_base(&dir.join("bundled"), 0, &sample());
    write_base(&dir.join("root/3"), 3, &sample());
    let bases = Bases::new(dir.join("root"), dir.join("bundled"));
    bases.clone().local_first(true).clean().unwrap();
    assert_eq!(names(&dir.join("root")), ["3"]);
    write_base(&dir.join("root/4"), 4, &sample());
    bases.clean().unwrap();
    assert_eq!(names(&dir.join("root")), ["4"]);
}

#[test]
fn a_root_that_does_not_exist_is_nothing_to_clean() {
    let dir = folder("cleanup-none");
    Bases::new(dir.join("root"), dir.join("none")).clean().unwrap();
    assert!(!dir.join("root").exists());
}

#[cfg(windows)]
#[test]
fn a_junction_with_the_name_of_a_release_is_not_followed() {
    let dir = folder("cleanup-junction");
    write(&dir.join("elsewhere/precious.txt"), b"precious");
    write_base(&dir.join("root/2"), 2, &sample());
    let link = dir.join("root").canonicalize().unwrap().join("1");
    let target = dir.join("elsewhere").canonicalize().unwrap();
    let command = format!("mklink /J \"{}\" \"{}\"", link.display(), target.display());
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new("cmd")
        .arg("/C")
        .raw_arg(command)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    Bases::new(dir.join("root"), dir.join("none")).clean().unwrap();
    assert_eq!(names(&dir.join("elsewhere")), ["precious.txt"]);
    std::fs::remove_dir(&link).unwrap();
}
