//! Reading the base before a screen asks: whoever opens the app in the middle of a match wants to
//! know what to buy right then.

use super::failures::caught;
use super::EngineHost;
use crate::database::GameData;

impl EngineHost {
    /// Has every base read, with its sheets, as soon as it is on screen. It never returns: it takes
    /// a thread of its own.
    pub fn read_ahead(&self, data: &GameData) {
        let mut seen = None;
        loop {
            seen = data.after(&seen);
            // What cannot be read is for the first question to tell, which tries again.
            let _ = caught(|| self.shown(data).map(|loaded| loaded.over().is_some()));
        }
    }
}
