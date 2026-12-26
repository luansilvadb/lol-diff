use gamedata::kit::ControlKind::{KnockUp, Slow};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

/// Each throws its target up again. She rarely lives to make a fourth.
const fn wave(seconds: &'static str) -> Piece {
    Piece::Later {
        slot: R,
        seconds: Of("R", seconds),
        within: Some(Num::Reach("IvernRMissile")),
        hits: &[Take("R", "TotalShockwaveDamage")],
        controls: &[("R", KnockUp)],
    }
}

pub const PIECES: &[Piece] = &[
    // He fights out of the brush he grows; the allies in it deal theirs, not his.
    Piece::Fix(Fix::PerAttack("W", "TotalDamage")),
    Piece::Fix(Fix::When("W", "TotalAllyDamage", IfCondition)),
    // Daisy: her own attacks, about 1.09 a second, and the shockwave of every third, as often as it can come.
    Piece::Fix(Fix::Add("R", Physical, "TotalDaisyAD", Always)),
    Piece::Proxy {
        slot: R,
        max: Said(1),
        seconds: Some(Of("R", "DaisyDuration")),
        interval: Some(Hundredths(92)),
        hits: &[Take("R", "TotalDaisyAD")],
        replaces: false,
    },
    Piece::Fix(Fix::AddControl("R", KnockUp, Of("R", "ShockwaveCCDuration"))),
    Piece::Fix(Fix::AddControl("R", KnockUp, Of("R", "ShockwaveCCDuration"))),
    wave("ShockwaveCD"),
    wave("ShockwaveCD*2"),
    wave("ShockwaveCD*3"),
    // The shield bursts when it is over.
    Piece::Later {
        slot: E,
        seconds: Of("E", "ShieldDuration"),
        within: None,
        hits: &[Take("E", "TotalDamage")],
        controls: &[("E", Slow)],
    },
];
