use gamedata::kit::Refunded;
use gamedata::kit::Slot::{P, R};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The passive's second shot is what gives the dash back, not the dash.
    Piece::Fix(Fix::Refund {
        at: "E",
        on: Hit(P),
        what: Refunded::Itself,
        seconds: Some("CDRefundChampion"),
        share: None,
    }),
    Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "TotalDamage")] },
    // Vigilance needs an ally's heal or shield, or an enemy held near him.
    Piece::Fix(Fix::When("P", "PassiveTotalDamage", IfCondition)),
    Piece::Fix(Fix::Count("R", "DamagePerBullet", Said(1))),
    Piece::RapidFire {
        slot: R,
        per_second: Num::Ratio("R", "NumShots", "Duration"),
        seconds: Of("R", "Duration"),
        on_hit_share: None,
        replaces: true,
        total: Some(("R", "TotalNumShots")),
    },
];
