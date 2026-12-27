//! One look for new data.

use gamedata::cdn::Index;

use crate::remote::read_index;
use crate::{Base, Bases, Error, Fetch};

/// What it found. The parts are independent: the index can be read and the installation still
/// fail, and then both the index and the error are there.
#[derive(Debug)]
pub struct Round {
    pub index: Option<Index>,
    /// A newer base, now complete on disk.
    pub installed: Option<Base>,
    pub error: Option<Error>,
}

impl Round {
    pub fn succeeded(&self) -> bool {
        self.error.is_none()
    }
}

impl Bases {
    /// Reads the index and installs its release when it is newer than the active base. Nothing is
    /// installed over a local base that would stay on screen anyway.
    pub fn update(&self, fetch: &dyn Fetch) -> Round {
        let index = match read_index(fetch) {
            Ok(index) => index,
            Err(error) => return Round { index: None, installed: None, error: Some(error) },
        };
        let active = self.active();
        let kept = active.as_ref().is_some_and(|base| self.keeps(base));
        let newer = !kept && index.release > active.as_ref().map_or(0, Base::release);
        let (installed, error) = match newer.then(|| self.install(fetch, index.release, active.as_ref())) {
            Some(Ok(base)) => (Some(base), None),
            Some(Err(error)) => (None, Some(error)),
            None => (None, None),
        };
        Round { index: Some(index), installed, error }
    }
}
