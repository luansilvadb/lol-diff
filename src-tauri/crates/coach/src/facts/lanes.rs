//! Who really played which lane. The client's word is wrong now and then (three junglers on a
//! team), but two things it does not guess: whoever has Smite is the jungler, and whoever has the
//! item of the support's quest is the support.

use advisor::{Kind, Lane};

use super::Player;
use crate::book::Book;
use crate::known::{assign, Claim};
use crate::typical::SMITE;

fn named(player: &Player) -> Option<Lane> {
    match player.lane.as_str() {
        "UTILITY" => Some(Lane::Support),
        other => Lane::from_role(other),
    }
}

fn proven(book: &Book, player: &Player) -> Option<Lane> {
    let quest = |id: &u32| {
        book.catalog
            .get(*id)
            .is_some_and(|i| i.kind == Kind::Support)
    };
    if player.spells.contains(&SMITE) {
        Some(Lane::Jungle)
    } else if player.items.iter().any(quest) {
        Some(Lane::Support)
    } else {
        None
    }
}

/// The lane of each of the five: what is proven, then a name nobody else on the team was given,
/// then where the champion is usually played.
pub(super) fn settle(book: &Book, team: &[&Player; 5]) -> [Lane; 5] {
    let proven = team.map(|player| proven(book, player));
    let told: [Option<Lane>; 5] = std::array::from_fn(|at| {
        proven[at].or_else(|| named(team[at]).filter(|lane| !proven.contains(&Some(*lane))))
    });
    let claims = std::array::from_fn(|at| {
        let alone = told.iter().filter(|lane| **lane == told[at]).count() == 1;
        Claim::of(
            book.champion(&team[at].champion),
            told[at].filter(|_| alone),
        )
    });
    assign(&claims)
}
