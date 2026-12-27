use gamedata::kit::BoostStat::{AttackRange, MoveSpeed, Tenacity};
use gamedata::kit::ControlKind::{KnockBack, Slow};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::Always;
use gamedata::kit::{Stat, Whom};

use super::super::super::piece::{every_nth, Fix, Gain, Goes, Num, Piece, Take};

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
    Piece::Goes(Goes::Cleanse("R", Whom::Team)),
    // Each ally his abilities touch carries the blow, not only he.
    Piece::Goes(Goes::To("P", "BurnDamage", Whom::OtherAllies)),
    Piece::Goes(Goes::Boost("W", AttackRange, Whom::Team)),
    Piece::Goes(Goes::Boost("E", MoveSpeed, Whom::AllyOrSelf)),
    Piece::Goes(Goes::Boost("R", Tenacity, Whom::Team)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["R"])),
];
