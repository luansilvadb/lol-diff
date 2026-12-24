//! Whether two builds hold the same database.

use super::FileEntry;
use crate::DbMeta;

pub const META_FILE: &str = "meta.json";

/// What a build holds, as one text: equal for two builds that differ only in the clock of
/// meta.json (`builtAt`), so the second one is not published.
pub fn content_listing(files: &[FileEntry], meta: &DbMeta) -> String {
    let mut lines: Vec<String> = files
        .iter()
        .filter(|file| file.path != META_FILE)
        .map(|file| format!("{} {} {}", file.path, file.sha256, file.size))
        .collect();
    lines.sort();
    // The rest of meta.json, in place of the file.
    let DbMeta { schema, version, languages, champions, items, failures, built_at: _ } = meta;
    lines.push(format!("meta {schema:?} {version} {languages:?} {champions} {items} {failures:?}"));
    lines.join("\n")
}
