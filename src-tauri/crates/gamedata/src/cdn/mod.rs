//! The contract of the published database (the CDN). Everything of one database layout lives
//! under `v<SCHEMA>/`, so a future layout gets another folder and this one keeps serving the apps
//! that only read it:
//!
//! - `index.json`: the newest release; the only file that changes;
//! - `manifests/<release>.json`: every file of a release with its hash and size;
//! - `files/<sha256>.<ext>`: the contents, addressed by their hash and never changed, so an app
//!   downloads only what it does not have.
//!
//! Going back is publishing a new release with the files of an older one.

pub mod codes;
mod content;
mod index;
mod manifest;
mod paths;

pub use content::{content_listing, META_FILE};
pub use index::{Held, HeldReason, Index};
pub use manifest::{FileEntry, Manifest};
pub use paths::{check_path, file_name, file_path, format_dir, in_format, index_path, manifest_path, ContractError};
