use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::AddOnCrit { at: "P", kind: Magic, share: "Calc_Damage_Amp" }),
    Piece::Fix(Fix::PerAttack("Q", "Calc_Passive_Damage")),
    // An attack on a champion gives two of the stacks it costs.
    Piece::Charged {
        slot: Q,
        counted: &[Attack, Attack],
        count: Of("Q", "Resource_Max"),
        seconds: Some(Of("Q", "Resource_Duration")),
    },
    Piece::During {
        slot: Q,
        seconds: Some(Of("Q", "Buff_Duration")),
        on: &[Attack],
        hits: &[Take("Q", "Calc_Damage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::CertainBoost("Q", AttackSpeed)),
    Piece::Fix(Fix::Every("W", "Calc_Damage_Per_Second", Said(1), Some(Of("W", "Linger_Duration")))),
    // In place of the bead during the ultimate, whose rank sets it; so is the dash.
    Piece::Fix(Fix::ByUltimate { at: "W", hit: "Calc_RW_Damage", value: "Calc_RW_Damage" }),
    Piece::Fix(Fix::When("W", "Calc_RW_Damage", IfCondition)),
    Piece::Fix(Fix::DropDash("E")),
];
