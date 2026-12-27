use gamedata::kit::BoostStat::ArmorPenPercent;
use gamedata::kit::Circumstance::BonusArmor;
use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Slot::Q;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{CritPart, Fix, Gain, Goes, Num, Piece};

use Num::{Hundredths, Of, Past, Said};

pub const PIECES: &[Piece] = &[
    // He enters a fight with his flow full.
    Piece::Fix(Fix::When("P", "ShieldValue", Always)),
    // Critical chance past the cap becomes attack damage; not a bonus he starts with.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::CritRule {
        chance: Some(Past("P", "CritChanceMultiplier")),
        damage: Some(Of("P", "CritDamageMod")),
        excess_to_attack_damage: Some(Of("P", "YasuoCritToAD*0.01")),
        excess_to_life_steal: None,
    },
    // Every third Steel Tempest is the whirlwind.
    Piece::EveryNth { counted: &[Cast(Q)], every: Said(3), hits: &[], per_stack: &[], controls: &[("Q", KnockUp)] },
    // Yone's records give these two; his say it only in words.
    Piece::Fix(Fix::CooldownByAttackSpeed { at: "Q", per_bonus: Hundredths(60), at_most: Hundredths(67) }),
    // The reach of the thrust.
    Piece::Fix(Fix::DropDash("Q")),
    Piece::Fix(Fix::CritSplit("Q", "TotalDamage", CritPart::AttackDamage)),
    // Lost before he can dash through the same enemy again.
    Piece::Fix(Fix::When("E", "BonusDamagePerStack", IfCondition)),
    Piece::Fix(Fix::Explained("E", "mechanic")),
    // Of bonus armor, and with critical strikes only.
    Piece::Fix(Fix::Boost(
        Gain { at: "R", stat: ArmorPenPercent, value: "RPercentArmorPen", less: None },
        Some(Of("R", "RBuffDuration")),
    )),
    Piece::Fix(Fix::BoostByCrit("R", ArmorPenPercent)),
    Piece::Fix(Fix::BoostNeeds("R", ArmorPenPercent, BonusArmor)),
    // Only on whoever is in the air already: nothing to walk out of.
    Piece::Goes(Goes::Aimed("R", false)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    // How long it stands, which no record says.
    Piece::Fix(Fix::ShieldLasts("P", Said(1))),
    // Only onto somebody in the air, whoever sent them there.
    Piece::Goes(Goes::Shared("R", "Airborne")),
    // The wall stops them for whoever stands behind it.
    Piece::Goes(Goes::Screens("W")),
];
