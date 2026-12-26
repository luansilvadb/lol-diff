use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Ratio, Said};

const WAVES: &str = "Fire at Will";
const BALL: &str = "Death's Daughter";

/// Bought once with silver serpents: had or not.
const fn upgrade(name: &'static str) -> Piece {
    Piece::Counter { name, stacks: None, per: &[], max: Some(Said(1)), boosts_of: None, gains: &[] }
}

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown { counted: &[Attack], cooldown: Of("P", "Cooldown"), hits: &[Take("P", "TotalDamage")] },
    Piece::Fix(Fix::Renewed("P", Hit(E))),
    Piece::Cleanse { slot: W, only_slows: false },
    // The keg deals the damage of the attack that blows it up, which hits nothing else: setting it and
    // lighting it take the time of that attack.
    Piece::Fix(Fix::PlusCritAttack("E", "BonusDamageToChampions")),
    Piece::Fix(Fix::CastTime("E", Said(1))),
    // It goes off once it is down to its last point, two seconds for each early on and half of one late;
    // the second of a chain finds the first one ready.
    Piece::Fix(Fix::LandsAfter("E", Of("E", "BarrelBaseDecay*0.5"))),
    Piece::Pierces { slot: E, armor: ("E", "BarrelArmorPenetration") },
    // The waves are spread over the whole barrage, one after another.
    Piece::Fix(Fix::Count("R", "OneWaveDamage", Said(1))),
    Piece::Fix(Fix::Every(
        "R",
        "OneWaveDamage",
        Ratio("R", "ZoneDuration", "TotalWavesTooltip"),
        Some(Of("R", "ZoneDuration")),
    )),
    // What the silver serpents buy for it, each had or not: half as many waves more, in the words of
    // the tooltip, and the great ball in the middle.
    upgrade(WAVES),
    Piece::Fix(Fix::PerCount {
        at: "R",
        value: "OneWaveDamage",
        counter: WAVES,
        each: "OneWaveDamage*0.5",
        every: "1",
    }),
    upgrade(BALL),
    Piece::Fix(Fix::When("R", "DeathsDaughterDamage", Always)),
    Piece::Fix(Fix::OnlyWith("R", "DeathsDaughterDamage", BALL)),
    // The records time the shot, not the wait before it.
    Piece::Fix(Fix::CastTime("Q", Hundredths(25))),
    Piece::Fix(Fix::Ground("R", Said(0))),
];
