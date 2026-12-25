//! What kind of fighter a champion is, measured by making it fight two dummies: how it deals its
//! damage, from how far, how fast, how long it lasts and how much it holds others in place.

use combat::{simulate, Fighter, Scene, Stats};
use fighters::{prepare, Person, Sheets};

use super::Spread;
use crate::judge::{approach, escape, farthest};

pub(super) const TRAITS: usize = 5;

/// Halfway through a match, with no items: those are what the measure is for.
const LEVEL: u8 = 11;
const MINUTE: f64 = 16.0;
/// Resistance the two dummies have, one of each kind.
const RESIST: f64 = 150.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Traits {
    pub figures: [f64; TRAITS],
    pub approach: f64,
    pub escape: f64,
}

fn dummy(armor: f64, magic_resist: f64) -> Fighter {
    Fighter {
        stats: Stats {
            health: 2500.0,
            armor,
            magic_resist,
            base_attack_damage: 130.0,
            attack_speed: 0.8,
            attack_range: 550.0,
            ..Stats::default()
        },
        level: LEVEL,
        ..Fighter::default()
    }
}

pub(super) fn traits(sheets: &Sheets, champion: &str) -> Option<Traits> {
    let person = Person {
        champion: champion.to_string(),
        level: LEVEL,
        minute: MINUTE,
        alone: true,
        ..Person::default()
    };
    let fighter = prepare(sheets, &person)?.with(&[]);
    let against = |armor: f64, magic_resist: f64| {
        let mine = std::slice::from_ref(&fighter);
        simulate(Scene::TeamFight, mine, &[dummy(armor, magic_resist)]).ok()
    };
    let (armored, warded) = (against(RESIST, 0.0)?, against(0.0, RESIST)?);
    let done = [&armored, &warded].map(|o| o.mine.first().copied().unwrap_or_default());
    // Times go by their logarithm: twice as long is one step, wherever it starts from.
    let log = |seconds: f64| seconds.max(0.1).ln();
    Some(Traits {
        figures: [
            log(armored.time_to_kill) - log(warded.time_to_kill),
            farthest(&fighter),
            log(armored.time_to_kill.min(warded.time_to_kill)),
            log((armored.time_to_die + warded.time_to_die) / 2.0),
            (done[0].control_seconds + done[1].control_seconds) / 2.0,
        ],
        approach: approach(&fighter),
        escape: escape(&fighter),
    })
}

/// Ranks of the abilities at every level.
pub(super) fn ranks(sheets: &Sheets, champion: &str) -> Vec<[u8; 4]> {
    let at = |level: u8| {
        let person = Person {
            champion: champion.to_string(),
            level,
            minute: MINUTE,
            alone: true,
            ..Person::default()
        };
        prepare(sheets, &person).map(|prepared| prepared.ranks())
    };
    (1..=18).filter_map(at).collect()
}

pub(super) fn spread(values: &[f64]) -> Spread {
    let count = values.len().max(1) as f64;
    let mean = values.iter().sum::<f64>() / count;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count;
    Spread {
        mean,
        deviation: variance.sqrt(),
    }
}
