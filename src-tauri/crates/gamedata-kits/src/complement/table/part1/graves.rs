use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::LeapTo;
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::StateKind::AttackReset;
use gamedata::kit::Trigger::{AbilityHit, Attack, Cast};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Said, Width};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "MultiBulletDamage", Said(3))),
    // Six pellets at half the critical bonus come to what a plain critical strike adds.
    Piece::Fix(Fix::Crit("P", "SingleBulletDamage")),
    Piece::Fix(Fix::Crit("P", "MultiBulletDamage")),
    Piece::AttackIs { hits: &[Take("P", "SingleBulletDamage"), Take("P", "MultiBulletDamage")] },
    // The files do not time the reload: two seconds without attack speed, down to a little over one.
    Piece::Magazine { shots: Said(2), reload: Some(Said(2)), last: &[] },
    // Not on champions.
    Piece::Fix(Fix::DropControl("P", KnockBack)),
    // Two stacks for a dash towards a champion; every hit keeps them.
    Piece::Stacking {
        counted: &[Cast(E), Cast(E)],
        max: Of("E", "MaxStacks"),
        seconds: Of("E", "BuffDuration"),
        boosts_of: Some("E"),
        gains: &[],
    },
    Piece::Extends { slot: E, on: &[Attack, AbilityHit], seconds: ("E", "BuffDuration") },
    // For each of the four pellets.
    Piece::Fix(Fix::Refund {
        at: "E",
        on: Attack,
        what: gamedata::kit::Refunded::Itself,
        seconds: Some("CooldownPerHit*4"),
        share: None,
    }),
    Piece::Fix(Fix::State("E", AttackReset, None)),
    Piece::Fix(Fix::NoCast(&["E"])),
    Piece::Fix(Fix::When("R", "FalloffDamage", IfCondition)),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Of("R", "RKnockbackDistance")), blink: false }),
    // Two stacks towards an enemy, but it goes wherever he points it.
    Piece::Goes(Goes::Leap("E", LeapTo::Free)),
    // The recoil.
    Piece::Goes(Goes::Leap("R", LeapTo::Away)),
    // The powder goes off a while later, as the tooltip writes in words, sooner only at a wall.
    Piece::Later {
        slot: Q,
        seconds: Said(2),
        within: Some(Width("GravesQReturn")),
        hits: &[Take("Q", "TotalDetonationDamage")],
        controls: &[],
    },
];
