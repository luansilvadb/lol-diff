use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::{Drowsy, Sleep};
use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::{AbilityHit, Hit};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::AfterCast { seconds: Some(Said(5)), hits: &[Take("P", "PassiveDamage")] },
    // Thrown back and redirected: halfway between the least and the most it can deal.
    Piece::Fix(Fix::When("Q", "TotalDamageTooltip", IfCondition)),
    Piece::Fix(Fix::When("Q", "MaxDamageTooltip", Always)),
    Piece::Fix(Fix::UsuallyLess("Q", "MaxDamageTooltip", Hundredths(70))),
    // Three missiles for each spell taken from an enemy or summoner spell of hers: one a fight, as
    // long as she can hold a spell.
    Piece::Fix(Fix::Count("W", "MissileDamageTooltip", Said(3))),
    Piece::OnCooldown {
        counted: &[AbilityHit],
        cooldown: Of("W", "DurationOfSummonerCanCast"),
        hits: &[Take("W", "MissileDamageTooltip")],
    },
    Piece::Fix(Fix::ConditionalBoost("W", MoveSpeed)),
    // Whatever wakes the target deals as much again, up to this.
    Piece::Fix(Fix::When("E", "BreakDamageTooltip", Always)),
    Piece::Fix(Fix::AddControl("E", Drowsy, Of("E", "DrowsyDuration"))),
    Piece::Fix(Fix::Lasts("E", Sleep, Of("E", "SleepDuration"))),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(E), share: "CooldownRefresh*100" }),
];
