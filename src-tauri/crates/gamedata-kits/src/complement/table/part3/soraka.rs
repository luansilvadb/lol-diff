use gamedata::kit::ControlKind::{Root, Silence};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::E;
use gamedata::kit::When::{Always, AtBest};
use gamedata::kit::{Resource, Whom};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Width};

pub const PIECES: &[Piece] = &[
    // The costs of the records are mana; the health she also gives is a share of hers.
    Piece::Fix(Fix::Pays("W", Resource::Mana)),
    Piece::Fix(Fix::Lasts("E", Silence, Of("E", "RootDelay"))),
    // It hits twice, and holds, only whoever is still in the field when it ends.
    Piece::Fix(Fix::Single("E", "TotalDamage")),
    Piece::Fix(Fix::When("E", "TotalDamage", Always)),
    Piece::Fix(Fix::Add("E", Magic, "TotalDamage+TotalDamage", AtBest)),
    Piece::Fix(Fix::Conditional("E", Root)),
    Piece::Goes(Goes::To("R", "AmpedHealing", Whom::Team)),
    // The ground erupts under whoever did not walk out of it.
    Piece::Later {
        slot: E,
        seconds: Of("E", "RootDelay"),
        within: Some(Width("E")),
        hits: &[Take("E", "TotalDamage+TotalDamage")],
        controls: &[("E", Root)],
    },
    Piece::Fix(Fix::OnlyMore { at: "E", of: "TotalDamage+TotalDamage", over: "TotalDamage" }),
];
