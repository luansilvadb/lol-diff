use gamedata::kit::BoostStat::AttackRange;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Trigger::{Attack, Takedown};

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

const MARKS: &str = "KindredMarks";

// One step of reach once she holds `at` marks.
const fn further(at: Num, gains: &'static [Gain]) -> Piece {
    Piece::Milestone {
        name: MARKS,
        at,
        slot: None,
        hits: &[],
        controls: &[],
        boosts_of: None,
        gains,
        charges: None,
        execute_below: None,
    }
}

const FIRST: &[Gain] = &[Gain { at: "P", stat: AttackRange, value: "{d34fc902}", less: None }];
const NEXT: &[Gain] = &[Gain { at: "P", stat: AttackRange, value: "RangeIncrease", less: None }];

pub const PIECES: &[Piece] = &[
    Piece::Counter {
        name: MARKS,
        stacks: Some("{64290302}"),
        per: &[Takedown],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    // What the marks add to each key is already in its own numbers; only the reach is apart, one
    // step at the fourth and one more every third after it.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Explained("P", "boost AttackRange")),
    Piece::Fix(Fix::Drop("P", "WMarkBonus")),
    Piece::Fix(Fix::Drop("P", "EMarkBonus")),
    further(Of("P", "InitialMarkThreshold"), FIRST),
    further(Said(7), NEXT),
    further(Said(10), NEXT),
    further(Said(13), NEXT),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // Wolf bites by himself for as long as the territory lasts.
    Piece::Proxy {
        slot: W,
        max: Said(1),
        seconds: Some(Of("W", "ZoneDuration")),
        interval: None,
        hits: &[Take("W", "BaseWolfDamage"), Take("W", "PercentWolfDamage")],
        replaces: false,
    },
    Piece::CooldownDuring { slot: W, seconds: ("W", "ZoneDuration"), key: Q, becomes: ("Q", "CDNewValue") },
    // A hundred stacks at five an attack; the heal is whole with 80% of her health missing.
    Piece::Fix(Fix::ForEachMissing { at: "W", value: "AttackHeal", each: "0.8" }),
    every_nth(&[Attack], Said(20), &[Take("W", "AttackHeal")]),
];
