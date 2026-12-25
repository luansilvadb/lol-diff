//! The lists of the folders, told from the files in them. The real ones give the date and size of
//! each entry; here the content stands in for the date, so that whatever changes is seen.

use std::collections::{BTreeMap, HashMap};

use gamedata_publisher::files::sha256;
use serde_json::{json, Value};

use super::{watched, HOST};

fn listing(folder: &str, files: &HashMap<String, String>) -> String {
    // By entry name: whether it is a folder, and what is under it in the order of the addresses.
    let mut entries: BTreeMap<&str, (bool, BTreeMap<&str, &str>)> = BTreeMap::new();
    for (url, content) in files {
        let Some(path) = url.strip_prefix(folder) else { continue };
        let name = path.split('/').next().unwrap_or(path);
        let (nested, under) = entries.entry(name).or_default();
        *nested = name.len() < path.len();
        under.insert(path, content);
    }
    let entry = |(name, (nested, under)): (&str, (bool, BTreeMap<&str, &str>))| {
        let all: String = under.values().copied().collect();
        let kind = if nested { "directory" } else { "file" };
        json!({ "name": name, "type": kind, "mtime": sha256(all.as_bytes()), "size": all.len() })
    };
    Value::Array(entries.into_iter().map(entry).collect()).to_string()
}

/// The list of every folder that is watched, by its address.
pub(super) fn listings(patch: &str, files: &HashMap<String, String>) -> Vec<(String, String)> {
    let address = |url: &String| url.replacen(&format!("{HOST}/json/"), &format!("{HOST}/"), 1);
    watched(patch).into_iter().map(|url| (url.clone(), listing(&address(&url), files))).collect()
}
