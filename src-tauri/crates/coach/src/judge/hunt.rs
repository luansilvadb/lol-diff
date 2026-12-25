//! The enemies who may find me alone.

use std::collections::BTreeMap;
use std::sync::atomic::AtomicUsize;

use advisor::Threat;
use combat::{Fighter, Scene};

use super::field::{Field, Shared};
use super::fight::{Fight, Sides, Simulator};
use super::threat::{hunters, threats, MOST_THREATS};
use super::{approach, escape, reach};

/// With several line-ups there are as many encounters: fewer threats of each are enough.
const THREATS_PER_LINEUP: usize = 2;

pub(super) struct Hunt {
    pub sides: Shared,
    /// How likely each enemy is to get to me, by their place in the party.
    pub reach: BTreeMap<usize, f64>,
}

fn alone_with(enemy: usize) -> Sides {
    Sides {
        allies: Vec::new(),
        enemies: vec![enemy],
    }
}

/// Line-up by line-up, whoever beats me and can get to me. `me` holds what I usually do by then,
/// so the enemies chosen do not move with the items being weighed.
pub(super) fn hunt(field: &Field, me: &Fighter, simulator: Simulator) -> Hunt {
    let (book, lineups) = (field.judge.book, &field.judge.party.lineups);
    let away = escape(me);
    let ignored = AtomicUsize::new(0);
    let meet = |at: usize| -> (f64, f64) {
        let Some(enemy) = field.fighter(at, true) else {
            return (0.0, 0.0);
        };
        let chance = book.usual_approach().map_or(0.5, |(usual, usual_escape)| {
            reach(approach(&enemy), away, usual, usual_escape)
        });
        let sides = alone_with(at);
        let fight = Fight::new(Scene::Encounter, sides, 1.0, Vec::new(), vec![enemy]);
        (fight.margin(me, simulator, &ignored), chance)
    };
    let mut met: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for &at in lineups.iter().flat_map(|lineup| &lineup.enemies) {
        met.entry(at).or_insert_with(|| meet(at));
    }
    let most = if lineups.len() > 1 {
        THREATS_PER_LINEUP
    } else {
        MOST_THREATS
    };
    let (party, player) = (&field.judge.party, &field.judge.me.player);
    let about: Vec<Threat> = party
        .named
        .iter()
        .map(|at| Threat {
            lead: party.people[*at].lead(),
            reach: met.get(at).map_or(0.0, |(_, chance)| *chance),
        })
        .collect();
    let hunting = hunters(player.lane, player.minute, field.minute, &about);
    // The rest of the encounters are with whoever happens to be there.
    let chance = (1.0 - hunting.iter().sum::<f64>()) / lineups.len() as f64;
    let hunting = party
        .named
        .iter()
        .zip(hunting)
        .filter(|(_, share)| *share > 0.0);
    let mut sides: Shared = hunting
        .map(|(&at, share)| (alone_with(at), share))
        .collect();
    for lineup in lineups {
        let known = lineup.enemies.iter().filter_map(|at| met.get(at));
        let (margins, chances): (Vec<f64>, Vec<f64>) = known.copied().unzip();
        let shares = threats(&margins, &chances, most);
        let hunters = lineup
            .enemies
            .iter()
            .zip(shares)
            .filter(|(_, share)| *share > 0.0);
        sides.extend(hunters.map(|(&at, share)| (alone_with(at), share * chance)));
    }
    Hunt {
        sides,
        reach: met
            .into_iter()
            .map(|(at, (_, chance))| (at, chance))
            .collect(),
    }
}
