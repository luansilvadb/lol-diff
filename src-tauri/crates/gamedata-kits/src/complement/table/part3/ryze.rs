use gamedata::kit::ControlKind::Root;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{spreads, Fix, Num, Piece, Take};

use Num::{Of, Said};

/// The orb's own damage once more, for the share the ultimate gives.
const FLUX: &str = "QDamageCalc+0";

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Renewed("Q", Cast(W))),
    Piece::Fix(Fix::Renewed("Q", Cast(E))),
    // Flux: the orb leaves it, and the blast or the prison spends it.
    Piece::Fix(Fix::Add("Q", Magic, FLUX, Always)),
    Piece::Fix(Fix::TimesByUltimate { at: "Q", value: FLUX, share: "OverloadDamageBonus" }),
    Piece::Primed {
        counted: &[Hit(E)],
        needs: Said(1),
        seconds: Some(Of("E", "DebuffDuration")),
        on: &[Hit(Q)],
        hits: &[Take("Q", FLUX)],
        controls: &[],
    },
    Piece::Primed {
        counted: &[Hit(E)],
        needs: Said(1),
        seconds: Some(Of("E", "DebuffDuration")),
        on: &[Hit(W)],
        hits: &[],
        controls: &[("W", Root)],
    },
    // He stands by the portal until it closes.
    Piece::Fix(Fix::CastTime("R", Of("R", "ChargeTimeTooltip"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // The flux of the blast is on those around as well, and the orb that comes next jumps to all of them.
    spreads(&[Hit(E)], Target::Area, &[Take("Q", "QDamageCalc"), Take("Q", FLUX)]),
];
