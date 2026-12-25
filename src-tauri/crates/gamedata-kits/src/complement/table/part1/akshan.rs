use gamedata::kit::BoostStat::FlatMoveSpeed;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Trigger::{AbilityHit, Attack};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Inverse, Of, Said};

pub const PIECES: &[Piece] = &[
    // The second shot is an attack of its own, at part of the damage.
    Piece::Fix(Fix::OnHit("P", "SecondAutoDamage")),
    Piece::Fix(Fix::Crit("P", "SecondAutoDamage")),
    Piece::Rhythm {
        counted: &[Attack, AbilityHit],
        per_attack: Some(Said(2)),
        every: Of("P", "MaxStacks"),
        wait: None,
        hits: &[Take("P", "PassiveProcDamage")],
        controls: &[],
        gains: &[],
        lasts: None,
    },
    Piece::OnCooldown {
        counted: &[Attack, AbilityHit],
        cooldown: Of("P", "PassiveCooldown"),
        hits: &[Take("P", "TotalShieldAmount")],
    },
    // Only by giving up the second shot.
    Piece::Fix(Fix::ConditionalBoost("P", FlatMoveSpeed)),
    Piece::Fix(Fix::CritWeight("E", "DamageToDeal", Of("E", "CritDamageMod"))),
    // How long he swings is the terrain's: a second of it is a short one.
    Piece::RapidFire {
        slot: E,
        per_second: Inverse("E", "AttackFrequency"),
        seconds: Said(1),
        on_hit_share: Some(Of("E", "OnHitRatio")),
        replaces: true,
        total: None,
    },
    Piece::Fix(Fix::CastTime("R", Of("R", "ChannelDuration"))),
    Piece::Fix(Fix::NoCast(&["E"])),
    Piece::Fix(Fix::GrowsTo {
        at: "R",
        low: "DamagePerBulletWithCrit",
        high: "MaxDamagePerBullet",
        target: true,
        full: Said(1),
    }),
    Piece::OnHitShare {
        slot: R,
        take: Take("R", "DamagePerBulletWithCrit"),
        share: Of("R", "OnHitRatio"),
        times: Some(("R", "NumberOfBullets")),
    },
];
