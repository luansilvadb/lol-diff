use gamedata::kit::BoostStat::{AbilityPower, Armor, AttackDamage, AttackSpeed, Health, MagicResist, MoveSpeed};
use gamedata::kit::ControlKind::Pull;
use gamedata::kit::Slot::{R, W};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::BoostLasts("P", MoveSpeed, Of("P", "CombatTrackingDuration"))),
    // Alone, a target always takes the stronger one.
    Piece::Fix(Fix::When("Q", "QDamage", IfCondition)),
    Piece::Fix(Fix::When("Q", "EmpoweredDamageTooltip", Always)),
    Piece::Fix(Fix::NoCast(&["W"])),
    Piece::Banks {
        slot: W,
        dealt: ("W", "DamageConversion*100"),
        taken: ("W", "DamageTakenConversion*100"),
        least: ("W", "MinHealthTooltip"),
        most: ("W", "MaxHealthTooltip"),
        seconds: Of("W", "Duration"),
        healed: ("W", "HealingPercent*100"),
    },
    // The files give how far it pulls, not for how long.
    Piece::Fix(Fix::AddControl("E", Pull, Said(0))),
    // Everything core is stolen for as long as the duel in the Death Realm lasts.
    Piece::Steal {
        slot: R,
        stats: &[AbilityPower, AttackDamage, AttackSpeed, Armor, MagicResist, Health],
        share: Of("R", "StatStealPercentScalar*100"),
        seconds: Some(Of("R", "SpiritRealmDuration")),
    },
    // The two of them, where nobody else gets to.
    Piece::Isolates { slot: R, seconds: ("R", "SpiritRealmDuration") },
    // The bounds of what W keeps, not shields beside it.
    Piece::Fix(Fix::Drop("W", "MinHealthTooltip")),
    Piece::Fix(Fix::Drop("W", "MaxHealthTooltip")),
    // The claw closes this long after it shows.
    Piece::Fix(Fix::LandsAfter("E", Of("E", "DelayBeforeMovement"))),
];
