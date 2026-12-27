use gamedata::kit::BoostStat::{FlatMoveSpeed, SlowResist};
use gamedata::kit::ControlKind::{Fear, Suppress};
use gamedata::kit::Slot::{R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit};

use super::super::super::piece::{spreads_every, Fix, Gain, Num, Piece, Take};

use Num::{Multiple, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("W", "DamagePerShot", Said(1))),
    // At the last rank it has no end; its cooldown is 0 there, so it goes on all the same.
    Piece::RapidFire {
        slot: W,
        per_second: Of("W", "WAttacksPerSecond"),
        seconds: Of("W", "Duration"),
        on_hit_share: Some(Of("W", "OnHitDamageReduction")),
        replaces: true,
        total: None,
    },
    // For as long as at the first rank: the 25000 seconds the files give the last one, where he turns
    // it on and off, would count as one single cast.
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: SlowResist, value: "SlowResistance", less: None },
        Some(Multiple("W", "Duration", 1)),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: FlatMoveSpeed, value: "MoveSpeedMod*-1", less: None },
        Some(Multiple("W", "Duration", 1)),
    )),
    Piece::EachOnCooldown {
        count: Said(6),
        counted: &[Attack, Hit(W)],
        cooldown: Of("P", "PerLegCD"),
        hits: &[Take("P", "ADDamage")],
    },
    Piece::Execute { slot: R, below: ("R", "RHealthThreshold") },
    Piece::Fix(Fix::SlowByMissingHealth("R", "RMoveSpeedMod")),
    // Those are for the execution: the victim is reeled in and the others run.
    Piece::Fix(Fix::Lasts("R", Suppress, Of("R", "RChannelTimeReel"))),
    Piece::Fix(Fix::Conditional("R", Fear)),
    Piece::Fix(Fix::LandsAfter("Q", Of("Q", "ExplosionDelayPostMissile"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    // Every shot goes for the closest one.
    Piece::Fix(Fix::LandsOn(&["W"], Target::Single)),
    // The legs fire as wide as they face, each as often as its turn comes.
    spreads_every(&[Attack, Hit(W)], ("P", "PerLegCD*0.16667"), Target::Cone, &[Take("P", "ADDamage")]),
];
