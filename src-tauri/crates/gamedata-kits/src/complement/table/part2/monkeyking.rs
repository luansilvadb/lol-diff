use gamedata::kit::BoostStat::{Armor, MoveSpeed};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Refunded::Itself;
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::Trigger::{Attack, Cast, Hit};
use gamedata::kit::{Stat, Target};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

const fn sooner(on: gamedata::kit::Trigger) -> Piece {
    Piece::Fix(Fix::AlsoRefund { at: "Q", on, what: Itself, seconds: Some("CooldownDecrease"), share: None })
}

pub const PIECES: &[Piece] = &[
    // A fight holds every stack within a few seconds.
    Piece::Fix(Fix::Scale("P", "HealthPercentPer5", Of("P", "TooltipMult"))),
    Piece::Stacking {
        counted: &[Attack, Hit(E), Hit(R)],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "StackDuration"),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: Armor, value: "BonusArmor", less: None }],
    },
    sooner(Hit(E)),
    sooner(Hit(R)),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // The clone attacks at about his own base pace, and spins when he does.
    Piece::Fix(Fix::AddShareOf {
        at: "W",
        kind: Physical,
        value: "CloneDamageMod*100",
        of: Stat::AttackDamage,
        target: false,
    }),
    Piece::Proxy {
        slot: W,
        max: Said(1),
        seconds: Some(Of("W", "CloneDuration")),
        interval: Some(Hundredths(145)),
        hits: &[Take("W", "CloneDamageMod")],
        replaces: false,
    },
    Piece::Fix(Fix::AddPartOf {
        at: "R",
        of: Take("R", "TotalDamageTT"),
        share: Some("spell.MonkeyKingDecoy:CloneDamageMod"),
        count: Said(1),
        kind: None,
    }),
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "CloneDuration")),
        on: &[Cast(R)],
        hits: &[Take("R", "CloneDamageMod")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // He spins twice, the second time a second after the first ends, and does not attack meanwhile.
    Piece::Fix(Fix::Count("R", "TotalDamageTT", Said(2))),
    Piece::Fix(Fix::Over("R", "TotalDamageTT", Of("R", "SpinDuration*2+LockoutTimeBetweenCasts"))),
    Piece::Fix(Fix::BoostLasts("R", MoveSpeed, Of("R", "SpinDuration"))),
    Piece::Fix(Fix::CastTime("R", Of("R", "SpinDuration*2"))),
    // It is aimed at one, and his images dash to two more.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Area)),
];
