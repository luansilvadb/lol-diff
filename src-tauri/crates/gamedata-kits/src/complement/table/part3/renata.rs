use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::StateKind::Undying;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Her attack hurts more only when the target is not marked; an ally spends the mark.
    Piece::Fix(Fix::When("P", "PercentAmpCalc", IfCondition)),
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "PassiveDuration"),
        hits: &[Take("P", "PercentAmpCalcSelf")],
    },
    // Only whoever the target is thrown into.
    Piece::Fix(Fix::Conditional("Q", Stun)),
    // The death comes three seconds later, unless a takedown stops it.
    Piece::Fix(Fix::State("W", Undying, Some(Said(3)))),
    // The berserk enemy is the one that attacks faster.
    Piece::Fix(Fix::DropBoost("R", AttackSpeed)),
];
