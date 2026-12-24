//! The names this crate writes. Cleanup removes only folders named here.

/// Written last: a folder that has it is complete.
pub const MANIFEST_FILE: &str = "manifest.json";
/// In an installed base: it stands in for the damaged bundled one, and wins over it.
pub const MARKER_FILE: &str = "replaces-bundled";
/// Ends the name of whatever is not in its place yet.
pub const TEMP_SUFFIX: &str = ".partial";

pub fn release_folder(release: u32) -> String {
    release.to_string()
}

/// The release a folder name stands for, only in the exact form this crate writes.
pub fn release_of(name: &str) -> Option<u32> {
    name.parse().ok().filter(|release| release_folder(*release) == name)
}

/// Where a release is assembled. One per process: two copies of the app must not share it.
pub fn staging_folder(release: u32) -> String {
    format!("{release}{TEMP_SUFFIX}-{}", std::process::id())
}

/// Where an unusable folder that has the name of a release is moved out of the way.
pub fn aside_folder(release: u32) -> String {
    format!("{}.old", staging_folder(release))
}

/// Whether `name` is one of the two folders above, of any process.
pub fn is_leftover(name: &str) -> bool {
    let Some((release, rest)) = name.split_once(TEMP_SUFFIX) else {
        return false;
    };
    let process = rest.strip_prefix('-').map(|rest| rest.strip_suffix(".old").unwrap_or(rest));
    let numbered = process.is_some_and(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
    release_of(release).is_some() && numbered
}
