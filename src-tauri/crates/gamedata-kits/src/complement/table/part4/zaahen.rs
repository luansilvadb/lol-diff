use gamedata::kit::BoostStat::{AttackDamage, DamageReduction};
use gamedata::kit::Circumstance::Spot;
use gamedata::kit::ControlKind::{KnockUp, Pull, Stun};
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::StateKind::Stasis;
use gamedata::kit::Trigger::{AbilityHit, Attack, Hit};
use gamedata::kit::{Stat, Target, Trigger};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Hundredths, Of, Ratio, Said};

// One for each time he deals damage: the first slash and the glaive do it twice.
const COUNTED: &[Trigger] = &[Attack, AbilityHit, Hit(Q), Hit(W)];

pub const PIECES: &[Piece] = &[
    // A bonus per stack, not a hit.
    Piece::Fix(Fix::Drop("P", "PercentBonusADCalc")),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackDamage, value: "PercentBonusADCalc*0.01", less: None },
        Some(Of("P", "FallOffDuration")),
    )),
    Piece::Fix(Fix::OfOwn("P", AttackDamage, Stat::AttackDamage)),
    Piece::Stacking {
        counted: COUNTED,
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "FallOffDuration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::AtMaxStacks {
        counted: COUNTED,
        max: Of("P", "MaxStacks"),
        seconds: Of("P", "FallOffDuration"),
        hits: &[],
        times: Some(Of("P", "MaxStacksMultiplier")),
    },
    Piece::Fix(Fix::DropState("P", Stasis)),
    Piece::Revive {
        cooldown: Some(("P", "ReviveCooldownCalc")),
        health: ("P", "RevivePercentCalc"),
        seconds: Some(Of("P", "ReviveDuration")),
    },
    // Both slashes are on hit.
    Piece::Fix(Fix::Count("Q", "InitialDamage", Said(1))),
    Piece::Fix(Fix::OnHit("Q", "InitialDamage")),
    Piece::Fix(Fix::Lasts("W", Pull, Ratio("W", "MaximumPullDistance", "PullSpeed"))),
    Piece::Fix(Fix::AddControl("W", Stun, Ratio("W", "MaximumPullDistance", "PullSpeed"))),
    // The cast, and the 0.6 seconds he is in the air.
    Piece::Fix(Fix::BoostLasts("R", DamageReduction, Hundredths(110))),
    Piece::Fix(Fix::CertainBoost("R", DamageReduction)),
    Piece::Goes(Goes::Width("E", Of("E", "MaximumRadius"))),
    // The second slash is another attack, made with the key again.
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "TimeBetweenAttacks"),
        within: None,
        hits: &[Take("Q", "SecondHitDamage")],
        controls: &[("Q", KnockUp)],
    },
    // The time in the air, which no record says.
    Piece::Fix(Fix::LandsAfter("R", Hundredths(60))),
    // He swings the glaive all around him.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Area)),
    Piece::Fix(Fix::Reaches("E", Of("E", "DashDistance"))),
    // Only with the edge of the slice.
    Piece::Fix(Fix::HitNeeds("E", "BonusDamageCalc", Spot)),
    Piece::Fix(Fix::HitNeeds("E", "PercentHPDamage", Spot)),
];
