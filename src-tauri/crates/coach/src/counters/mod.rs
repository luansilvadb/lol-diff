//! Who a champion does well or badly against, in the lane and in the rest of the match.

use advisor::Lane;

use crate::draft::{Apart, DraftTable};

/// Seconds of fighting a minute the champion gets out of facing this one, over what the usual pick
/// of the lane would: what is hard for everybody says nothing about the champion.
#[derive(Clone, Debug, PartialEq)]
pub struct Versus {
    pub champion: String,
    pub in_lane: f64,
    pub in_the_rest: f64,
}

impl Versus {
    pub fn seconds(&self) -> f64 {
        self.in_lane + self.in_the_rest
    }
}

/// Everybody it may face in the lane, the best to face first. Empty for a champion the table does
/// not know.
pub fn counters(table: &DraftTable, champion: &str, lane: Lane) -> Vec<Versus> {
    let Some(me) = table.nearest(champion, lane) else {
        return Vec::new();
    };
    let faced = Apart::new(table, lane)
        .everyone(false, me, lane)
        .into_iter();
    let faced = faced.filter_map(|(at, _, [in_lane, met, team])| {
        let champion = table.picks.get(at).filter(|_| at != me)?.champion.clone();
        let in_the_rest = met + team;
        Some(Versus {
            champion,
            in_lane,
            in_the_rest,
        })
    });
    let mut all: Vec<Versus> = faced.collect();
    all.sort_by(|a, b| {
        b.seconds()
            .total_cmp(&a.seconds())
            .then_with(|| a.champion.cmp(&b.champion))
    });
    all
}
