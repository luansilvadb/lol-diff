use gamedata::kit::BoostStat::{AttackSpeed, DamageReduction};
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Stacking {
        counted: &[Attack],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "BuffDuration"),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "AttackSpeedPerStack", less: None }],
    },
    Piece::EveryNth {
        counted: &[Attack],
        every: Said(3),
        hits: &[Take("R", "OnHitDamage")],
        per_stack: &[],
        controls: &[],
    },
    Piece::CountsSooner { slot: R, seconds: ("R", "Duration"), every: Said(2) },
    // Only against abilities that hit an area.
    Piece::Fix(Fix::ConditionalBoost("E", DamageReduction)),
    Piece::Fix(Fix::When("E", "MaxDamage", AtBest)),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // He dodges first, and strikes who is around him when it ends.
    Piece::Later {
        slot: E,
        seconds: Of("E", "DodgeDuration"),
        within: Some(Reach("E")),
        hits: &[Take("E", "TotalDamage")],
        controls: &[("E", Stun)],
    },
    // What the attacks he dodges add.
    Piece::Fix(Fix::When("E", "MaxDamage", IfCondition)),
];
