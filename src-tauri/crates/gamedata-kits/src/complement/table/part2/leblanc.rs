use gamedata::kit::ControlKind::Root;

use super::super::super::piece::{Fix, Piece, Take};

pub const PIECES: &[Piece] = &[
    // The mimic deals one of these, after which ability she cast last.
    Piece::Fix(Fix::Give(Take("R", "RQ1Damage"), "LeblancRQ")),
    Piece::Fix(Fix::Give(Take("R", "RQ2Damage"), "LeblancRQ")),
    Piece::Fix(Fix::Give(Take("R", "RWDamage"), "LeblancRW")),
    Piece::Fix(Fix::Give(Take("R", "RE1Damage"), "LeblancRE")),
    Piece::Fix(Fix::Give(Take("R", "RE2Damage"), "LeblancRE")),
    Piece::Fix(Fix::DropControl("R", Root)),
];
