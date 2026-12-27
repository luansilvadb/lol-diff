use gamedata::kit::BoostStat::{AttackSpeed, Health};
use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::{Pull, Slow};
use gamedata::kit::HitKind::{Heal, Physical};
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::Always;
use gamedata::kit::{Refunded, Target};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // Skaarl takes the damage first, and his record counts only Kled's own health.
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: Health, value: "SkaarlHealth", less: None })),
    // On foot he fights for the courage that brings Skaarl back with part of its health, once. About
    // seven attacks at 15 of the 100 each: he lives to see it one time in two, with a third of the
    // health of both left. The share is in percent.
    Piece::Fix(Fix::Add("P", Heal, "SkaarlHealth*SkaarlRemountHealth*0.005", Always)),
    Piece::Lifeline { below: Hundredths(33), cooldown: ("P", "MountCD"), hits: &[Take("P", "SkaarlHealth")] },
    // On foot, once Skaarl has fled.
    Piece::Transform { slot: None, forms: &["RiderQ"], seconds: None, boosts_of: None, gains: &[], attack_range: None },
    // The rope holds in most fights: it hurts again, twice as much.
    Piece::Fix(Fix::When("Q", "TotalYankDamage", Always)),
    Piece::Fix(Fix::Certain("Q", Slow)),
    Piece::Fix(Fix::Certain("Q", Pull)),
    // One whole pellet and four weaker ones, point blank.
    Piece::Fix(Fix::AddWeaker {
        at: "KledRiderQ",
        kind: Physical,
        value: "TotalDamage",
        share: "FalloffPerMissile",
        count: 4,
    }),
    Piece::Fix(Fix::RechargeByRank("KledRiderQ", "RechargeTime")),
    // Four attacks, the last one with the extra damage, and attacks bring it back.
    Piece::Fix(Fix::NextAttack("W", "BaseFlatDamage")),
    Piece::Fix(Fix::Empowers("W", Said(4), Some(Of("W", "ActiveDuration")))),
    Piece::Fix(Fix::BoostLasts("W", AttackSpeed, Of("W", "ActiveDuration"))),
    Piece::Fix(Fix::Refund {
        at: "W",
        on: Attack,
        what: Refunded::Itself,
        seconds: Some("ChampCooldownRefund"),
        share: None,
    }),
    // Back through the same target.
    Piece::Recast {
        slot: E,
        times: Said(1),
        seconds: Some(Of("E", "RecastWindow")),
        hits: &[Take("E", "TotalDamage")],
    },
    // The rope closes in and pulls whoever did not get away from it.
    Piece::Later {
        slot: Q,
        seconds: Of("Q", "TetherPopTime"),
        within: Some(Reach("Q")),
        hits: &[Take("Q", "TotalYankDamage")],
        controls: &[("Q", Pull), ("Q", Slow)],
    },
    // It goes that long after the charge, as the tooltip writes in words.
    Piece::Fix(Fix::ShieldLasts("R", Said(2))),
    // Skaarl stops at the first champion he runs into.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    Piece::Fix(Fix::HitNeeds("R", "MaximumChargeDamage", Far)),
];
