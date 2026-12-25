use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::{AbilityHit, Hit};

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Beyond, Of, Said};

pub const PIECES: &[Piece] = &[
    // A chunk for each ability that lands, and for each of the four bounces.
    every_nth(&[AbilityHit, Hit(R), Hit(R), Hit(R)], Said(1), &[Take("P", "HealPercent")]),
    Piece::Fix(Fix::Refund {
        at: "W",
        on: AbilityHit,
        what: Refunded::Itself,
        seconds: Some("RefundOnBlobPickup"),
        share: None,
    }),
    // Against one enemy the second arm strikes them again; only two different ones collide.
    Piece::Fix(Fix::Single("Q", "TotalDamage")),
    Piece::Fix(Fix::AgainByAttack("Q", "TotalDamage")),
    Piece::Fix(Fix::DropControl("Q", KnockUp)),
    Piece::Fix(Fix::Lasts("E", KnockUp, Of("E", "MinimumStun"))),
    Piece::Fix(Fix::UpTo("E", KnockUp, Of("E", "MaxStun"))),
    Piece::Fix(Fix::Count("R", "DamagePerSubsequentBounce", Beyond("R", "Bounces"))),
    Piece::Fix(Fix::BoostLasts("R", MoveSpeed, Of("R", "DurationTooltip"))),
];
