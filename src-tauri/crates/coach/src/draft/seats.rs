//! Who sits where in a draft: the lanes nobody told are worked out from who usually plays them.

use advisor::Lane;

use super::table::DraftTable;
use crate::known::{assign, Claim, LANES};

/// Somebody in the draft: their row of the table and the lane they play. The row may be of another
/// lane, for whoever is never seen in this one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Seated {
    pub row: usize,
    pub lane: Lane,
}

/// Somebody already picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taken {
    pub champion: String,
    pub lane: Option<Lane>,
}

/// A draft as my side sees it, without me.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub lane: Lane,
    pub allies: Vec<Taken>,
    pub enemies: Vec<Taken>,
    pub banned: Vec<String>,
}

fn claim(table: &DraftTable, one: Option<&Taken>) -> Claim {
    let Some(one) = one else { return Claim::Open };
    let rate = |lane| {
        table
            .find(&one.champion, lane)
            .map_or(0.0, |at| table.picks[at].rate)
    };
    match one.lane {
        Some(lane) => Claim::Given(lane),
        None => Claim::Rates(LANES.map(rate)),
    }
}

/// The lanes of a team of which `first` is known to play its own.
fn seated(table: &DraftTable, first: Option<Lane>, team: &[Taken]) -> Vec<(String, Seated)> {
    let mine = usize::from(first.is_some());
    let claims: [Claim; 5] = std::array::from_fn(|seat| match (seat, first) {
        (0, Some(lane)) => Claim::Given(lane),
        _ => claim(table, team.get(seat - mine)),
    });
    let lanes = assign(&claims);
    let team = team.iter().zip(&lanes[mine..]);
    let team = team.filter_map(|(one, &lane)| {
        let row = table.nearest(&one.champion, lane)?;
        Some((one.champion.clone(), Seated { row, lane }))
    });
    team.collect()
}

impl Draft {
    pub(super) fn allies(&self, table: &DraftTable) -> Vec<(String, Seated)> {
        seated(table, Some(self.lane), &self.allies)
    }

    pub(super) fn enemies(&self, table: &DraftTable) -> Vec<(String, Seated)> {
        seated(table, None, &self.enemies)
    }

    /// Nobody can pick a champion twice, nor one that is banned.
    pub fn is_free(&self, champion: &str) -> bool {
        let taken = self
            .allies
            .iter()
            .chain(&self.enemies)
            .map(|one| &one.champion);
        let gone = taken.chain(&self.banned);
        !gone
            .into_iter()
            .any(|one| one.eq_ignore_ascii_case(champion))
    }
}
