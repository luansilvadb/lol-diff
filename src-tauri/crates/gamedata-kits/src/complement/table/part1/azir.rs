use gamedata::kit::Slot::W;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Proxy {
        slot: W,
        max: Num::Charges("W"),
        seconds: Some(Of("W", "SoldierDuration")),
        interval: None,
        hits: &[Take("W", "TotalDamage")],
        replaces: true,
    },
    // The Sun Disc is a turret, not part of a fight between champions.
    Piece::Fix(Fix::Drop("P", "TowerDamage")),
    Piece::Fix(Fix::DropBoosts("P")),
];
