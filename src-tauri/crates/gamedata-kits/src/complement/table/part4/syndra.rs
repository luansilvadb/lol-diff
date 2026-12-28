use gamedata::kit::BoostStat::AbilityHaste;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::True;
use gamedata::kit::Slot::{E, P, Q, R, W};
use gamedata::kit::Trigger::AbilityHit;
use gamedata::kit::When::{AtBest, IfCondition};

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Restore, Take};

use Num::{Of, Said};

const SPLINTERS: &str = "SplintersOfWrath";

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Single("E", "TotalDamage")),
    // The three spheres that orbit her, and the one she has just thrown: they stay about as long as
    // the next one takes to come. More depend on the field.
    Piece::Fix(Fix::Count("R", "DamageCalc", Of("R", "MinSpheresToUse+1"))),
    Piece::Fix(Fix::When("R", "MaxDamageCalc", AtBest)),
    // The haste is the Dark Sphere's, not the champion's.
    Piece::Fix(Fix::DropBoost("R", AbilityHaste)),
    Piece::KeyHaste { by: R, slot: Q, amount: ("R", "TOOLTIPONLYTotalQHaste") },
    Piece::Fix(Fix::Drop("W", "TOOLTIPONLYPassiveBonusPercent")),
    Piece::Fix(Fix::Add("W", True, "PassiveBonusDamage", IfCondition)),
    Piece::Counter {
        name: SPLINTERS,
        stacks: None,
        per: &[AbilityHit],
        max: Some(Of("P", "MaxStackAmount")),
        boosts_of: None,
        gains: &[],
    },
    Piece::Milestone {
        name: SPLINTERS,
        at: Of("P", "Q1UpgradeThreshold"),
        slot: Some(Q),
        hits: &[],
        controls: &[],
        boosts_of: None,
        gains: &[],
        charges: Some(Of("Q", "Upgrade1MaxAmmo")),
        execute_below: None,
    },
    Piece::Milestone {
        name: SPLINTERS,
        at: Of("P", "WUpgradeThreshold"),
        slot: Some(W),
        hits: &[Take("W", "PassiveBonusDamage")],
        controls: &[],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: None,
    },
    Piece::Milestone {
        name: SPLINTERS,
        at: Of("P", "EUpgradeThreshold"),
        slot: Some(E),
        hits: &[],
        controls: &[("E", Slow)],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: None,
    },
    Piece::Milestone {
        name: SPLINTERS,
        at: Of("P", "RUpgradeThreshold"),
        slot: Some(R),
        hits: &[],
        controls: &[],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: Some(Of("R", "UpgradeExecuteThreshold*100")),
    },
    // All of them raise her ability power.
    Piece::Milestone {
        name: SPLINTERS,
        at: Of("P", "MaxStackAmount"),
        slot: None,
        hits: &[],
        controls: &[],
        boosts_of: Some("P"),
        gains: &[],
        charges: None,
        execute_below: None,
    },
    // The sphere falls, however far it is thrown.
    Piece::Fix(Fix::Flight("Q", "SyndraQSpell")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["Q", "W"])),
    Piece::Goes(Goes::Width("W", Num::Width("SyndraWCast"))),
    // For each splinter claimed from an enemy, which takes two abilities and no sooner than the mark
    // allows.
    Piece::Restores(Restore {
        every: Of("P", "PassiveMarkCooldown"),
        nth: Some((Said(2), Of("P", "MarkDuration"))),
        ..restore(P, &[AbilityHit], "ManaPerProc")
    }),
];
