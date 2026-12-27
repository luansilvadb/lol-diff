use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The flurry's damage is the attack's own.
    Piece::Fix(Fix::ReplacesAttack("Q", "EmpoweredDamage")),
    // The flurry is every attack while Ranger's Focus lasts.
    Piece::Fix(Fix::When("Q", "EmpoweredDamage", Always)),
    // The damage of her plain attacks, which the tooltip leaves without a type.
    Piece::Fix(Fix::AttackShare("P", "DamageBonus")),
    // Champions hit by the volley take the slow of a critical strike.
    Piece::Fix(Fix::AddControl("W", Slow, Of("P", "SlowDuration"))),
    Piece::Fix(Fix::Strength("W", Slow, "spell.AshePassive:EmpoweredSlowAmount")),
    Piece::Fix(Fix::CastTime("Q", Said(0))),
    Piece::Charged {
        slot: Q,
        counted: &[Attack],
        count: Of("Q", "MaxStacks"),
        seconds: Some(Of("Q", "StackDuration")),
    },
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    // The arrow shatters around whom it hits, and the frost is that of her attacks.
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("R", "RMainDamage")],
        only: &[],
        controls: &[("P", Slow)],
    },
    Piece::Fix(Fix::ControlNeeds("R", Stun, Far)),
];
