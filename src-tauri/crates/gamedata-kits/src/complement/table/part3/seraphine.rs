use gamedata::kit::Circumstance::Combo;
use gamedata::kit::ControlKind::{Root, Stun};
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::Cast;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Rest, Said};

pub const PIECES: &[Piece] = &[
    // Two basic abilities, and the next one is cast twice.
    Piece::Empower { counted: &[Cast(Q), Cast(W), Cast(E)], every: Said(2) },
    Piece::Fix(Fix::Explained("P", "mechanic")),
    // A note for each cast, thrown with the next attack.
    Piece::AfterCast { seconds: Some(Of("P", "NoteDuration")), hits: &[Take("P", "AutoDamage")] },
    Piece::Fix(Fix::GrowsTo {
        at: "Q",
        low: "ExplosionDamage",
        high: "TotalEmpoweredDamage",
        target: true,
        full: Rest("Q", "ExecuteThreshold"),
    }),
    Piece::Fix(Fix::CastTwice("Q")),
    Piece::Fix(Fix::CastTwice("W")),
    Piece::Fix(Fix::CastTwice("E")),
    // Slowed already, they are rooted; held already, stunned.
    Piece::Fix(Fix::AddControl("E", Root, Said(1))),
    Piece::Fix(Fix::LastsBy("E", Root, "SlowDuration")),
    Piece::Fix(Fix::Conditional("E", Root)),
    Piece::Fix(Fix::LastsBy("E", Stun, "SlowDuration")),
    Piece::Fix(Fix::Conditional("E", Stun)),
    Piece::Fix(Fix::CastTime("Q", Num::Cast("SeraphineQCast"))),
    Piece::Fix(Fix::CastTime("W", Num::Cast("SeraphineWCast"))),
    Piece::Fix(Fix::CastTime("E", Num::Cast("SeraphineECast"))),
    // It goes straight on, and farther with each champion it meets.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Line)),
    Piece::Fix(Fix::Reaches("R", Of("R", "RRange"))),
    Piece::Goes(Goes::Width("R", Of("R", "320"))),
    Piece::Fix(Fix::ControlNeeds("E", Root, Combo)),
];
