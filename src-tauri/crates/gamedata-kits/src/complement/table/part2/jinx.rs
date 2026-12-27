use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Stat::MissingHealth;
use gamedata::kit::Trigger::{Attack, Takedown};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::{Cast, Of, Said};

pub const PIECES: &[Piece] = &[
    // Get Excited needs a takedown.
    Piece::Stacking {
        counted: &[Takedown],
        max: Said(5),
        seconds: Of("P", "BuffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    // The minigun is what hurts one target most; the rockets are for reach and for groups.
    Piece::Fix(Fix::When("Q", "RocketDamage", IfCondition)),
    Piece::Fix(Fix::Boost(Gain { at: "Q", stat: AttackSpeed, value: "MinigunAttackSpeedMax", less: None }, None)),
    Piece::Fix(Fix::Per("Q", AttackSpeed, Of("Q", "MinigunAttackSpeedStacks"))),
    Piece::Stacking {
        counted: &[Attack],
        max: Of("Q", "MinigunAttackSpeedStacks"),
        seconds: Of("Q", "MinigunAttackSpeedDuration"),
        boosts_of: Some("Q"),
        gains: &[],
    },
    Piece::Fix(Fix::NoCast(&["Q", "E"])),
    // The key's own record holds the animation.
    Piece::Fix(Fix::QuickerCast {
        at: "W",
        from: Cast("JinxWMissile"),
        least: Of("W", "JinxLowEndWCastTime"),
        per_hundredth: Of("W", "JinxWASpeedCastTimeScalarPerHundrethSecond"),
    }),
    // It is at its strongest after one second of flight, and then adds the health already missing.
    Piece::Fix(Fix::When("R", "DamageFloor", IfCondition)),
    Piece::Fix(Fix::When("R", "DamageMax", Always)),
    Piece::Fix(Fix::AddShareOf { at: "R", kind: Physical, value: "PercentDamage", of: MissingHealth, target: true }),
    // Once thrown, the chompers take this long to bite.
    Piece::Fix(Fix::LandsAfter("E", Of("E", "GrenadeArmTime"))),
];
