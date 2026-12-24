use std::io;
use std::path::{Path, PathBuf};

use gamedata::cdn::ContractError;
use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No network, an HTTP error, a timeout, a refused redirect.
    #[error("{url}: {reason}")]
    Download {
        url: String,
        reason: String,
        /// Nothing was answered: no network, no name, no trust, or it took too long.
        offline: bool,
    },
    #[error("{what}: more than the {limit} bytes allowed")]
    TooLarge { what: String, limit: u64 },
    #[error("{0}: size or sha256 is not what the manifest says")]
    Mismatch(String),
    #[error("{what} is not readable: {source}")]
    Json { what: String, source: serde_json::Error },
    #[error(transparent)]
    Contract(#[from] ContractError),
    /// A rule of this crate: an address, a folder or a manifest that must not be used.
    #[error("refused: {0}")]
    Refused(String),
    #[error("{}: {source}", path.display())]
    File { path: PathBuf, source: io::Error },
}

impl Error {
    pub(crate) fn file(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
        move |source| Error::File { path: path.to_path_buf(), source }
    }
}

/// As its message, like the errors of the app's commands.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
