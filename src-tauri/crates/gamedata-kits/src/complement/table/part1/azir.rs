use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::Slot::W;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Percent, Said};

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
    // They push for a whole second, which no record says.
    Piece::Fix(Fix::Lasts("R", KnockBack, Said(1))),
    // The record shows only where the wall starts: it pushes to this far (wiki).
    Piece::Fix(Fix::Reaches("R", Num::Of("R", "400"))),
];
