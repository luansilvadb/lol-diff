use gamedata::kit::BoostStat::{Armor, FlatReduction, MagicResist};
use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::LeapTo;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::WithAlly;

use super::super::super::piece::{every_nth, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Multiple, Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // The damage of an ally sets it off, and one who fights beside her always gets to.
    Piece::Fix(Fix::Explained("P", "trigger")),
    Piece::Fix(Fix::When("P", "TotalDamage", WithAlly)),
    every_nth(&[Hit(Q), Hit(W), Hit(E), Hit(R)], Said(1), &[Take("P", "TotalDamage")]),
    // The shield bursts when its first three seconds are over, not as it goes up.
    Piece::Later {
        slot: W,
        seconds: Of("W", "ArmorMRDuration"),
        within: Some(Reach("W")),
        hits: &[Take("W", "TotalDamageTooltip")],
        controls: &[],
    },
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    // Points off each hit, never more than half of it.
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: FlatReduction, value: "FlatDamageReduction", less: None },
        Some(Of("W", "ArmorMRDuration")),
    )),
    // The blast that hits someone keeps them as long again.
    Piece::Fix(Fix::BoostLasts("W", Armor, Multiple("W", "ArmorMRDuration", 2))),
    Piece::Fix(Fix::BoostLasts("W", MagicResist, Multiple("W", "ArmorMRDuration", 2))),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    // The centre stuns instead.
    Piece::Fix(Fix::Conditional("R", Slow)),
    Piece::Goes(Goes::Leap("E", LeapTo::Enemy)),
    // The beam falls this long after the ground is marked, in no file.
    Piece::Fix(Fix::LandsAfter("R", Hundredths(63))),
    Piece::Fix(Fix::ControlNeeds("R", Stun, Spot)),
    Piece::Fix(Fix::ControlLacks("R", Slow, Spot)),
];
