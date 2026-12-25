use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("W", "DamagePerShot", Said(1))),
    Piece::RapidFire {
        slot: W,
        per_second: Of("W", "WAttacksPerSecond"),
        seconds: Of("W", "Duration"),
        on_hit_share: Some(Of("W", "OnHitDamageReduction")),
        replaces: true,
        total: None,
    },
    Piece::OnCooldown { counted: &[Attack], cooldown: Of("P", "PerLegCD"), hits: &[Take("P", "ADDamage")] },
    Piece::Execute { slot: gamedata::kit::Slot::R, below: Of("R", "RHealthThreshold") },
];
