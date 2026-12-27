use gamedata::kit::BoostStat::{
    Armor, AttackDamage, AttackRange, AttackSpeed, FlatMoveSpeed, Health, MagicResist, MoveSpeed,
};
use gamedata::kit::Circumstance::ChosenWall;
use gamedata::kit::ControlKind::{KnockBack, Slow, Stun};
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{every_nth, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The record is the big form's; the small one throws its boomerang from afar.
    Piece::Fix(Fix::Shoots(400)),
    // The bonuses of the big form, which he does not have all the time.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackRange, value: "TotalAttackRange", less: None })),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: FlatMoveSpeed, value: "TotalMS", less: None })),
    // What the small one has over the big one, `TotalAS`, starts at 5.5% and grows with the level; the
    // growth is already in the record, which holds the small one's.
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackSpeed, value: "5.5", less: None })),
    every_nth(&[Attack, Hit(Q), Hit(E)], Num::Past("W", "MiniMaxStacks"), &[Take("W", "MiniTotalDamage")]),
    Piece::Fix(Fix::BoostByUltimate { at: "W", stat: MoveSpeed, value: "RHyperMovementSpeedPercent" }),
    // Rage fills from fighting; no key casts the change. He is tired of it for as long as it lasted.
    Piece::Transform {
        slot: None,
        forms: &["BigQ", "BigW", "BigE"],
        seconds: Some(Of("P", "TiredDuration")),
        boosts_of: None,
        gains: &[
            Gain { at: "P", stat: Health, value: "TotalMegaGnarHealth", less: None },
            Gain { at: "P", stat: Armor, value: "TotalMegaGnarArmor", less: None },
            Gain { at: "P", stat: MagicResist, value: "TotalMegaGnarMR", less: None },
            Gain { at: "P", stat: AttackDamage, value: "TotalMegaGnarAD", less: None },
            // What only the small one has.
            Gain { at: "P", stat: AttackRange, value: "TotalAttackRange*-1", less: None },
            Gain { at: "P", stat: FlatMoveSpeed, value: "TotalMS*-1", less: None },
            Gain { at: "P", stat: AttackSpeed, value: "TotalAS*-1", less: None },
        ],
        // Back to the 175 of the record.
        attack_range: Some(Of("P", "-225")),
    },
    Piece::NeedsForm { slot: R },
    // Picking the boulder up.
    Piece::Fix(Fix::RefundOfWhole { at: "GnarBigQ", on: Hit(Q), share: "MegaCDRefund*100" }),
    Piece::Fix(Fix::DefaultCast(&["GnarBigQ"])),
    Piece::Fix(Fix::Lasts("GnarBigE", Slow, Of("GnarE", "SlowDuration"))),
    Piece::Fix(Fix::NoCast(&["E", "GnarBigE"])),
    // The time read is the slow's.
    Piece::Fix(Fix::Lasts("R", KnockBack, Said(0))),
    // He throws whoever is around him, wherever he points.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Area)),
    Piece::Goes(Goes::Aimed("R", false)),
    Piece::Fix(Fix::Reaches("R", Of("R", "RAoESize"))),
    // He chooses where they are thrown.
    Piece::Fix(Fix::HitNeeds("R", "WallDamage", ChosenWall)),
    Piece::Fix(Fix::ControlNeeds("R", Stun, ChosenWall)),
];
