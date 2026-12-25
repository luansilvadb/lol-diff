use gamedata::kit::BoostStat::{Armor, AttackDamage, AttackRange, FlatMoveSpeed, Health, MagicResist, MoveSpeed};
use gamedata::kit::ControlKind::{KnockBack, Slow};
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The record is the big form's; the small one throws its boomerang from afar.
    Piece::Fix(Fix::Shoots(400)),
    // The bonuses of the big form, which he does not have all the time.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackRange, value: "TotalAttackRange", less: None })),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: FlatMoveSpeed, value: "TotalMS", less: None })),
    every_nth(&[Attack, Hit(Q), Hit(E)], Said(3), &[Take("W", "MiniTotalDamage")]),
    Piece::Fix(Fix::BoostByUltimate { at: "W", stat: MoveSpeed, value: "RHyperMovementSpeedPercent" }),
    // Rage fills from fighting; no key casts the change.
    Piece::Transform {
        slot: None,
        forms: &["BigQ", "BigW", "BigE"],
        seconds: Some(Said(15)),
        boosts_of: None,
        gains: &[
            Gain { at: "P", stat: Health, value: "TotalMegaGnarHealth", less: None },
            Gain { at: "P", stat: Armor, value: "TotalMegaGnarArmor", less: None },
            Gain { at: "P", stat: MagicResist, value: "TotalMegaGnarMR", less: None },
            Gain { at: "P", stat: AttackDamage, value: "TotalMegaGnarAD", less: None },
        ],
        attack_range: None,
    },
    Piece::NeedsForm { slot: R },
    // Picking the boulder up.
    Piece::Fix(Fix::RefundOfWhole { at: "GnarBigQ", on: Hit(Q), share: "MegaCDRefund*100" }),
    Piece::Fix(Fix::DefaultCast(&["GnarBigQ"])),
    Piece::Fix(Fix::Lasts("GnarBigE", Slow, Of("GnarE", "SlowDuration"))),
    Piece::Fix(Fix::NoCast(&["E", "GnarBigE"])),
    // The time read is the slow's.
    Piece::Fix(Fix::Lasts("R", KnockBack, Said(0))),
];
