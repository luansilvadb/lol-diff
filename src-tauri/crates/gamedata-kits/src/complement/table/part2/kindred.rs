use gamedata::kit::BoostStat::AttackRange;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::StateKind::Undying;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Takedown};
use gamedata::kit::Whom::Team;

use super::super::super::piece::{every_nth, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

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
    further(Of("P", "InitialMarkThreshold+AdditionalMarkThreshold"), NEXT),
    further(Of("P", "InitialMarkThreshold+AdditionalMarkThreshold*2"), NEXT),
    further(Of("P", "InitialMarkThreshold+AdditionalMarkThreshold*3"), NEXT),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // Nobody dies on the blessed ground, as nobody goes without the heal at its end.
    Piece::Goes(Goes::State("R", Undying, Team)),
    // Wolf bites by himself for as long as the territory lasts, at a pace of his own: his record says
    // 0.558 a second, 2.7% more each level, and he has a quarter of the attack speed Lamb buys. With
    // hers of the middle of a match that is 0.7 to 0.8, whatever else she buys.
    Piece::Proxy {
        slot: W,
        max: Said(1),
        seconds: Some(Of("W", "ZoneDuration")),
        interval: Some(Hundredths(140)),
        hits: &[Take("W", "BaseWolfDamage"), Take("W", "PercentWolfDamage")],
        replaces: false,
    },
    Piece::CooldownDuring { slot: W, seconds: ("W", "ZoneDuration"), key: Q, becomes: ("Q", "CDNewValue") },
    // A hundred stacks at five an attack and as many again from walking between two of them, one for
    // each 27 units; the heal is whole with 80% of her health missing.
    Piece::Fix(Fix::ForEachMissing { at: "W", value: "AttackHeal", each: "0.8" }),
    every_nth(&[Attack], Said(10), &[Take("W", "AttackHeal")]),
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // Wolf pounces at the third attack.
    Piece::Fix(Fix::Empowers("E", Said(3), Some(Of("E", "TotalDuration")))),
    Piece::Fix(Fix::NextAttack("E", "BaseBiteDamage")),
    Piece::Fix(Fix::NextAttack("E", "PercentBiteDamage")),
];
