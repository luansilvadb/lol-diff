use gamedata::kit::Slot::{P, R};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::IfCondition;
use gamedata::kit::{Refunded, Target};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Each of the two shots of the passive gives the dash that much back, not the dash itself.
    Piece::Fix(Fix::Refund {
        at: "E",
        on: Hit(P),
        what: Refunded::Itself,
        seconds: Some("CDRefundChampion*2"),
        share: None,
    }),
    // The second shot is an attack of its own but for its damage.
    Piece::Fix(Fix::Crit("P", "TotalDamage")),
    Piece::Fix(Fix::OnHit("P", "TotalDamage")),
    Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "TotalDamage")] },
    // Vigilance needs an ally's heal or shield, or an enemy held near him.
    Piece::Fix(Fix::When("P", "PassiveTotalDamage", IfCondition)),
    Piece::Fix(Fix::Count("R", "DamagePerBullet", Said(1))),
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    Piece::RapidFire {
        slot: R,
        per_second: Num::Ratio("R", "NumShots", "Duration"),
        seconds: Of("R", "Duration"),
        on_hit_share: None,
        replaces: true,
        total: Some(("R", "TotalNumShots")),
    },
    // It is aimed at one, and pierces whoever stands behind.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Line)),
];
