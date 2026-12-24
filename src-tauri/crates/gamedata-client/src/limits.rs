//! How much is accepted from the site: a broken or hostile one must not fill the memory or the
//! disk. Today (patch 16.25) the index has 0.4 KB, the manifest 168 KB, there are 1342 files, the
//! largest has 489 KB and all of them 15 MB.

/// A few fields and, while data is held, about a dozen short reasons.
pub const INDEX_BYTES: u64 = 64 * 1024;
/// About 125 bytes a file: room for 30 000 files, twenty times today's.
pub const MANIFEST_BYTES: u64 = 4 * 1024 * 1024;
/// Sixteen times today's largest file (the texts of one language).
pub const FILE_BYTES: u64 = 8 * 1024 * 1024;
/// A whole database: eight times today's.
pub const DATABASE_BYTES: u64 = 128 * 1024 * 1024;
/// Files fetched at once: the database is over a thousand small files.
pub const PARALLEL: usize = 8;
