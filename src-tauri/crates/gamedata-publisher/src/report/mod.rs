//! What a run did, for the person reading the log.

mod render;

use gamedata::cdn::HeldReason;

pub use render::{markdown, text};

use crate::candidate::IconCount;
use crate::validate::{NumberChange, SheetNotes};

/// The run that announces held data fails with this, so that GitHub mails the owner.
pub const EXIT_HELD: u8 = 3;
/// The run at which the sources have been unreachable for the whole grace period.
pub const EXIT_SOURCES_DOWN: u8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Outcome {
    Published,
    Approved,
    RolledBack,
    #[default]
    Unchanged,
    /// Held, and not a run to fail for it: one did already, or a later one will.
    StillHeld,
    Held,
    SourcesDown {
        since: u64,
    },
    SourcesDownTooLong {
        since: u64,
    },
}

impl Outcome {
    pub fn exit_code(self) -> u8 {
        match self {
            Outcome::Held => EXIT_HELD,
            Outcome::SourcesDownTooLong { .. } => EXIT_SOURCES_DOWN,
            _ => 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct Builds {
    pub compared: u32,
    pub same_percent: f64,
    pub changed: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Report {
    pub outcome: Outcome,
    /// The patch looked at; the release is the one now current.
    pub patch: Option<String>,
    pub release: Option<u32>,
    /// Champions and items of the build looked at.
    pub records: Option<(usize, usize)>,
    pub icons: Option<IconCount>,
    pub new_champions: Vec<String>,
    pub new_items: Vec<String>,
    pub numbers: Vec<NumberChange>,
    pub builds: Option<Builds>,
    pub sheets: SheetNotes,
    /// Why data is held, and whether `approve` can publish it.
    pub reasons: Vec<HeldReason>,
    pub approvable: bool,
    pub warnings: Vec<String>,
}
