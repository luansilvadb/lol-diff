use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Circumstance::WallOrAnother;
use gamedata::kit::ControlKind::{Slow, Stun};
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
    // One meep an attack. Chimes bring them sooner, from every 8 seconds to every 4, and let him keep
    // up to nine; neither is in the files. These are the ones of a match halfway through.
    Piece::EachOnCooldown {
        count: Said(4),
        counted: &[Attack],
        cooldown: Of("P", "BaseMeepSpawnCD*0.75"),
        hits: &[Take("P", "MeepDamageNoChime")],
    },
    Piece::Fix(Fix::Instantly("W", "InitialHeal")),
    Piece::Fix(Fix::When("W", "MaxHeal", AtBest)),
    Piece::EnemyStasis { slot: R, seconds: ("R", "RStasisDuration") },
    Piece::Goes(Goes::Boost("W", MoveSpeed, Whom::AllyOrSelf)),
    // From the fifth chime on they slow, by a quarter at first and three quarters in the end.
    Piece::Fix(Fix::AddSlow { at: "P", percent: "50", seconds: Of("P", "SlowDuration") }),
    Piece::Waits { counted: &[Attack], cooldown: ("P", "BaseMeepSpawnCD*0.75"), hits: &[], controls: &[("P", Slow)] },
    // The record says anywhere; the bolt has a reach.
    Piece::Fix(Fix::Reaches("Q", Num::Reach("BardQMissile"))),
    Piece::Fix(Fix::ControlNeeds("Q", Stun, WallOrAnother)),
];
