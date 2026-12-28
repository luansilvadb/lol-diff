use gamedata::kit::HitKind::True;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::{Attack, Hit, Takedown};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{restore, Fix, Num, Piece, Restore, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Stored {
        counted: &[Attack, Hit(Q), Hit(R)],
        release: None,
        max: Some(Of("P", "MaxStacks")),
        seconds: Some(Of("P", "BleedDuration")),
        while_held: &[Take("P", "BleedDamagePerStack")],
        first: &[],
        each: &[],
        at_max: Some("P"),
    },
    // Blade or handle, never both.
    Piece::Fix(Fix::When("Q", "HandleDamage", IfCondition)),
    // The most it heals, off three enemies.
    Piece::Fix(Fix::Drop("Q", "MissingHealPercent")),
    Piece::Fix(Fix::AddPerStack("R", True, "Damage", Some("RDamagePercentPerHemoStack"))),
    Piece::Fix(Fix::NoCast(&["W"])),
    // Whom it kills it may be cast after once more: for a while at first, and with its whole cooldown
    // back at rank 3.
    Piece::Fix(Fix::Renewed("R", Takedown)),
    Piece::Fix(Fix::OwnBlow("R")),
    Piece::Fix(Fix::OwnBlow("W")),
    // He spins the axe before it cuts, and does not attack meanwhile.
    Piece::Fix(Fix::CastTime("Q", Hundredths(75))),
    // The blade cuts farther than the handle: the record holds the inner circle.
    Piece::Fix(Fix::Reaches("Q", Of("Q", "460"))),
    // So much for each enemy the blade cuts.
    Piece::OnCooldown { counted: &[Hit(Q)], cooldown: Said(0), hits: &[Take("Q", "MissingHealthHeal")] },
    // A kill with the crippling strike gives its cost back.
    Piece::Restores(Restore { amount: None, of_cost: Some((W, Said(1))), ..restore(W, &[Takedown], "") }),
];
