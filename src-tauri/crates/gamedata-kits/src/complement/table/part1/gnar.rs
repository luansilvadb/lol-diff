use gamedata::kit::BoostStat::{Armor, AttackDamage, Health, MagicResist};
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::Said;

// The bonuses of the big form, which he does not have all the time.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("P")),
    every_nth(&[Attack, Cast(Q)], Said(3), &[Take("W", "MiniTotalDamage")]),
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
];
