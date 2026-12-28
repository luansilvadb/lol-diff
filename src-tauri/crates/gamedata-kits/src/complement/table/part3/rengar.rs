use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{E, Q, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The necklace, whose numbers only the wiki gives: 1% of bonus attack damage for one trophy
    // and 25% for five.
    Piece::Trophies { share: Hundredths(1), most: 5 },
    // Four casts, and one ability comes once more, stronger, without its cooldown.
    Piece::Empower { counted: &[Cast(Q), Cast(W), Cast(E)], every: Of("P", "MaxFerocity") },
    // From the brush only; the ultimate leaps by itself.
    Piece::Fix(Fix::DropDash("P")),
    // The tooltip shows the attack's own damage with the bonus.
    Piece::Fix(Fix::Drop("Q", "QTotalDamage")),
    Piece::Fix(Fix::Drop("Q", "EmpoweredQTotalDamage")),
    Piece::Fix(Fix::Add("Q", Physical, "QBonusDamage", Always)),
    Piece::Fix(Fix::NextAttack("Q", "QBonusDamage")),
    Piece::Fix(Fix::Add("Q", Physical, "{d4a43abe}", IfCondition)),
    Piece::Fix(Fix::NextAttack("Q", "{d4a43abe}")),
    Piece::Fix(Fix::When("Q", "{d4a43abe}", IfCondition)),
    Piece::Fix(Fix::DropBoost("Q", AttackSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "Q", stat: AttackSpeed, value: "ASBonus", less: None },
        Some(Of("Q", "BuffDuration")),
    )),
    Piece::Fix(Fix::When("W", "TotalDamageEmpowered", IfCondition)),
    // He heals what he stored of the damage taken in the last moments: the ones after the roar
    // stand for those before it.
    Piece::GivesBack {
        slot: W,
        seconds: Of("W", "HealingWindow"),
        first: ("W", "DamagePercentageHealed*0.01"),
        first_seconds: Said(0),
        share: ("W", "DamagePercentageHealed*0.01"),
        most: None,
        missed: None,
    },
    Piece::Fix(Fix::Explained("W", "healing")),
    Piece::Fix(Fix::When("E", "TotalEmpoweredDamage", IfCondition)),
    Piece::Fix(Fix::Explained("RengarEEmp", "tooltip")),
    Piece::Fix(Fix::NextAttack("R", "BonusDamage")),
    Piece::Fix(Fix::NoCast(&["R"])),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E", "RengarEEmp"], Target::Single)),
];
