//! The note of each pick in a draft: seconds of fighting a minute it brings over the usual pick of
//! the lane, with these nine around it.

use super::reader::Reader;
use super::seats::Draft;
use super::table::{DraftTable, Scenes};

/// What one of the others changes for a pick.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub champion: String,
    pub ally: bool,
    pub scenes: Scenes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub champion: String,
    /// Seconds a minute, with what may still go wrong taken off. The best pick has the most.
    pub seconds: f64,
    /// By scene, whoever is unknown being as usual.
    pub scenes: Scenes,
    /// What it brings among usual people, by scene: part of `scenes`.
    pub strength: Scenes,
    /// What each one already picked changes: the rest of `scenes`.
    pub parts: Vec<Part>,
    /// What those who answer the pick may take from it, over what they take from the usual one:
    /// `seconds` is this and all of `scenes`.
    pub answers: f64,
    /// How much of what the others can change is already known, 0 to 1.
    pub certainty: f64,
}

impl DraftTable {
    /// Every pick of the lane that is still free, best first.
    pub fn notes(&self, draft: &Draft) -> Vec<Note> {
        let reader = Reader::new(self, draft, draft.lane);
        let free = reader.apart.picks.iter().map(|(at, _)| *at);
        let free = free.filter(|&at| draft.is_free(&self.picks[at].champion));
        let mut notes = reader.notes(free);
        notes.sort_by(|a, b| {
            b.seconds
                .total_cmp(&a.seconds)
                .then_with(|| a.champion.cmp(&b.champion))
        });
        notes
    }

    /// The note of one champion, also in a lane it is never seen in. `None` when the table does
    /// not know it.
    pub fn note(&self, draft: &Draft, champion: &str) -> Option<Note> {
        let me = self.nearest(champion, draft.lane)?;
        let reader = Reader::new(self, draft, self.picks[me].lane());
        reader.notes(std::iter::once(me)).pop()
    }
}
