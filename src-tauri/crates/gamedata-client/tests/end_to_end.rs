//! A small site served over real HTTP: install, update, repair and the binary.

mod common;

use std::collections::HashMap;
use std::process::Command;
use std::sync::{Arc, Mutex};

use common::server::{serve, Reply, Server};
use common::{changed, entry, folder, holds, manifest, names, sample, Files};
use gamedata::cdn::{file_path, index_path, manifest_path, Index};
use gamedata_client::{damaged, Bases, Depth, HttpFetch};

type Site = Arc<Mutex<HashMap<String, Vec<u8>>>>;

fn publish(site: &Site, release: u32, files: &Files) {
    let mut site = site.lock().unwrap();
    for (path, content) in files {
        site.insert(file_path(&entry(path, content)), content.to_vec());
    }
    let manifest = manifest(release, "16.25.1", files);
    let time = manifest.published_at.clone();
    let patch = manifest.patch.clone();
    let index = Index { format: gamedata::SCHEMA, release, patch, published_at: time.clone(), checked_at: time, held: None };
    site.insert(manifest_path(release), serde_json::to_vec(&manifest).unwrap());
    site.insert(index_path(), serde_json::to_vec(&index).unwrap());
}

/// Gzipped, under a folder, as GitHub Pages serves it.
fn pages(site: &Site) -> Server {
    let site = site.clone();
    serve(move |path| {
        match path.strip_prefix("lol-diff/").and_then(|path| site.lock().unwrap().get(path).cloned()) {
            Some(body) => Reply { gzip: true, ..Reply::ok(&body) },
            None => Reply::status(404),
        }
    })
}

#[test]
fn installs_updates_and_repairs_over_http() {
    let dir = folder("end-to-end");
    let site = Site::default();
    publish(&site, 1, &sample());
    let server = pages(&site);
    let fetch = HttpFetch::new(&format!("{}lol-diff/", server.url)).unwrap();
    let bases = Bases::new(dir.join("root"), dir.join("none"));

    let first = bases.update(&fetch);
    assert!(first.succeeded(), "{:?}", first.error);
    assert!(holds(&first.installed.unwrap().dir, &sample()));
    assert_eq!(server.asked().len(), 2 + sample().len());

    let next = changed(&sample(), "texts/en.json", br#"{"Annie":"ice"}"#);
    publish(&site, 2, &next);
    let base = bases.update(&fetch).installed.unwrap();
    assert!(holds(&base.dir, &next));
    assert_eq!(server.asked().len(), 3);

    std::fs::remove_file(base.dir.join("champions.json")).unwrap();
    bases.repair(&fetch, &base, &damaged(&base, Depth::Quick)).unwrap();
    assert!(holds(&base.dir, &next));
    assert_eq!(server.asked().len(), 1);
    bases.clean().unwrap();
    assert_eq!(names(&dir.join("root")), ["2"]);
}

#[test]
fn the_binary_downloads_the_current_release_into_a_folder() {
    let dir = folder("end-to-end-binary");
    let site = Site::default();
    publish(&site, 4, &sample());
    let server = pages(&site);
    let url = format!("{}lol-diff/", server.url);
    let binary = env!("CARGO_BIN_EXE_gamedata-client");
    let run = Command::new(binary).args(["--url", &url, "--out"]).arg(dir.join("database")).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(String::from_utf8_lossy(&run.stdout).contains("release 4, patch 16.25.1, 5 files"));
    assert!(holds(&dir.join("database"), &sample()));
    let refused = Command::new(binary).args(["--url", "http://example.com/", "--out"]).arg(dir.join("x")).output().unwrap();
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("only https"));
    assert_eq!(names(&dir), ["database"]);
}
