use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::{LeapTo, Target};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoost("P", MoveSpeed)),
    Piece::Rhythm {
        counted: &[Attack, AbilityHit],
        per_attack: None,
        every: Said(3),
        wait: Some(("P", "LockoutTime")),
        hits: &[Take("P", "ThreeHitDamage")],
        controls: &[],
        gains: &[Gain { at: "P", stat: MoveSpeed, value: "BonusMS", less: None }],
        lasts: Some(Of("P", "SpeedDuration")),
    },
    // As long as the target stays in the field.
    Piece::Fix(Fix::Lasts("Q", Slow, Of("Q", "ExpandDuration"))),
    // Every attack on a target low on health.
    Piece::Fix(Fix::PerAttack("W", "MissingHealthPercent")),
    Piece::Fix(Fix::Below("W", "MissingHealthPercent", Of("W", "BelowHealthThreshold"))),
    Piece::Fix(Fix::CastTime("E", Said(0))),
    // Grows with the health lost in the last seconds, which in a fight is most of what is missing.
    Piece::Fix(Fix::ByMissingHealth {
        at: "R",
        value: "TotalBaseHeal",
        target: false,
        most: Of("R", "PercentHealAmpPerPercentMissingHealth"),
        full: Said(1),
    }),
    // He goes back to where he was four seconds before. The one figure the record gives for how far
    // is the range it shows (castRangeDisplayOverride).
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Reach("R")), blink: true }),
    Piece::Goes(Goes::Leap("R", LeapTo::Away)),
    Piece::Fix(Fix::LandsAfter("W", Of("W", "DelayBeforeDetonation"))),
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // How long it stands, which no record says.
    Piece::Fix(Fix::ShieldLasts("W", Said(2))),
    // Only if he gets in there too is who is inside stunned, and is he shielded.
    Piece::Fix(Fix::ControlNeeds("W", Stun, Spot)),
    Piece::Fix(Fix::HitNeeds("W", "TotalShield", Spot)),
];
