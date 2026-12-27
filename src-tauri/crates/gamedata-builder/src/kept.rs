//! What is kept with the code of `coach` only once it was made: a database goes without it until then.

/// How far the engine's builds have come against the ones people make (`coach progress`).
pub const PROGRESS: Option<&[u8]> = include!(concat!(env!("OUT_DIR"), "/kept_progress.rs"));
