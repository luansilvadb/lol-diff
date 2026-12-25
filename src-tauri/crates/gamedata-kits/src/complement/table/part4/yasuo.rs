use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

use Num::{Of, Past, Said};

pub const PIECES: &[Piece] = &[
    // Every third Steel Tempest is the whirlwind.
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(3), hits: &[], per_stack: &[], controls: &[("Q", KnockUp)] },
    // Critical chance past the cap becomes attack damage; not a bonus he starts with.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::When("E", "BonusDamagePerStack", IfCondition)),
    Piece::CritRule {
        chance: Some(Past("P", "CritChanceMultiplier")),
        damage: Some(Of("P", "CritDamageMod")),
        excess_to_attack_damage: Some(Of("P", "YasuoCritToAD*0.01")),
        excess_to_life_steal: None,
    },
];
