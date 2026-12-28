use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::HitKind::{Magic, True};
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::Always;

use super::super::super::piece::{CritPart, Fix, Gain, Num, Piece};

use Num::{Hundredths, Of, Past, Said};

pub const PIECES: &[Piece] = &[
    Piece::CritRule {
        chance: Some(Past("P", "CritChanceMultiplier")),
        damage: Some(Of("P", "CritDamageMod")),
        excess_to_attack_damage: Some(Of("P", "YoneCritToAD*0.01")),
        excess_to_life_steal: None,
    },
    // Critical chance turned into attack damage, neither a hit nor a bonus he starts with.
    Piece::Fix(Fix::Drop("P", "YoneCritToAD")),
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Drop("P", "MagicDamageSplit")),
    Piece::SplitsAttack { every: Said(2), share: ("P", "MagicDamageSplit*100"), kind: Magic },
    Piece::Fix(Fix::Single("Q", "QDamage")),
    Piece::Fix(Fix::CritSplit("Q", "QDamage", CritPart::AttackDamage)),
    // Every third thrust is the whirlwind.
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(3), hits: &[], per_stack: &[], controls: &[("Q", KnockUp)] },
    // The first champion hit adds the shield once more.
    Piece::Fix(Fix::When("W", "WShield", Always)),
    Piece::Fix(Fix::Count("W", "WShield", Past("W", "FirstChampShieldMultiplier"))),
    // On the way back the spirit repeats a share of what it dealt, as true damage.
    Piece::Fix(Fix::AddShareOfDealt("E", True, "DeathmarkPercent")),
    Piece::Fix(Fix::Over("E", "DeathmarkPercent", Of("E", "ReturnTimer"))),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: MoveSpeed, value: "MovementSpeed*100", less: None },
        Some(Of("E", "ReturnTimer")),
    )),
    Piece::Fix(Fix::Dash { at: "E", distance: Some(Of("E", "EDashRange")), blink: false }),
    // The record casts it "anywhere": it reaches as far as the spirit steps out (EDashRange).
    Piece::Fix(Fix::Reaches("E", Of("E", "EDashRange"))),
    // Held until the gust takes them, 0.3 seconds later.
    Piece::Fix(Fix::AddControl("R", Stun, Hundredths(30))),
    // Only the third thrust carries him, behind whoever it knocks up: not a way in for each cast.
    Piece::Fix(Fix::DropDash("Q")),
];
