//! The one error type of the publisher. Sources that cannot be reached or read are not errors of
//! a run (see commands::check); these are.

use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Builder(#[from] gamedata_builder::Error),
    #[error("{}: {source}", path.display())]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{}: {source}", path.display())]
    Json { path: PathBuf, source: serde_json::Error },
    #[error("{0}")]
    Contract(#[from] gamedata::cdn::ContractError),
    /// The engine check itself did not run: a fault of the robot, not of the data.
    #[error("engine check: {0}")]
    Engine(String),
    /// The command cannot do what was asked.
    #[error("{0}")]
    Refused(String),
    #[error("{0}")]
    Usage(String),
}

impl Error {
    pub fn io(path: &Path) -> impl FnOnce(std::io::Error) -> Error + '_ {
        move |source| Error::Io { path: path.to_path_buf(), source }
    }

    pub fn json(path: &Path) -> impl FnOnce(serde_json::Error) -> Error + '_ {
        move |source| Error::Json { path: path.to_path_buf(), source }
    }
}

pub type Result<T> = std::result::Result<T, Error>;
