use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::ControlKind::Fear;
use gamedata::kit::HitKind::Heal;
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Target;
use gamedata::kit::Trigger::Attack;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // The bite heals him by what it deals under half of his health, and 2.5 times that under a quarter:
    // a quarter of a fight is spent in each, and a target's magic resist takes some 30% of it.
    Piece::Fix(Fix::AddPartOf {
        at: "P",
        of: Take("P", "OnHitDamage"),
        share: Some("HealingRatio*0.18+EmpoweredHealingRatio*0.18"),
        count: Said(1),
        kind: Some(Heal),
    }),
    // The active gives the passive's bonuses for a while, whatever the enemy's health.
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: MoveSpeed, value: "PassiveMSBonus", less: None },
        Some(Of("W", "Duration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: AttackSpeed, value: "PassiveASBonus", less: None },
        Some(Of("W", "Duration")),
    )),
    // Without it they need a target under half of its health. That is about half of the attacks of a
    // fight, each worth a little over a second of attack speed.
    Piece::Rhythm {
        counted: &[Attack],
        per_attack: None,
        every: Said(2),
        wait: None,
        hits: &[],
        controls: &[],
        gains: &[Gain { at: "W", stat: AttackSpeed, value: "PassiveASBonus", less: None }],
        lasts: Some(Of("W", "PassiveASDuration")),
    },
    Piece::Fix(Fix::NoCast(&["E"])),
    Piece::Fix(Fix::HealsDealt("R", 100)),
    // Three attacks, each with everything that comes on hit.
    Piece::OnHitShare { slot: R, take: Take("R", "DamageCumulative"), share: Said(3), times: None },
    // He howls when the time he takes less damage is over.
    Piece::Later {
        slot: E,
        seconds: Of("E", "DRDuration"),
        within: Some(Reach("E")),
        hits: &[],
        controls: &[("E", Fear)],
    },
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["Q", "R"], Target::Single)),
    // He mauls the target for as long as he holds it, and does nothing else.
    Piece::Fix(Fix::CastTime("R", Of("R", "RDuration"))),
    Piece::Fix(Fix::Channeled("R")),
    Piece::Fix(Fix::Over("R", "DamageCumulative", Of("R", "RDuration"))),
    // He leaps as far as he runs in two seconds and a half, and stops at the first he meets.
    Piece::Fix(Fix::Reaches("R", Of("R", "850"))),
    Piece::Goes(Goes::Width("R", Of("R", "205"))),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Of("R", "850")), blink: false }),
];
