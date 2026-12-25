use gamedata::kit::Slot::W;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Percent};

pub const PIECES: &[Piece] = &[
    Piece::Summons {
        slot: W,
        max: Num::Charges("W"),
        seconds: Some(Of("W", "SoldierDuration")),
        interval: None,
        hits: &[Take("W", "TotalDamage")],
        replaces: true,
        further: Some(Percent("W", "SubsequentDamageMod")),
        on_hit_share: Some(Of("W", "OnHitMultiplier")),
    },
    // The soldiers charge, he stays.
    Piece::Fix(Fix::DropDash("R")),
    // The Sun Disc is a turret, not part of a fight between champions.
    Piece::Fix(Fix::Drop("P", "TowerDamage")),
    Piece::Fix(Fix::DropBoosts("P")),
];
