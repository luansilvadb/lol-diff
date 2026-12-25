use gamedata::kit::ControlKind::Stun;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // It gives mana, and its cooldown sets nothing else.
    Piece::Fix(Fix::Explained("P", "refund ")),
    Piece::Fix(Fix::Lasts("E", Stun, Of("E", "MinStunDuration"))),
    Piece::Fix(Fix::UpTo("E", Stun, Of("E", "MaxStunDuration"))),
    Piece::Fix(Fix::Times("R", "TooltipTotalDamage", "NumberOfShots")),
    // Each shot that lands makes the ones after it stronger.
    Piece::Fix(Fix::OncePerEarlier { at: "R", value: "RampDamageCalc", shots: "NumberOfShots" }),
    Piece::Fix(Fix::LandsAfter("W", Of("W", "DamageDelay"))),
    // Each shot falls from above, however far.
    Piece::Fix(Fix::Flight("R", "XerathLocusPulse")),
];
