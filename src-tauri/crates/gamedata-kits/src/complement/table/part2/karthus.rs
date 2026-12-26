use gamedata::kit::Target;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Goes, Num, Piece};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // He goes on casting, for nothing, once he is dead.
    Piece::PastDeath { seconds: Of("P", "PassiveDuration"), casts: true, attacks: false, hits: &[] },
    // Twice as much on a target with no one beside it.
    Piece::Fix(Fix::When("Q", "QSingleTargetDamage", Always)),
    Piece::Fix(Fix::When("Q", "QDamage", IfCondition)),
    Piece::Fix(Fix::NoCast(&["E"])),
    // Channeled for three seconds, in words, before it lands.
    Piece::Fix(Fix::CastTime("R", Said(3))),
    // Across the way, which is what has to be walked around.
    Piece::Goes(Goes::Width("W", Of("W", "TT_WallWidth"))),
    // The blast comes half a second after the mark on the ground, in no file.
    Piece::Fix(Fix::LandsAfter("Q", Hundredths(50))),
    // Counted at its double, it is for one alone.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
];
