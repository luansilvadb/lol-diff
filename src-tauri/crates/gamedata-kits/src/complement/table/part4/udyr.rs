use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Empowers("P", Said(2), Some(Of("P", "AttackSpeedDuration")))),
    // The lightning strikes with each of the two attacks of an awakened claw, and he awakens one
    // stance at a time.
    Piece::Fix(Fix::Count("Q", "EmpoweredLightningBonusMax", Said(2))),
    Piece::Waits {
        counted: &[Cast(Q)],
        cooldown: ("P", "UltCD"),
        hits: &[Take("Q", "EmpoweredLightningBonusMax")],
        controls: &[],
    },
    // What the other stances only do awakened.
    Piece::Fix(Fix::When("W", "RecastShield", IfCondition)),
    Piece::Fix(Fix::When("W", "RecastHeal", IfCondition)),
    Piece::Fix(Fix::When("W", "LifeOnHitAwakened", IfCondition)),
    Piece::Fix(Fix::When("R", "PercentHPBlast", IfCondition)),
    // For as long as the storm is on them.
    Piece::Fix(Fix::Lasts("R", Slow, Of("R", "BuffDuration"))),
    // The longer reach of an attack.
    Piece::Fix(Fix::DropDash("E")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q", "W", "E"])),
];
