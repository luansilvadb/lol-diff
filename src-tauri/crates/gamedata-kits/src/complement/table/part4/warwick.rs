use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::Slot::R;

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[
    // The active gives the passive's bonuses for 8 seconds, whatever the enemy's health.
    Piece::Fix(Fix::Boost(Gain { at: "W", stat: MoveSpeed, value: "PassiveMSBonus", less: None }, Some(Said(8)))),
    Piece::Fix(Fix::Boost(Gain { at: "W", stat: AttackSpeed, value: "PassiveASBonus", less: None }, Some(Said(8)))),
    Piece::Fix(Fix::HealsDealt("R", 100)),
    // Three attacks, each with everything that comes on hit.
    Piece::OnHitShare { slot: R, take: Take("R", "DamageCumulative"), share: Said(3), times: None },
];
