use gamedata::kit::Circumstance::Behind;
use gamedata::kit::ControlKind::{Ground, Slow, Stun};
use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::Takedown;

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Restore};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // For as long as the enemy stands in the clouds.
    Piece::Fix(Fix::Lasts("W", Ground, Of("W", "CloudDuration"))),
    Piece::Fix(Fix::Lasts("W", Slow, Of("W", "CloudDuration"))),
    Piece::Fix(Fix::Every("W", "DamagePerSecond", Said(1), Some(Of("W", "CloudDuration")))),
    // Stunned facing her, slowed facing away.
    Piece::Fix(Fix::Conditional("R", Slow)),
    Piece::Fix(Fix::DefaultCast(&["R"])),
    // The poison comes up a moment later, in no file.
    Piece::Fix(Fix::LandsAfter("Q", Hundredths(40))),
    Piece::Fix(Fix::Ground("W", Of("W", "PoisonDuration"))),
    // Both of hers poison, and so may a friend: the fang bites harder for either.
    Piece::Goes(Goes::Shared("Q", "Poisoned")),
    Piece::Goes(Goes::Shared("W", "Poisoned")),
    Piece::Fix(Fix::OnlyWith("E", "BonusPoisonedDamage", "Poisoned")),
    // Wider than its mark on the ground, in no file.
    Piece::Goes(Goes::Width("Q", Of("Q", "200"))),
    Piece::Fix(Fix::ControlLacks("R", Stun, Behind)),
    Piece::Fix(Fix::ControlNeeds("R", Slow, Behind)),
    // A kill with the fang gives its cost back.
    Piece::Fix(Fix::OwnBlow("E")),
    Piece::Restores(Restore { amount: None, of_cost: Some((E, Said(1))), ..restore(E, &[Takedown], "") }),
];
