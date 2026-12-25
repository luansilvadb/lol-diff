use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Hit, Takedown};
use gamedata::kit::When::Always;
use gamedata::kit::{LeapTo, Whom};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // A larger part of the same goes to those beside him.
    Piece::Fix(Fix::When("P", "AllyHeal", Always)),
    Piece::Goes(Goes::To("P", "BaseHeal", Whom::Caster)),
    Piece::Goes(Goes::To("P", "AllyHeal", Whom::OtherAllies)),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Reach("W")), blink: false }),
    Piece::Goes(Goes::Leap("W", LeapTo::Enemy)),
    // The passive counts the controls of his abilities, it has none.
    Piece::Fix(Fix::DropControl("P", Stun)),
    Piece::Fix(Fix::DropControl("P", KnockUp)),
    Piece::Rhythm {
        counted: &[Hit(Q), Hit(W), Hit(gamedata::kit::Slot::E), Takedown],
        per_attack: None,
        every: Of("P", "PassiveMaxStacks"),
        wait: None,
        hits: &[Take("P", "BaseHeal"), Take("P", "AllyHeal")],
        controls: &[],
        gains: &[],
        lasts: None,
    },
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::Fix(Fix::AddControl("E", Stun, Of("E", "StunDuration"))),
    Piece::Fix(Fix::CastTime("E", Said(0))),
    Piece::Cleanse { slot: R, only_slows: false },
    // Five tramples, one each half a second, before an attack can stun.
    Piece::Later {
        slot: E,
        seconds: Of("E", "FullChargeDuration*0.5"),
        within: Some(Reach("E")),
        hits: &[Take("E", "AttackBonusDamage")],
        controls: &[("E", Stun)],
    },
];
