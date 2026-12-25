use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::Trigger::AnyCast;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Said;

pub const PIECES: &[Piece] = &[
    // For two attacks, which come well within the three seconds the game gives them.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Rhythm {
        counted: &[AnyCast],
        per_attack: None,
        every: Said(1),
        wait: None,
        hits: &[],
        controls: &[],
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "PassiveAS", less: None }],
        lasts: Some(Said(3)),
    },
    Piece::Fix(Fix::GrowsTo { at: "Q", low: "RecastDamage", high: "EmpoweredDamage", target: true, full: Said(1) }),
    // He can cast it on himself.
    Piece::Fix(Fix::When("W", "ShieldAmount", Always)),
    Piece::Fix(Fix::NoOnHit("E", "InitialDamage")),
    Piece::Fix(Fix::Lasts("R", KnockBack, Said(1))),
];
