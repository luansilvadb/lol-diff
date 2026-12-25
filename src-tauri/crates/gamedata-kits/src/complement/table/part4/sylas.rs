use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::StateKind::AttackReset;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // Each cast arms one attack: it comes faster and is magic as a whole.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackSpeed, value: "PassiveAttackSpeed*100", less: None },
        Some(Of("P", "PassiveDuration")),
    )),
    Piece::Fix(Fix::Empowers("P", Said(1), Some(Of("P", "PassiveDuration")))),
    Piece::Fix(Fix::ReplacesAttack("P", "PassiveDamage")),
    Piece::Fix(Fix::Crit("P", "PassiveDamage")),
    // What the enemies around the target take.
    Piece::Fix(Fix::Drop("P", "PassiveAoEDamage")),
    Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "PassiveDamage")] },
    // It heals on every champion hit, twice as much when he is low.
    Piece::Fix(Fix::When("W", "MinHealing", Always)),
    Piece::Fix(Fix::DropState("W", AttackReset)),
    Piece::Fix(Fix::DropState("R", AttackReset)),
    Piece::Fix(Fix::AddControl("E", Stun, Of("E", "KnockUpDuration"))),
    // No record holds how far the lunge goes.
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Reach("SylasE2")), blink: false }),
];
