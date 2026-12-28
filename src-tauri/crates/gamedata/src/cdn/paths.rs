//! Where each published file lives (relative to the root of the site), and which paths a
//! manifest may name.

use super::FileEntry;
use crate::SCHEMA;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum ContractError {
    #[error("path not allowed: {0:?}")]
    Path(String),
    #[error("not a sha256: {0:?}")]
    Hash(String),
    #[error("manifest of another format: {0}")]
    Format(u32),
    #[error("path listed twice: {0:?}")]
    Duplicate(String),
}

/// Windows opens a device, not a file, for these names with any extension.
const DEVICES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2",
    "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn plain_part(part: &str) -> bool {
    // Windows drops trailing dots and spaces, which would turn ".. " into "..".
    let trimmed = !part.is_empty() && !part.ends_with(['.', ' ']);
    let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
    trimmed && !DEVICES.contains(&stem.as_str())
}

/// Accepts only a plain relative path with `/` separators: no `..`, root, drive or backslash.
pub fn check_path(path: &str) -> Result<(), ContractError> {
    let forbidden = |c: char| c.is_control() || matches!(c, '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*');
    if path.contains(forbidden) || !path.split('/').all(plain_part) {
        return Err(ContractError::Path(path.to_string()));
    }
    Ok(())
}

pub fn format_dir() -> String {
    format!("v{SCHEMA}")
}

/// `path`, one of this format's, as the site names it under `format`.
pub fn in_format(path: &str, format: u32) -> String {
    path.replacen(&format_dir(), &format!("v{format}"), 1)
}

pub fn index_path() -> String {
    format!("{}/index.json", format_dir())
}

pub fn manifest_path(release: u32) -> String {
    format!("{}/manifests/{release}.json", format_dir())
}

/// `<sha256>.<ext>`, with the extension of the file the content belongs to.
pub fn file_name(entry: &FileEntry) -> String {
    let name = entry.path.rsplit('/').next().unwrap_or_default();
    match name.rsplit_once('.') {
        Some((_, ext)) if ext.bytes().all(|b| b.is_ascii_alphanumeric()) => {
            format!("{}.{}", entry.sha256, ext.to_ascii_lowercase())
        }
        _ => entry.sha256.clone(),
    }
}

pub fn file_path(entry: &FileEntry) -> String {
    format!("{}/files/{}", format_dir(), file_name(entry))
}
