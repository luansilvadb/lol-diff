//! Who sits where in a draft: the lanes nobody told are worked out from who is met there most.

use advisor::Lane;

use super::strength::Strength;
use crate::known::{assign, Claim, LANES};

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

fn claim(table: &Strength, one: Option<&Taken>) -> Claim {
    let Some(one) = one else { return Claim::Open };
    // As many matches are counted in every lane, so they compare as they are.
    let met = |lane| table.own(&one.champion, lane).map_or(0, |own| own.matches);
    match one.lane {
        Some(lane) => Claim::Given(lane),
        None => Claim::Rates(LANES.map(|lane| f64::from(met(lane)))),
    }
}

/// The champion in each lane of a team, of which `first` is known to play its own.
fn seated<'a>(table: &Strength, first: Option<Lane>, team: &'a [Taken]) -> Vec<(Lane, &'a str)> {
    let mine = usize::from(first.is_some());
    let claims: [Claim; 5] = std::array::from_fn(|seat| match (seat, first) {
        (0, Some(lane)) => Claim::Given(lane),
        _ => claim(table, team.get(seat - mine)),
    });
    let lanes = assign(&claims);
    let team = team.iter().map(|one| one.champion.as_str());
    lanes.into_iter().skip(mine).zip(team).collect()
}

impl Draft {
    pub(super) fn allies(&self, table: &Strength) -> Vec<(Lane, &str)> {
        seated(table, Some(self.lane), &self.allies)
    }

    pub(super) fn enemies(&self, table: &Strength) -> Vec<(Lane, &str)> {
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
