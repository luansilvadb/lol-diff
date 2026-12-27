use gamedata::kit::BoostStat::FlatMoveSpeed;
use gamedata::kit::Circumstance::Stance;
use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Slot::{Q, R, W};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack, Hit};
use gamedata::kit::When::Always;

use super::super::super::piece::{spreads, Fix, Gain, Num, Piece, Take};

use Num::{Of, Percent, Said};

pub const PIECES: &[Piece] = &[
    Piece::Transform {
        slot: Some(W),
        forms: &["QBurrowed", "WBurrowed", "EBurrowed"],
        seconds: None,
        boosts_of: None,
        gains: &[Gain { at: "W", stat: FlatMoveSpeed, value: "BurrowedMoveSpeed", less: None }],
        attack_range: None,
    },
    Piece::Fix(Fix::DropBoost("W", FlatMoveSpeed)),
    Piece::Fix(Fix::Explained("W", "boost FlatMoveSpeed")),
    // Each attack or ability is a quarter of the fury that going underground turns into health.
    Piece::Fix(Fix::When("P", "HealAmount", Always)),
    Piece::Fix(Fix::Scale("P", "HealAmount", Percent("P", "FuryFromAttacks"))),
    Piece::Stored {
        counted: &[Attack, AbilityHit],
        release: Some(W),
        max: Some(Said(4)),
        seconds: None,
        while_held: &[],
        first: &[Take("P", "HealAmount")],
        each: &[Take("P", "HealAmount")],
        at_max: None,
    },
    // The same enemy is not thrown up again for a while, though still hurt.
    Piece::Waits {
        counted: &[Hit(W)],
        cooldown: ("W", "KnockupImmunity"),
        hits: &[],
        controls: &[("RekSaiWBurrowed", KnockUp)],
    },
    Piece::Fix(Fix::State("R", Untargetable, Some(Of("R", "CastBuffDuration")))),
    // Under the ground until the leap, she does nothing else.
    Piece::Fix(Fix::CastTime("R", Of("R", "CastBuffDuration"))),
    Piece::Fix(Fix::NoCast(&["Q", "W", "RekSaiWBurrowed"])),
    Piece::Fix(Fix::Renewed("W", Hit(R))),
    Piece::Fix(Fix::Dash { at: "RekSaiEBurrowed", distance: Some(Of("E", "DashDistance")), blink: false }),
    // Nobody can reach her from the start of it.
    Piece::Fix(Fix::Over("R", "RBaseDamageCalc", Of("R", "CastBuffDuration"))),
    // The record shows how far she feels steps from under the ground, not how close she has to come up.
    Piece::Fix(Fix::Reaches("RekSaiWBurrowed", Of("W", "KnockupRange"))),
    // The three attacks also hurt those near the target.
    spreads(&[Hit(Q)], Target::Area, &[Take("Q", "TotalDamageTooltip")]),
    Piece::Fix(Fix::HitNeeds("E", "EmpoweredDamageCalculation", Stance)),
];
