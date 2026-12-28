use gamedata::kit::Circumstance::Combo;
use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, P, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Hit, Takedown};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{every_nth, restore, spreads, Fix, Num, Piece, Take};

use Num::{Hundredths, Said};

pub const PIECES: &[Piece] = &[
    // The times and the counts are the tooltip's words.
    Piece::Stored {
        // The ultimate lands three times.
        counted: &[AbilityHit, Hit(R), Hit(R)],
        release: None,
        max: Some(Said(3)),
        seconds: Some(Said(4)),
        while_held: &[Take("P", "PercentHealthDamage")],
        first: &[],
        each: &[],
        at_max: None,
    },
    every_nth(&[AbilityHit, Hit(R), Hit(R)], Said(3), &[Take("P", "ExplosionDamage")]),
    // Whoever dies ablaze gives mana back.
    Piece::Restores(restore(P, &[Takedown], "ManaRestore")),
    // Only on a target already ablaze.
    Piece::Primed {
        counted: &[Hit(W), Hit(E), Hit(R)],
        needs: Said(1),
        seconds: Some(Said(4)),
        on: &[Hit(Q)],
        hits: &[],
        controls: &[("Q", Stun)],
    },
    // The pillar hurts who is already ablaze more.
    Piece::Fix(Fix::Add("W", Magic, "PDamageBonus*TotalDamage", IfCondition)),
    Piece::Primed {
        counted: &[Hit(Q), Hit(E), Hit(R)],
        needs: Said(1),
        seconds: Some(Said(4)),
        on: &[Hit(W)],
        hits: &[Take("W", "PDamageBonus")],
        controls: &[],
    },
    // Of the first throw and five bounces at most, a lone target takes every other one.
    Piece::Fix(Fix::Count("R", "TotalDamage", Said(3))),
    // The pillar rises a moment after the ground glows, in no file.
    Piece::Fix(Fix::LandsAfter("W", Hundredths(63))),
    // From one who burns, as whoever fights him does, it jumps to those around.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Area)),
    // The blaze goes off around whoever it filled up on, not only on them.
    Piece::Spreads {
        on: &[AbilityHit, Hit(R), Hit(R)],
        every: Said(3),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("P", "ExplosionDamage")],
        only: &[],
        controls: &[],
    },
    // With somebody beside the target, the bounces that would be lost on Brand go to them.
    spreads(&[Hit(R)], Target::Cone, &[Take("R", "TotalDamage")]),
    // Only on whoever burns already.
    Piece::Fix(Fix::ControlNeeds("R", Slow, Combo)),
];
