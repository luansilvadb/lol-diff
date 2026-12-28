//! What a run did, for the person reading the log.

mod render;

use std::collections::BTreeSet;

use gamedata::cdn::HeldReason;

pub use render::{markdown, text};

use crate::candidate::IconCount;
use crate::problems::without_numbers;
use crate::proof::Reviewed;
use crate::validate::{NumberChange, SheetNotes};

/// The run that announces held data fails with this, so that GitHub mails the owner.
pub const EXIT_HELD: u8 = 3;
/// The run at which the sources have been unreachable for the whole grace period.
pub const EXIT_SOURCES_DOWN: u8 = 4;
/// The run that first finds something wrong with a sheet fails with this, after publishing.
pub const EXIT_SHEETS: u8 = 5;
/// How a proof that did not run is told from what one found, among what was already told.
const UNPROVED: &str = "unproved ";
/// The same for a sheet that jumped with our code.
const JUMPED: &str = "jumped ";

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
    /// Sheets the proof failed: the published one stayed, or the new one goes out as under study.
    pub kept: Vec<String>,
    pub studied: Vec<String>,
    /// Sheets that say much more or less by our code alone: they held nothing back.
    pub jumped: Vec<String>,
    pub newly_unread: Vec<String>,
    /// Something of the proof nobody was told of yet.
    pub sheet_news: bool,
    /// Why the proof did not run: nothing checked the sheets of the build looked at.
    pub unchecked: Option<String>,
    /// Why data is held, and whether `approve` can publish it.
    pub reasons: Vec<HeldReason>,
    pub approvable: bool,
    pub warnings: Vec<String>,
}

impl Report {
    /// Takes what the proof did; `told` are the problems a run has already failed for, and becomes
    /// those there are now, so that each is told once and again if it comes back.
    pub fn sheets_proved(&mut self, reviewed: &Reviewed, told: &mut BTreeSet<String>) {
        self.kept = reviewed.kept.clone();
        self.studied = reviewed.studied.clone();
        self.newly_unread = reviewed.unread.clone();
        self.sheet_news = !reviewed.problems.is_subset(told);
        told.retain(|known| known.starts_with(JUMPED));
        told.extend(reviewed.problems.iter().cloned());
    }

    /// Takes the sheets that jumped with our code, each told once like the proof's problems.
    pub fn sheets_jumped(&mut self, jumps: Vec<String>, told: &mut BTreeSet<String>) {
        let now: BTreeSet<String> = jumps.iter().map(|jump| format!("{JUMPED}{}", without_numbers(jump))).collect();
        self.sheet_news |= !now.is_subset(told);
        told.retain(|known| !known.starts_with(JUMPED));
        told.extend(now);
        self.jumped = jumps;
    }

    /// The proof did not run, for `why`. Each cause is news once, and again once a proof has run
    /// or another cause has taken its place; what the last proof found stays told.
    pub fn sheets_unproved(&mut self, why: &str, told: &mut BTreeSet<String>) {
        let cause = format!("{UNPROVED}{}", without_numbers(why));
        self.sheet_news = !told.contains(&cause);
        told.retain(|known| !known.starts_with(UNPROVED));
        told.insert(cause);
        self.unchecked = Some(why.to_string());
    }

    pub fn exit_code(&self) -> u8 {
        match self.outcome.exit_code() {
            0 if self.sheet_news => EXIT_SHEETS,
            code => code,
        }
    }
}
