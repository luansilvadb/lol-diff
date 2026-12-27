use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::R;
use gamedata::kit::Stat::Health;
use gamedata::kit::Trigger::{AbilityHit, Hit};

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Beyond, Of, Said};

pub const PIECES: &[Piece] = &[
    // A chunk for each ability that lands, and for each of the four bounces.
    every_nth(&[AbilityHit, Hit(R), Hit(R), Hit(R)], Said(1), &[Take("P", "HealPercent")]),
    // Killed, he splits in four that crawl together again in 8 to 4 seconds. He comes back with 10% of
    // his health for one of them and 50% for all: 30% with half of them alive.
    Piece::Fix(Fix::AddShareOf { at: "P", kind: Heal, value: "30", of: Health, target: false }),
    Piece::Revive { cooldown: Some(("P", "ReviveCooldown")), health: ("P", "30"), seconds: Some(Said(6)) },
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
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // The record holds the shortest leap.
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "MaxRange")), blink: false }),
    Piece::Fix(Fix::Reaches("E", Of("E", "MaxRange"))),
    // That is the leap held to its most already: the record's growing range is a rank ahead.
    Piece::Fix(Fix::ChargesTo("E", Of("E", "MaxRange"))),
];
