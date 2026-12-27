//! Temporary folders, a tiny database and the two stand-ins for the site.
#![allow(dead_code)]

pub mod server;
mod site;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use gamedata::cdn::{FileEntry, Manifest};
use gamedata::SCHEMA;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;

#[allow(unused_imports)] // Each test file is a program of its own and uses a part of this.
pub use site::FakeSite;

/// Path and content of each file of a database.
pub type Files = Vec<(&'static str, &'static [u8])>;

pub fn sample() -> Files {
    vec![
        ("meta.json", br#"{"schema":8}"#),
        ("champions.json", br#"[{"id":"Annie"}]"#),
        ("texts/en.json", br#"{"Annie":"fire"}"#),
        ("img/champion/Annie.png", b"picture of Annie"),
        ("img/item/1001.png", b"picture of boots"),
        ("strength.json", br#"{"Annie":50}"#),
        ("tested.json", br#"{"champions":{}}"#),
    ]
}

/// `files` with the content of `path` replaced.
pub fn changed(files: &Files, path: &str, content: &'static [u8]) -> Files {
    files.iter().map(|&(name, old)| (name, if name == path { content } else { old })).collect()
}

/// An empty folder of its own, under `target/`.
pub fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gamedata-client").join(name);
    if path.exists() {
        fs::remove_dir_all(&path).unwrap();
    }
    fs::create_dir_all(&path).unwrap();
    path
}

pub fn entry(path: &str, content: &[u8]) -> FileEntry {
    let sha256 = Sha256::digest(content).iter().map(|byte| format!("{byte:02x}")).collect();
    FileEntry { path: path.to_string(), sha256, size: content.len() as u64 }
}

pub fn manifest(release: u32, patch: &str, files: &Files) -> Manifest {
    let files = files.iter().map(|(path, content)| entry(path, content)).collect();
    Manifest { format: SCHEMA, release, patch: patch.to_string(), published_at: "2026-12-24T10:00:00.000Z".into(), files }
}

/// This very second, as the robot writes it. A date fixed here would grow older than the rule about a
/// robot that stopped, and fail tests that have nothing to do with it.
pub fn now() -> String {
    let now = OffsetDateTime::from(SystemTime::now());
    let (month, (hour, minute, second)) = (u8::from(now.month()), now.to_hms());
    format!("{}-{month:02}-{:02}T{hour:02}:{minute:02}:{second:02}Z", now.year(), now.day())
}

pub fn write(path: &Path, content: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// A complete database folder, as one is found on a PC.
pub fn write_base(dir: &Path, release: u32, files: &Files) {
    for (path, content) in files {
        write(&dir.join(path), content);
    }
    let text = serde_json::to_vec(&manifest(release, &format!("16.{release}.1"), files)).unwrap();
    write(&dir.join("manifest.json"), &text);
}

/// Every file below `dir` with its content, sorted.
pub fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().map(Result::unwrap) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            found.extend(tree(&entry.path()).into_iter().map(|(path, content)| (format!("{name}/{path}"), content)));
        } else {
            found.push((name, fs::read(entry.path()).unwrap()));
        }
    }
    found.sort();
    found
}

/// Whether `dir` holds exactly `files`, besides the manifest and the marker.
pub fn holds(dir: &Path, files: &Files) -> bool {
    let mut wanted: Vec<(String, Vec<u8>)> = files.iter().map(|(path, content)| (path.to_string(), content.to_vec())).collect();
    wanted.sort();
    let mut found = tree(dir);
    found.retain(|(path, _)| path != "manifest.json" && path != "replaces-bundled");
    found == wanted
}

/// The names directly in `dir`, sorted; none when it does not exist.
pub fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).into_iter().flatten().map(Result::unwrap);
    let mut names: Vec<String> = entries.map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}
