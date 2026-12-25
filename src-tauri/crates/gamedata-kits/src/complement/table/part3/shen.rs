use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::StateKind::Dodge;
use gamedata::kit::Trigger::AnyCast;
use gamedata::kit::When::AtBest;
use gamedata::kit::Whom;

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    Piece::OnCooldown { counted: &[AnyCast], cooldown: Of("P", "ShieldCooldown"), hits: &[Take("P", "ShieldValue")] },
    // The blade through a champion makes the three attacks stronger; the flat part stays.
    Piece::Fix(Fix::Single("Q", "BaseFlatDamage")),
    Piece::Fix(Fix::Count("Q", "BaseFlatDamage", Of("Q", "NumEnhancedAttacks"))),
    Piece::Fix(Fix::NextAttack("Q", "EmpPercentHealth")),
    Piece::Fix(Fix::When("Q", "EmpPercentHealth", AtBest)),
    Piece::Fix(Fix::Count("Q", "EmpPercentHealth", Of("Q", "NumEnhancedAttacks"))),
    Piece::Fix(Fix::DropBoost("Q", AttackSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "Q", stat: AttackSpeed, value: "SteroidAS", less: None },
        Some(Of("Q", "AttackBuffDuration")),
    )),
    Piece::Fix(Fix::ConditionalBoost("Q", AttackSpeed)),
    Piece::Fix(Fix::Empowers("Q", Of("Q", "NumEnhancedAttacks"), Some(Of("Q", "AttackBuffDuration")))),
    // Attacks on whoever stands in the zone, himself included, do nothing.
    Piece::Fix(Fix::StateFor("W", Dodge, Of("W", "ZoneDuration"))),
    Piece::Fix(Fix::CastTime("R", Of("R", "ChannelDuration"))),
    Piece::Goes(Goes::State("W", Dodge, Whom::Team)),
];
