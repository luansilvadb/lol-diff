use gamedata::kit::Circumstance::Low;
use gamedata::kit::ControlKind::{Root, Silence};
use gamedata::kit::HitKind::{Heal, Magic};
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::When::{Always, AtBest};
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Width};

pub const PIECES: &[Piece] = &[
    // Under Rejuvenation, which a star that hits a champion leaves on her.
    Piece::Fix(Fix::Spares { at: "W", share: "PercentHealthCostRefund", after: Q, seconds: Of("Q", "HoTDuration") }),
    // Under it the Infusion passes it on to the ally (on the wiki). A choice: 6 casts in 10 find it up.
    Piece::Fix(Fix::Add("W", Heal, "spell.SorakaQ:TotalHoT", Always)),
    Piece::Fix(Fix::Over("W", "TotalHoT", Of("Q", "HoTDuration"))),
    Piece::Fix(Fix::Scale("W", "TotalHoT", Num::Hundredths(60))),
    Piece::Goes(Goes::To("W", "TotalHoT", Whom::OtherAlly)),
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
    Piece::Fix(Fix::HitNeeds("R", "AmpedHealing", Low)),
];
