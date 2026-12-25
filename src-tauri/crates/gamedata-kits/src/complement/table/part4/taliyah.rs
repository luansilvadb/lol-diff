use gamedata::kit::ControlKind::{KnockUp, Slow, Stun};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Five rocks, the ones after the first weaker, or one boulder on ground already worked.
    Piece::Fix(Fix::Drop("Q", "RockDamage")),
    Piece::Fix(Fix::Add("Q", Magic, "MaxDamageTooltip", Always)),
    Piece::Fix(Fix::When("Q", "BigRockDamage", IfCondition)),
    Piece::Fix(Fix::Conditional("Q", Slow)),
    // The stones go off under whoever is thrown over them.
    Piece::Fix(Fix::Drop("E", "DetonationDamage")),
    Piece::Fix(Fix::Add("E", Magic, "MaxDetonationDamageTooltip", IfCondition)),
    Piece::Primed {
        counted: &[Cast(E)],
        needs: Said(1),
        seconds: Some(Of("E", "MineLifetime")),
        on: &[Hit(W)],
        hits: &[Take("E", "MaxDetonationDamageTooltip")],
        controls: &[("E", Stun)],
    },
    // The throw takes a second, which the game does not write down.
    Piece::Fix(Fix::Lasts("W", KnockUp, Said(1))),
    Piece::Fix(Fix::Lasts("E", Slow, Of("E", "MineLifetime"))),
    // The knocking and the dashing are what sets the stones off, not what she does.
    Piece::Fix(Fix::DropControl("E", KnockUp)),
    Piece::Fix(Fix::DropDash("E")),
    Piece::Fix(Fix::LandsAfter("W", Of("W", "KnockupDelay"))),
];
