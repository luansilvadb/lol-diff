use gamedata::kit::ControlKind::{KnockUp, Pull, Root, Stun};
use gamedata::kit::HitKind::{Magic, Physical};
use gamedata::kit::Slot::{R, W};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::Always;
use gamedata::kit::{LeapTo, Target};

use super::super::super::piece::{spreads, Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The tooltip shows the attack's own damage with the bonus.
    Piece::Fix(Fix::Drop("P", "TotalDamageTooltip")),
    Piece::Fix(Fix::Add("P", Physical, "BonusDamage", Always)),
    Piece::Fix(Fix::DropControl("P", Root)),
    Piece::Fix(Fix::AddControl("P", Root, Said(1))),
    Piece::Fix(Fix::LastsBy("P", Root, "RootDuration")),
    Piece::Waits {
        counted: &[Attack],
        cooldown: ("P", "PerTargetCD"),
        hits: &[Take("P", "BonusDamage")],
        controls: &[("P", Root)],
    },
    // "Briefly", says the tooltip: about a second.
    Piece::Fix(Fix::DropControl("Q", Stun)),
    Piece::Fix(Fix::AddControl("Q", Stun, Said(1))),
    // The two meet halfway.
    Piece::Fix(Fix::Dash { at: "Q", distance: Some(Of("Q", "1150*0.5")), blink: false }),
    Piece::Goes(Goes::Leap("Q", LeapTo::Enemy)),
    Piece::Fix(Fix::AddControl("Q", Pull, Said(0))),
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::During {
        slot: W,
        seconds: Some(Of("W", "ShieldDuration")),
        on: &[Attack],
        hits: &[Take("W", "DotDamageCalc")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    // Three rings, one farther than the other: nobody stands in more than two.
    Piece::Fix(Fix::Count("E", "DamageCalc", Said(1))),
    Piece::Fix(Fix::AddWeaker { at: "E", kind: Magic, value: "DamageCalc", share: "MultiHitReduction", count: 1 }),
    Piece::Fix(Fix::Lasts("R", KnockUp, Said(1))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // His attacks burst around the target.
    Piece::Fix(Fix::PerAttack("W", "DotDamageCalc")),
    spreads(&[Hit(W)], Target::Area, &[Take("W", "DotDamageCalc")]),
    // The charge throws up whoever it passes under.
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Line,
        from: None,
        also: &[],
        only: &[Take("R", "SecondaryTargetDamage")],
        controls: &[("R", KnockUp), ("R", Stun)],
    },
];
