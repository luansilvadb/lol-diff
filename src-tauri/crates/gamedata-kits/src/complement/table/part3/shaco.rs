use gamedata::kit::ControlKind::{Fear, Slow};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{R, W};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Only from behind, the poison's part included.
    Piece::Fix(Fix::When("P", "BasicAttackDamage", IfCondition)),
    Piece::Fix(Fix::Drop("P", "ShivDamageExecute")),
    Piece::Fix(Fix::Give(Take("P", "ShivDamage"), "E")),
    Piece::Fix(Fix::NoCast(&["Q"])),
    // The box shoots twice a second for five seconds, at one target or at all.
    Piece::Fix(Fix::When("W", "STDamage", Always)),
    Piece::Proxy {
        slot: W,
        max: Said(1),
        seconds: Some(Said(5)),
        interval: Some(Hundredths(50)),
        hits: &[Take("W", "STDamage")],
        replaces: false,
    },
    Piece::Fix(Fix::Certain("W", Fear)),
    // One slow: ready to throw it is his attacks', and thrown it lasts longer.
    Piece::Fix(Fix::DropControl("E", Slow)),
    Piece::Fix(Fix::AddSlow { at: "E", percent: "SlowAmount*-100", seconds: Of("E", "SlowDurationActive") }),
    // The clone attacks as he does, for part of the damage, and blows up when it dies.
    Piece::Fix(Fix::AddShareOfAttack("R", Physical, "CloneAADamagePercent*100")),
    Piece::Proxy {
        slot: R,
        max: Said(1),
        seconds: Some(Of("R", "CloneLifetime")),
        interval: None,
        hits: &[Take("R", "CloneAADamagePercent")],
        replaces: false,
    },
];
