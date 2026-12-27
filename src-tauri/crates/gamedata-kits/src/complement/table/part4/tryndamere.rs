use gamedata::kit::BoostStat::{AttackDamage, CritChance};
use gamedata::kit::Circumstance::Behind;
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::{Always, AtBest};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::{Of, Reach, Rest, Said};

pub const PIECES: &[Piece] = &[
    // An attack gives 5 of the 100 fury and a critical strike 10, so seven on average in the middle of
    // a match; the spin gives 5. Each point is critical chance.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Stacking {
        counted: &[Attack, Hit(E)],
        max: Said(14),
        // Fury only falls eight seconds after combat: never in a fight.
        seconds: Said(0),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: CritChance, value: "PassiveCritConversionTooltip*7", less: None }],
    },
    // The fury he has gathered when he uses it, seven for each of those attacks; the figure of a whole
    // bar is there for who has one.
    Piece::Fix(Fix::When("Q", "BaseHeal", Always)),
    Piece::Fix(Fix::AddPerStack("Q", Heal, "HealPerFury*7", None)),
    Piece::Fix(Fix::When("Q", "MaximumHeal", AtBest)),
    // It spends all of it: the critical chance of what is in the bar, three fifths of it, goes and comes
    // back attack by attack, half of it missing on average for the eight seconds that takes.
    Piece::Fix(Fix::Boost(
        Gain {
            at: "Q",
            stat: CritChance,
            value: "spell.TryndamerePassive:PassiveCritConversionTooltip*-30",
            less: None,
        },
        Some(Said(8)),
    )),
    Piece::Fix(Fix::BoostFullAt { at: "Q", stat: AttackDamage, full: Rest("Q", "RemainingHealthThreshold") }),
    Piece::Weaken {
        slot: W,
        seconds: Of("W", "ReductionDuration"),
        takes: &[Gain { at: "W", stat: AttackDamage, value: "ADReduction*-1", less: None }],
    },
    // Only those who turn their back.
    Piece::Fix(Fix::Conditional("W", Slow)),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("E")), blink: false }),
    Piece::Fix(Fix::GivenBackByCrit { at: "E", plain: None, critical: "ChampCDRefund" }),
    // The fury it gives fills the bar he had not filled yet, two fifths of it, which his attacks would have
    // done by the end: on average half of that.
    Piece::Fix(Fix::Boost(
        Gain {
            at: "R",
            stat: CritChance,
            value: "spell.TryndamerePassive:PassiveCritConversionTooltip*20",
            less: None,
        },
        Some(Of("R", "TryndRDuration")),
    )),
    Piece::Fix(Fix::ControlNeeds("W", Slow, Behind)),
];
