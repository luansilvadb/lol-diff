use gamedata::kit::BoostStat::{Armor, FlatMoveSpeed, MagicResist};
use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::{Hundredths, Of};

pub const PIECES: &[Piece] = &[
    // The trail is a toggle: its records hold an animation.
    Piece::Fix(Fix::NoCast(&["Q", "R"])),
    Piece::Fix(Fix::AddControl("E", KnockBack, Hundredths(67))),
    // One figure for every stat, and as much health for each five seconds.
    Piece::Fix(Fix::Boost(Gain { at: "R", stat: Armor, value: "StatAmount", less: None }, Some(Of("R", "Duration")))),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: MagicResist, value: "StatAmount", less: None },
        Some(Of("R", "Duration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: FlatMoveSpeed, value: "StatAmount", less: None },
        Some(Of("R", "Duration")),
    )),
    Piece::Fix(Fix::Add("R", Heal, "StatAmount*5", Always)),
    Piece::Fix(Fix::Over("R", "StatAmount", Of("R", "Duration"))),
];
