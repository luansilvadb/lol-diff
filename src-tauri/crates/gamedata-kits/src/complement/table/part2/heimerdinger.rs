use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::StateKind::CcImmune;
use gamedata::kit::Target;
use gamedata::kit::Trigger::Hit;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{every_nth, Fix, Num, Piece, Take};

use Num::{Beyond, Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The turrets shoot by themselves; 1.75 shots a second in their own record.
    Piece::Fix(Fix::Add("Q", Magic, "Damage", Always)),
    Piece::Proxy {
        slot: Q,
        max: Of("Q", "MaxTurrets"),
        seconds: None,
        interval: Some(Hundredths(57)),
        hits: &[Take("Q", "Damage")],
        replaces: false,
    },
    // Five rockets on a champion, or the grenade, charge every turret near: each fires its beam.
    Piece::Fix(Fix::Add("Q", Magic, "DamageBeam", Always)),
    Piece::Fix(Fix::Count("Q", "DamageBeam", Of("Q", "MaxTurrets"))),
    every_nth(&[Hit(W), Hit(E)], Said(1), &[Take("Q", "DamageBeam")]),
    // The rockets come together where they are aimed: one whole, the others weaker.
    Piece::Fix(Fix::Add("W", Magic, "ExtraHitDamage", Always)),
    Piece::Fix(Fix::Count("W", "ExtraHitDamage", Beyond("W", "Rockets"))),
    // Only in the middle of the grenade.
    Piece::Fix(Fix::Conditional("E", Stun)),
    // The ultimate empowers one of the basic keys: the rockets are the one taken.
    Piece::Fix(Fix::When("R", "WUltDamage", IfCondition)),
    Piece::Fix(Fix::When("R", "WUltTotalDamage", Always)),
    Piece::Fix(Fix::When("R", "QUltDamage", IfCondition)),
    Piece::Fix(Fix::When("R", "QUltDamageBeam", IfCondition)),
    Piece::Fix(Fix::When("R", "EUltDamage", IfCondition)),
    // Those of the turret and of the grenade.
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropControl("R", Stun)),
    Piece::Fix(Fix::DropState("R", CcImmune)),
    Piece::Fix(Fix::NoCast(&["R"])),
    // Each rocket stops at the first it meets, and so do those of the ultimate, thrown the same way.
    Piece::Fix(Fix::AimedAs("R", "HeimerdingerW")),
    Piece::Fix(Fix::LandsOn(&["W", "R"], Target::Single)),
    Piece::Fix(Fix::ControlNeeds("E", Stun, Spot)),
];
