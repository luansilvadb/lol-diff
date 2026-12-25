use gamedata::kit::BoostStat::{AttackSpeed, Health};
use gamedata::kit::ControlKind::{Pull, Slow};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::E;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // Skaarl takes the damage first, and his record counts only Kled's own health.
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: Health, value: "SkaarlHealth", less: None })),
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
];
