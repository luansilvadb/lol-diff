use gamedata::kit::BoostStat::{Armor, AttackDamage, HealingReceived, MagicResist};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::Q;

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // What died, not Trundle, sets how much he heals.
    Piece::Fix(Fix::OfTarget("P", "RegenPercent")),
    Piece::Fix(Fix::Lasts("Q", Slow, Of("Q", "SlowDuration"))),
    Piece::Weaken {
        slot: Q,
        seconds: Of("Q", "SapDebuffDuration"),
        takes: &[Gain { at: "Q", stat: AttackDamage, value: "SappedAD*-1", less: None }],
    },
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: HealingReceived, value: "HealingBonus*100", less: None },
        Some(Of("W", "Duration")),
    )),
    Piece::Fix(Fix::Drain("R", "TotalPercentHPDamage")),
    // The theft outlasts the drain.
    Piece::Fix(Fix::BoostLasts("R", Armor, Of("R", "ShredDuration"))),
    Piece::Fix(Fix::BoostLasts("R", MagicResist, Of("R", "ShredDuration"))),
    Piece::Fix(Fix::ShredLasts("R", Of("R", "ShredDuration"))),
];
