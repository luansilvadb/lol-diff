use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::{Drowsy, Sleep};
use gamedata::kit::Slot::E;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Hit};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::AfterCast { seconds: Some(Said(5)), hits: &[Take("P", "PassiveDamage")] },
    // It gains 150% with the distance flown, all of it 800 behind her and 800 ahead. Thrown back and
    // redirected at somebody 500 away it has flown some three quarters of that, which is 85% of the
    // most; one throw in three or four has no time for it.
    Piece::Fix(Fix::When("Q", "TotalDamageTooltip", IfCondition)),
    Piece::Fix(Fix::When("Q", "MaxDamageTooltip", Always)),
    Piece::Fix(Fix::UsuallyLess("Q", "MaxDamageTooltip", Hundredths(80))),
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
    // It deepens from nothing to the tooltip's figure: half of it on the average.
    Piece::Fix(Fix::Strength("E", Drowsy, "DrowsySlow*50")),
    Piece::Fix(Fix::Lasts("E", Sleep, Of("E", "SleepDuration"))),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(E), share: "CooldownRefresh*100" }),
    // Sleep comes after the drowsiness, wherever the target goes; what wakes it hurts more.
    Piece::Later {
        slot: E,
        seconds: Of("E", "DrowsyDuration"),
        within: None,
        hits: &[Take("E", "BreakDamageTooltip")],
        controls: &[("E", Sleep)],
    },
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
];
