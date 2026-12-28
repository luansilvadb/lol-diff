use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::{KnockBack, KnockUp};
use gamedata::kit::Slot::{P, R};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AnyCast, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{restore, Fix, Gain, Num, Piece, Restore, Take};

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
    // Whoever the one he kicks flies into.
    Piece::Fix(Fix::AddControl("R", KnockUp, Said(1))),
    Piece::Fix(Fix::Conditional("R", KnockUp)),
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Line,
        from: None,
        also: &[Take("R", "Damage")],
        only: &[],
        controls: &[("R", KnockUp)],
    },
    // Both attacks after each ability give energy back, the first twice as much.
    Piece::Restores(Restore { woven: true, ..restore(P, &[AnyCast], "TTFirstHitEnergy+EnergyReturn") }),
];
