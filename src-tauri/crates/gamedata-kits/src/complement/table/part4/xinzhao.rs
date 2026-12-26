use gamedata::kit::BoostStat::{AttackSpeed, DamageReduction};
use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::LeapTo;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{every_nth, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The slash and the thrust count one each.
    every_nth(&[Attack, Hit(W), Hit(W)], Said(3), &[Take("P", "TotalDamage"), Take("P", "TotalHealing")]),
    // A second for each of the three attacks.
    Piece::Fix(Fix::GivenBack("W", Hit(Q), Said(3))),
    Piece::Fix(Fix::GivenBack("E", Hit(Q), Said(3))),
    Piece::Fix(Fix::GivenBack("R", Hit(Q), Said(3))),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: AttackSpeed, value: "ASMod*100", less: None },
        Some(Of("E", "ASDuration")),
    )),
    Piece::Fix(Fix::Dash { at: "E", distance: None, blink: false }),
    // Nothing hurts him from more than 450 away while it lasts: none of a duel, about half of what a
    // team deals. A third of the damage, on average.
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: DamageReduction, value: "33", less: None },
        Some(Of("R", "MissileDefenseBaseDuration")),
    )),
    // Everyone but the one he challenged; the game does not time it.
    Piece::Fix(Fix::Lasts("R", KnockBack, Hundredths(75))),
    Piece::Fix(Fix::Conditional("R", KnockBack)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q"])),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Num::Reach("E")), blink: false }),
    Piece::Goes(Goes::Leap("E", LeapTo::Enemy)),
];
