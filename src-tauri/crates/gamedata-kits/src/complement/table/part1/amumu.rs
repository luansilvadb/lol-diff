use gamedata::kit::BoostStat::FlatPhysicalReduction;
use gamedata::kit::HitKind::{Magic, True};
use gamedata::kit::LeapTo;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece};

use Num::{Reach, Said};

pub const PIECES: &[Piece] = &[
    // Cursed enemies, as good as always in a fight, take that share of magic damage again.
    Piece::DealtAgain { of: Magic, share: ("P", "DamageAmp*100"), kind: True },
    Piece::Fix(Fix::Explained("P", "True DamageAmp")),
    Piece::Fix(Fix::Explained("P", "damage")),
    Piece::Fix(Fix::Dash { at: "Q", distance: None, blink: false }),
    Piece::Fix(Fix::CastTime("W", Said(0))),
    Piece::Fix(Fix::Boost(Gain { at: "E", stat: FlatPhysicalReduction, value: "DamageReduction", less: None }, None)),
    Piece::Fix(Fix::Dash { at: "Q", distance: Some(Reach("Q")), blink: false }),
    Piece::Goes(Goes::Leap("Q", LeapTo::Enemy)),
];
