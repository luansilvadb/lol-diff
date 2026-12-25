use gamedata::kit::BoostStat::{AttackDamage, DamageReduction};
use gamedata::kit::ControlKind::{Pull, Stun};
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::Stat;
use gamedata::kit::StateKind::Stasis;
use gamedata::kit::Trigger::{self, AbilityHit, Attack, Hit};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece};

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
    // Both slashes together, the second one also on hit.
    Piece::Fix(Fix::Count("Q", "InitialDamage", Said(1))),
    Piece::Fix(Fix::OnHit("Q", "InitialDamage")),
    Piece::Fix(Fix::Lasts("W", Pull, Ratio("W", "MaximumPullDistance", "PullSpeed"))),
    Piece::Fix(Fix::AddControl("W", Stun, Ratio("W", "MaximumPullDistance", "PullSpeed"))),
    // The cast, and the 0.6 seconds he is in the air.
    Piece::Fix(Fix::BoostLasts("R", DamageReduction, Hundredths(110))),
    Piece::Fix(Fix::CertainBoost("R", DamageReduction)),
    Piece::Goes(Goes::Width("E", Of("E", "MaximumRadius"))),
];
