use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // By taking over a dead enemy, and while he is one.
    Piece::Fix(Fix::When("P", "PercentHealthHeal", IfCondition)),
    Piece::Fix(Fix::ConditionalBoost("P", MoveSpeed)),
    Piece::Mark {
        applied: &[Hit(Q), Hit(W)],
        spent: &[Attack],
        seconds: Some(Of("Q", "MarkDuration")),
        hits: &[Take("Q", "SecondAttackDamage"), Take("Q", "HealModVsChamps")],
    },
    // The words speak of the mist of another key, whose camouflage ends as he attacks.
    Piece::Fix(Fix::DropState("W", Invisible)),
    Piece::Fix(Fix::DropState("E", Invisible)),
    Piece::Fix(Fix::ConditionalBoost("E", MoveSpeed)),
];
