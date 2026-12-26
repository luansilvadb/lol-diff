use gamedata::kit::BoostStat::Damage;
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::When::Always;
use gamedata::kit::{LeapTo, Target};

use super::super::super::piece::{every_nth, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // The slam of the tentacle that Q swings; W has the one standing near do the same.
    Piece::Fix(Fix::Explained("Q", "Physical")),
    Piece::Fix(Fix::Add("W", Physical, "spell.IllaoiQ:TentacleDamageTotal", Always)),
    // They grow by walls, and the slam is seen coming: one lands in about half of the uses.
    Piece::Fix(Fix::Scale("W", "TentacleDamageTotal", Hundredths(50))),
    Piece::Fix(Fix::Bounded { at: "W", value: "HealthPercentTotal", least: Some("WMinDamage"), most: None }),
    // It slams as her blow lands.
    Piece::Fix(Fix::NextAttack("W", "TentacleDamageTotal")),
    Piece::Fix(Fix::NoCast(&["W"])),
    // Every slam on a champion heals her.
    every_nth(&[Hit(Q), Hit(W)], Said(1), &[Take("P", "MissingHPPercentHeal")]),
    // The leap raises a tentacle more for each champion hit, which slams with every W, and W comes
    // back sooner. Whoever two slam at once takes half of the second, which is the script's.
    Piece::Fix(Fix::Scale("P", "TentacleDamageTotal", Hundredths(50))),
    Piece::During {
        slot: R,
        seconds: Some(Of("R", "Duration")),
        on: &[Cast(W)],
        hits: &[Take("P", "TentacleDamageTotal")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::CooldownDuring { slot: R, seconds: ("R", "Duration"), key: W, becomes: ("W", "CooldownDuringR") },
    // She does nothing else until the spirit is out: the cast, and the pull the files give no name.
    Piece::Fix(Fix::CastTime("E", Said(1))),
    // What hits the spirit counts again on its owner, in part. The spirit stands before her and the
    // owner where it was: attacks go to one or the other, and only the tentacles reach both.
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: Damage, value: "EchoPercent*0.005", less: None },
        Some(Of("E", "SpiritDuration")),
    )),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Reach("W")), blink: false }),
    Piece::Goes(Goes::Leap("W", LeapTo::Enemy)),
    Piece::Goes(Goes::Width("R", Of("R", "BuffRadius"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
];
