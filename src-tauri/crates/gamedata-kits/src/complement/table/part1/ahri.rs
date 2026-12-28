use gamedata::kit::Target;
use gamedata::kit::Trigger::Takedown;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Three flames: the first in full, the other two weaker.
    Piece::Fix(Fix::Count("W", "MultiFireDamage", Said(2))),
    Piece::Fix(Fix::CastTime("W", Said(0))),
    // One bolt a cast: counted and not multiplied in, so that what one blow deals stays known.
    Piece::Fix(Fix::Count("R", "RCalculatedDamage", Of("R", "RMaxCasts"))),
    Piece::Fix(Fix::Explained("R", "mechanic")),
    // For each champion she helps take down.
    Piece::Fix(Fix::When("P", "ChampionHeal", Always)),
    Piece::OnCooldown { counted: &[Takedown], cooldown: Said(0), hits: &[Take("P", "ChampionHeal")] },
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // The flames look for whoever is near, all of them for one who is alone.
    Piece::Fix(Fix::LandsOn(&["W"], Target::Single)),
];
