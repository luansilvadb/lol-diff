use gamedata::kit::Slot::E;
use gamedata::kit::Target;
use gamedata::kit::Trigger::Takedown;

use super::super::super::piece::{restore, Fix, Goes, Num, Piece};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // He goes on casting, for nothing, once he is dead.
    Piece::PastDeath {
        seconds: Of("P", "PassiveDuration"),
        casts: true,
        attacks: false,
        hits: &[],
        attack_speed: None,
    },
    Piece::Fix(Fix::NoCast(&["E"])),
    // Channeled for three seconds, in words, before it lands.
    Piece::Fix(Fix::CastTime("R", Said(3))),
    Piece::Fix(Fix::Channeled("R")),
    // Across the way, which is what has to be walked around.
    Piece::Goes(Goes::Width("W", Of("W", "TT_WallWidth"))),
    // The blast comes half a second after the mark on the ground, in no file.
    Piece::Fix(Fix::LandsAfter("Q", Hundredths(50))),
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Area)),
    // An enemy slain while Defile is on restores mana.
    Piece::Restores(restore(E, &[Takedown], "ManaRestoreOnKill")),
];
