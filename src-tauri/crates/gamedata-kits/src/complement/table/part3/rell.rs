use gamedata::kit::BoostStat::{AttackRange, AttackSpeed, FlatMoveSpeed, MoveSpeed};
use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::{BoostStat, Stat, Target};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // What she takes from the target, a fifth with each hit: three of them on average.
    Piece::Fix(Fix::Shred {
        at: "P",
        armor: Some("MaxPercentTooltipOnly*0.6"),
        magic_resist: Some("MaxPercentTooltipOnly*0.6"),
        percent: true,
        seconds: Of("P", "ShredDuration"),
    }),
    Piece::Stacking {
        counted: &[Attack, AbilityHit],
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "ShredDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::Shatters { slot: Q, needs: None },
    Piece::Fix(Fix::Explained("Q", "shield")),
    Piece::Fix(Fix::DropBoost("W", AttackSpeed)),
    Piece::Fix(Fix::DropBoost("W", AttackRange)),
    Piece::Fix(Fix::AddControl("W", Stun, Of("W", "CrashDownStunDuration"))),
    Piece::Fix(Fix::ConditionalBoost("W", FlatMoveSpeed)),
    Piece::Fix(Fix::Form(W, "RellW_MountUp")),
    // Back on her mount the next attack knocks up and throws whom it meets behind her: what the
    // reading put here besides is what she loses on foot.
    Piece::Fix(Fix::DropControl("RellW_MountUp", KnockUp)),
    Piece::Fix(Fix::AddControl("RellW_MountUp", KnockUp, Of("W", "FlipStunDuration"))),
    Piece::Fix(Fix::LandsOn(&["RellW_MountUp"], Target::Area)),
    Piece::Fix(Fix::DropBoost("RellW_MountUp", AttackSpeed)),
    Piece::Fix(Fix::DropBoost("RellW_MountUp", AttackRange)),
    // On foot until she mounts again: slower, harder to kill.
    Piece::Transform {
        slot: Some(W),
        forms: &["RellW_MountUp"],
        seconds: None,
        boosts_of: None,
        gains: &[Gain { at: "W", stat: AttackSpeed, value: "DismountedASBoost*100", less: None }],
        attack_range: Some(Of("W", "DismountedRangeBoost")),
    },
    Piece::Fix(Fix::Convert {
        at: "W",
        to: BoostStat::Armor,
        from: Stat::Armor,
        bonus: false,
        share: Of("W", "ResistanceIncrease"),
    }),
    Piece::Fix(Fix::Convert {
        at: "W",
        to: BoostStat::MagicResist,
        from: Stat::MagicResist,
        bonus: false,
        share: Of("W", "ResistanceIncrease"),
    }),
    // Towards an enemy champion she is at the higher speed.
    Piece::Fix(Fix::DropBoost("E", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: MoveSpeed, value: "MaxMS*100", less: None },
        Some(Of("E", "Duration")),
    )),
    Piece::Fix(Fix::Empowers("E", Said(1), Some(Of("E", "Duration")))),
    Piece::Goes(Goes::Boost("E", MoveSpeed, gamedata::kit::Whom::Both)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
    // The leap is as long as the tooltip of the game shows it, without a value.
    Piece::Fix(Fix::CastTime("W", Hundredths(62))),
    Piece::Goes(Goes::Width("Q", Of("Q", "150"))),
    Piece::Fix(Fix::Reaches("R", Of("R", "InitialRadius"))),
];
