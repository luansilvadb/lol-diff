use gamedata::kit::BoostStat::{Armor, AttackDamage, HealingReceived, MagicResist};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Takedown;
use gamedata::kit::When::Always;

use super::super::super::piece::{CritPart, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // What died, not Trundle, sets how much he heals.
    Piece::Fix(Fix::OfTarget("P", "RegenPercent")),
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // Chomp changes the hit's damage, but its bonus is not multiplied by a critical strike.
    Piece::Fix(Fix::CritSplit("Q", "TotalDamage", CritPart::BaseAttack)),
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
    Piece::Fix(Fix::Over("R", "TotalPercentHPDamage", Of("R", "DurationOfDrainForTooltip"))),
    Piece::Fix(Fix::Drain("R", "TotalPercentHPDamage")),
    Piece::Fix(Fix::PartAtOnce("R", "TotalPercentHPDamage", Of("R", "PercentOfDamageAndShredUpfront"))),
    // The theft outlasts the drain.
    Piece::Fix(Fix::BoostLasts("R", Armor, Of("R", "ShredDuration"))),
    Piece::Fix(Fix::BoostLasts("R", MagicResist, Of("R", "ShredDuration"))),
    Piece::Fix(Fix::ShredLasts("R", Of("R", "ShredDuration"))),
    // Of all that dies near him, the champions are what a fight has.
    Piece::Fix(Fix::When("P", "RegenPercent", Always)),
    Piece::OnCooldown { counted: &[Takedown], cooldown: Said(0), hits: &[Take("P", "RegenPercent")] },
    Piece::Fix(Fix::Ground("E", Said(0))),
];
