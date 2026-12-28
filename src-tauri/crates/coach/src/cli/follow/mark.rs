//! What tells one engine from another: the program that asks, and the sheets and the table it reads.
//! The patch does not: both change at every fix within one.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

pub fn engine(files: &[PathBuf]) -> Result<String, String> {
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut hash = DefaultHasher::new();
    for path in std::iter::once(&program).chain(files) {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        bytes.hash(&mut hash);
    }
    Ok(format!("{:016x}", hash.finish()))
}
