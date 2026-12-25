use gamedata::kit::BoostStat::AttackRange;
use gamedata::kit::ControlKind::{KnockBack, Slow};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::Stat;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::Always;

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // What he casts on himself empowers his own next attack or ability.
    Piece::Fix(Fix::Drop("P", "ADBurstRatio")),
    Piece::Fix(Fix::AddShareOf { at: "P", kind: Magic, value: "ADBurstRatio", of: Stat::AttackDamage, target: false }),
    Piece::Fix(Fix::When("P", "BurnDamage", Always)),
    every_nth(&[Cast(W), Cast(E), Cast(R)], Said(1), &[Take("P", "ADBurstRatio"), Take("P", "BurnDamage")]),
    Piece::Fix(Fix::Lasts("Q", KnockBack, Said(1))),
    Piece::Fix(Fix::Certain("Q", Slow)),
    Piece::Fix(Fix::Over("W", "HealingOverTime", Of("W", "ZoneDuration"))),
    Piece::Fix(Fix::DropBoost("W", AttackRange)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: AttackRange, value: "RangePctIncrease", less: None },
        Some(Of("W", "ZoneDuration")),
    )),
    Piece::Fix(Fix::OfOwn("W", AttackRange, Stat::AttackRange)),
    Piece::Cleanse { slot: R, only_slows: false },
];
