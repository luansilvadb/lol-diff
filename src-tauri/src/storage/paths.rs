//! The two folders the app may touch: its data folder (settings, history, downloaded databases,
//! the WebView2 profile) in %APPDATA%, and the database bundled with the program (read only).
//! The data stays out of the install folder because every update replaces that folder. Every
//! path the frontend sends is relative to the data folder and may not leave it.

use std::path::{Component, Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::error::{Error, Result};

pub struct DataPaths {
    /// %APPDATA%\LoL Diff (or LOLDIFF_USERDATA in development).
    pub root: PathBuf,
    /// The database snapshot in `database` next to the program.
    pub bundled: PathBuf,
}

impl DataPaths {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let root = match std::env::var_os("LOLDIFF_USERDATA") {
            Some(dir) => PathBuf::from(dir),
            None => app.path().data_dir()?.join("LoL Diff"),
        };
        let bundled = app.path().resource_dir()?.join("database");
        ensure_writable(&root)?;
        Ok(Self { root, bundled })
    }

    pub fn data(&self, rel: &str) -> Result<PathBuf> {
        join_relative(&self.root, rel)
    }

    /// `data` for what deletes: also refused when a link (a symlink or a junction) is met below
    /// the data folder, because deleting through it would reach files outside.
    pub fn unlinked(&self, rel: &str) -> Result<PathBuf> {
        let path = self.data(rel)?;
        let linked = path.ancestors().take_while(|step| *step != self.root)
            .any(|step| std::fs::symlink_metadata(step).is_ok_and(|found| found.is_symlink()));
        if linked {
            return Err(Error::Path(rel.to_string()));
        }
        Ok(path)
    }

    /// The WebView2 profile (cache, local storage) of both windows.
    pub fn webview(&self) -> PathBuf {
        self.root.join("webview")
    }
}

/// The folder exists and a file can be written there; the error names the folder.
fn ensure_writable(dir: &Path) -> Result<()> {
    let probe = dir.join(".write-test");
    let result = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&probe, b"ok")).and_then(|_| std::fs::remove_file(&probe));
    result.map_err(|e| Error::Other(format!("{}: {e}", dir.to_string_lossy())))
}

/// `base` joined with `rel` when `rel` holds only plain names ("profiles/abc/settings.json");
/// "..", absolute paths and drive prefixes are refused.
fn join_relative(base: &Path, rel: &str) -> Result<PathBuf> {
    let rel_path = Path::new(rel);
    let plain = rel_path.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
    if !plain {
        return Err(Error::Path(rel.to_string()));
    }
    Ok(base.join(rel_path))
}
