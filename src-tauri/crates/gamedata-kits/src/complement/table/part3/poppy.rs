use gamedata::kit::Circumstance::Wall;
use gamedata::kit::ControlKind::{Ground, KnockBack, KnockUp, Slow, Stun};
use gamedata::kit::LeapTo;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::{Always, AtBest, IfCondition};

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Reach, Width};

pub const PIECES: &[Piece] = &[
    // The buckler comes back as a shield.
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "ActualCooldown"),
        hits: &[Take("P", "TotalDamage"), Take("P", "ShieldValue")],
    },
    // Only against an enemy that dashes.
    Piece::Fix(Fix::When("W", "InterruptDamage", IfCondition)),
    Piece::Fix(Fix::AddControl("W", KnockUp, Of("W", "KnockupDuration"))),
    Piece::Fix(Fix::Conditional("W", KnockUp)),
    Piece::Fix(Fix::Conditional("W", Ground)),
    Piece::Fix(Fix::Conditional("W", Slow)),
    Piece::Fix(Fix::DropDash("W")),
    Piece::Fix(Fix::Dash { at: "E", distance: None, blink: false }),
    // Charged, it throws the enemy out of the fight; the quick swing is the one used in it.
    Piece::Fix(Fix::When("R", "HalfDamage", Always)),
    Piece::Fix(Fix::When("R", "Damage", AtBest)),
    Piece::Fix(Fix::Conditional("R", KnockBack)),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    Piece::Goes(Goes::Leap("E", LeapTo::Enemy)),
    // The ground erupts under whoever did not walk out of it.
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "DelayBetweenTwoHits"),
        within: Some(Width("Q")),
        hits: &[Take("Q", "BaseDamage"), Take("Q", "HealthDamagePercent")],
        controls: &[],
    },
    Piece::Fix(Fix::LetGo("R")),
    // The records time the hammer held up, not the quick blow.
    Piece::Fix(Fix::CastTime("R", Hundredths(25))),
    Piece::Fix(Fix::HitNeeds("E", "TackleDamage", Wall)),
    Piece::Fix(Fix::ControlNeeds("E", Stun, Wall)),
];
