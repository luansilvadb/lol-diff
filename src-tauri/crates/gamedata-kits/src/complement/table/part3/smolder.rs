use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::Q;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Hit, Takedown};
use gamedata::kit::When::Always;

use super::super::super::piece::{restore, Fix, Num, Piece, Take};

use Num::{Of, Said};

const PRACTICE: &str = "DragonPractice";

pub const PIECES: &[Piece] = &[
    Piece::Counter {
        name: PRACTICE,
        stacks: Some("{32bcea5d}"),
        per: &[AbilityHit],
        max: None,
        boosts_of: None,
        gains: &[],
    },
    // Only whom it kills brings it back.
    Piece::Fix(Fix::OwnBlow("Q")),
    Piece::Restores(restore(Q, &[Takedown], "ManaRestore")),
    // Each ability already shows its own part.
    Piece::Fix(Fix::Drop("P", "Passive_QDamageIncrease")),
    Piece::Fix(Fix::Drop("P", "Passive_WDamageIncrease")),
    Piece::Fix(Fix::Drop("P", "EBonusDamage")),
    // The burn, and the death of whoever burns with little health left, come with the third tier.
    Piece::Fix(Fix::When("Q", "Tier3_Burn", Always)),
    Piece::Milestone {
        name: PRACTICE,
        at: Of("Q", "StackTier3"),
        slot: Some(Q),
        hits: &[Take("Q", "Tier3_Burn")],
        controls: &[],
        boosts_of: None,
        gains: &[],
        charges: None,
        execute_below: Some(Of("Q", "Tier3_ExecuteThresholdStart")),
    },
    Piece::Fix(Fix::Explained("Q", "True Tier3_ExecuteThreshold")),
    Piece::Fix(Fix::NoOnHit("W", "InitialDamage")),
    Piece::Fix(Fix::NoOnHit("W", "ExplosionDamage")),
    Piece::Fix(Fix::NoOnHit("W", "Passive_WDamageIncrease")),
    Piece::Fix(Fix::Count("E", "DamagePerHit", Of("E", "NumOfAttacksBase"))),
    Piece::Fix(Fix::Count("E", "EBonusDamage", Of("E", "NumOfAttacksBase"))),
    Piece::Fix(Fix::Over("E", "DamagePerHit", Of("E", "Duration"))),
    Piece::Fix(Fix::Over("E", "EBonusDamage", Of("E", "Duration"))),
    Piece::Fix(Fix::NoCast(&["E"])),
    // His mother heals him on her way; only the middle of the fire slows.
    Piece::Fix(Fix::When("R", "MomHealCalc", Always)),
    Piece::Fix(Fix::Conditional("R", Slow)),
    // His mother has to get there first.
    Piece::Fix(Fix::LandsAfter("R", Of("R", "MomSpawnDelay"))),
    // Every bolt goes for the one with the least health.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    // The first tier: all of it, around the target. The second: bolts out of it, for half.
    Piece::Spreads {
        on: &[Hit(Q)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: Some((PRACTICE, Of("Q", "StackTier1"))),
        also: &[Take("Q", "TotalDamage"), Take("Q", "Passive_QDamageIncrease")],
        only: &[],
        controls: &[],
    },
    Piece::Fix(Fix::AddPartOf {
        at: "Q",
        of: Take("Q", "TotalDamage"),
        share: Some("Tier2_BlowbackPercentageDamage*0.01"),
        count: Said(1),
        kind: None,
    }),
    Piece::Fix(Fix::AddPartOf {
        at: "Q",
        of: Take("Q", "Passive_QDamageIncrease"),
        share: Some("Tier2_BlowbackPercentageDamage*0.01"),
        count: Said(1),
        kind: None,
    }),
    Piece::Spreads {
        on: &[Hit(Q)],
        every: Said(1),
        cooldown: None,
        over: Target::Line,
        from: Some((PRACTICE, Of("Q", "StackTier2"))),
        also: &[],
        only: &[Take("Q", "Tier2_BlowbackPercentageDamage")],
        controls: &[],
    },
    Piece::Fix(Fix::HitNeeds("R", "TooltipOnly_TotalSweetspotDamage", Spot)),
    Piece::Fix(Fix::ControlNeeds("R", Slow, Spot)),
];
