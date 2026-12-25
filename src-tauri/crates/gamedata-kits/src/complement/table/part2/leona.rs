use gamedata::kit::BoostStat::{Armor, FlatReduction, MagicResist};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::LeapTo;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece};

use Num::{Hundredths, Multiple, Of, Reach};

pub const PIECES: &[Piece] = &[
    // Only the damage of an ally sets it off.
    Piece::Fix(Fix::Explained("P", "trigger")),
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
];
