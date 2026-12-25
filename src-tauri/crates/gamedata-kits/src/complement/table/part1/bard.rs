use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::R;
use gamedata::kit::Trigger::Attack;
use gamedata::kit::When::{Always, AtBest};
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Counter { name: "Chimes", stacks: None, per: &[], max: None, boosts_of: None, gains: &[] },
    // The reading added the steps and the chimes themselves to the damage.
    Piece::Fix(Fix::Add("P", Magic, "MeepDamageNoChime", Always)),
    Piece::Fix(Fix::PerCount {
        at: "P",
        value: "MeepDamageNoChime",
        counter: "Chimes",
        each: "DamagePerCheckpoint",
        every: "TooltipChimeDamageCheckpoint",
    }),
    // One meep an attack, and one meep at a time before the chimes bring more.
    Piece::EachOnCooldown {
        count: Said(1),
        counted: &[Attack],
        cooldown: Of("P", "BaseMeepSpawnCD"),
        hits: &[Take("P", "MeepDamageNoChime")],
    },
    Piece::Fix(Fix::Instantly("W", "InitialHeal")),
    Piece::Fix(Fix::When("W", "MaxHeal", AtBest)),
    Piece::EnemyStasis { slot: R, seconds: ("R", "RStasisDuration") },
    Piece::Goes(Goes::Boost("W", MoveSpeed, Whom::AllyOrSelf)),
];
