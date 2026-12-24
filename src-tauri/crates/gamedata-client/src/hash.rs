use gamedata::cdn::FileEntry;
use sha2::{Digest, Sha256};

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether `bytes` are the content the manifest names.
pub fn is_content(bytes: &[u8], entry: &FileEntry) -> bool {
    bytes.len() as u64 == entry.size && sha256(bytes) == entry.sha256
}
