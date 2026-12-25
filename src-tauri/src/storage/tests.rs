use std::fs;
use std::path::{Path, PathBuf};

use super::files;
use super::paths::DataPaths;
use crate::error::{Error, Result};

/// A data folder holding one match file and, beside it and outside of it, a folder with a file
/// that must survive; under `target/`.
fn folders(name: &str) -> (DataPaths, PathBuf) {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("test-storage").join(name);
    let _ = fs::remove_dir_all(&base);
    let root = base.join("data");
    let outside = base.join("outside").join("secret.json");
    for file in [&root.join("profiles").join("a").join("match.json"), &outside] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "{}").unwrap();
    }
    (DataPaths { bundled: base.join("bundled"), root }, outside)
}

/// What the `data_remove` command does.
fn delete(paths: &DataPaths, rel: &str) -> Result<()> {
    files::remove(&paths.unlinked(rel)?)
}

#[test]
fn a_file_of_the_data_folder_is_deleted_and_its_folder_stays() {
    let (paths, _) = folders("inside");

    delete(&paths, "profiles/a/match.json").unwrap();

    assert!(!paths.root.join("profiles/a/match.json").exists());
    assert!(paths.root.join("profiles/a").is_dir());
}

#[test]
fn a_file_that_is_not_there_is_no_error() {
    let (paths, _) = folders("missing");

    delete(&paths, "profiles/a/none.json").unwrap();
    delete(&paths, "profiles/none/deeper/none.json").unwrap();
}

#[test]
fn a_folder_is_not_deleted() {
    let (paths, _) = folders("folder");

    for rel in ["profiles/a", "", "."] {
        assert!(delete(&paths, rel).is_err(), "{rel:?}");
    }
    assert!(paths.root.join("profiles/a/match.json").is_file());
}

#[test]
fn a_path_outside_the_data_folder_is_refused() {
    let (paths, outside) = folders("absolute");

    for rel in [outside.to_str().unwrap(), "/outside/secret.json", "C:secret.json", r"\\localhost\share\secret.json"] {
        assert!(matches!(delete(&paths, rel), Err(Error::Path(_))), "{rel}");
    }
    assert!(outside.is_file());
}

#[test]
fn going_up_is_refused() {
    let (paths, outside) = folders("up");

    for rel in ["../outside/secret.json", "profiles/../../outside/secret.json", r"profiles\..\..\outside\secret.json"] {
        assert!(matches!(delete(&paths, rel), Err(Error::Path(_))), "{rel}");
    }
    // Names that only look like "..": refused or not found, never the folder above.
    for rel in [".. /outside/secret.json", ".../outside/secret.json", "profiles/.. /.. /outside/secret.json"] {
        let _ = delete(&paths, rel);
        assert!(outside.is_file(), "{rel}");
    }
    assert!(outside.is_file());
}

/// A junction, which Windows lets any user create (a symlink needs a privilege).
#[cfg(windows)]
fn junction(link: &Path, to: &Path) {
    let made = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link).arg(to).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
}

#[cfg(windows)]
#[test]
fn a_link_is_not_followed() {
    let (paths, outside) = folders("link");
    let beyond = outside.parent().unwrap();
    junction(&paths.root.join("shortcut"), beyond);
    junction(&paths.root.join("profiles").join("a").join("shortcut"), beyond);

    for rel in ["shortcut/secret.json", "profiles/a/shortcut/secret.json", "shortcut", "shortcut/none.json"] {
        assert!(matches!(delete(&paths, rel), Err(Error::Path(_))), "{rel}");
    }
    assert!(outside.is_file());
    assert!(paths.root.join("shortcut").join("secret.json").is_file(), "the link itself stays");
}
