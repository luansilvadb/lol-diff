use gamedata::kit::BoostStat::{Armor, MagicResist};
use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::Rhythm {
        counted: &[Attack, Hit(Q)],
        per_attack: None,
        every: Of("P", "StackCap"),
        wait: Some(("P", "StunCD")),
        hits: &[Take("P", "TotalDamage")],
        controls: &[("P", Stun)],
        gains: &[],
        lasts: None,
    },
    // Dealt only while the target cannot be stunned again.
    Piece::Fix(Fix::PerAttack("P", "OnHitDamage")),
    Piece::Fix(Fix::When("P", "OnHitDamage", IfCondition)),
    Piece::BlocksFirst { slot: E, seconds: ("E", "ShieldHoldDuration") },
    Piece::Goes(Goes::Screens("E")),
    Piece::Goes(Goes::Boost("W", Armor, Whom::Both)),
    Piece::Goes(Goes::Boost("W", MagicResist, Whom::Both)),
    // He leaves the first of the four, and the attacks of anyone beside him the others.
    Piece::Goes(Goes::To("P", "TotalDamage", Whom::Team)),
    Piece::Fix(Fix::ControlNeeds("R", KnockUp, Far)),
];
