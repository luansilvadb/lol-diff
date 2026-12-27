use gamedata::kit::Circumstance::Behind;
use gamedata::kit::ControlKind::{Fear, Slow};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{R, W};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Target;
use gamedata::kit::When::Always;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // Only from behind: the attack out of the Q always, the others of a fight when the target turns to
    // the clone or away. One in three.
    Piece::Fix(Fix::When("P", "BasicAttackDamage", Always)),
    Piece::Fix(Fix::Scale("P", "BasicAttackDamage", Hundredths(33))),
    Piece::Fix(Fix::Drop("P", "ShivDamageExecute")),
    Piece::Fix(Fix::Below("E", "TotalExecuteDamage", Of("E", "ExecuteHealthThreshold"))),
    Piece::Fix(Fix::Give(Take("P", "ShivDamage"), "E")),
    Piece::Fix(Fix::NoCast(&["Q"])),
    // He appears behind the target, where the attack is always a critical strike, one with only that
    // part of the bonus: 0.6 of it is worth 0.8 of a multiplier of 2.
    Piece::Fix(Fix::SureCrit { at: "Q", name: "QCritDamageMod", weight: Of("Q", "NonCritBackstabMod*0.5+0.5") }),
    Piece::Fix(Fix::NextAttack("Q", "QCritDamageMod")),
    // The box shoots twice a second for five seconds, at one target or at all. Those it frightens leave
    // its 300 of reach and the others break it: it shoots for three of them.
    Piece::Fix(Fix::When("W", "STDamage", Always)),
    Piece::Proxy {
        slot: W,
        max: Said(1),
        seconds: Some(Said(3)),
        interval: Some(Hundredths(50)),
        hits: &[Take("W", "STDamage")],
        replaces: false,
    },
    Piece::Fix(Fix::Certain("W", Fear)),
    // One slow: ready to throw it is his attacks', and thrown it lasts longer.
    Piece::Fix(Fix::DropControl("E", Slow)),
    Piece::Fix(Fix::AddSlow { at: "E", percent: "SlowAmount*-100", seconds: Of("E", "SlowDurationActive") }),
    // The clone attacks as he does, for part of the damage, and blows up when it dies. It takes half as
    // much damage again, so it lasts half of its time.
    Piece::Fix(Fix::AddShareOfAttack("R", Physical, "CloneAADamagePercent*100")),
    Piece::Proxy {
        slot: R,
        max: Said(1),
        seconds: Some(Of("R", "CloneLifetime*0.5")),
        interval: None,
        hits: &[Take("R", "CloneAADamagePercent")],
        replaces: false,
    },
    // The three boxes it leaves arm two seconds later: one shot of each finds somebody.
    Piece::Fix(Fix::When("R", "STDamage", Always)),
    Piece::Fix(Fix::Count("R", "STDamage", Said(3))),
    Piece::Fix(Fix::LandsAfter("W", Of("W", "ArmTime"))),
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // He is gone for a moment before the two of them come back.
    Piece::Fix(Fix::State("R", Untargetable, Some(Hundredths(50)))),
    // The clone blows up when it dies, and its boxes need two seconds more to shoot.
    Piece::Later {
        slot: R,
        seconds: Of("R", "CloneLifetime*0.5"),
        within: Some(Num::Width("HallucinateGuide")),
        hits: &[Take("R", "ExplosionTotalDamage")],
        controls: &[],
    },
    Piece::Later {
        slot: R,
        seconds: Of("R", "CloneLifetime*0.5+BoxArmTime"),
        within: Some(Num::Width("HallucinateGuide")),
        // Twice: the first box, and the other two.
        hits: &[Take("R", "STDamage"), Take("R", "STDamage")],
        controls: &[],
    },
    Piece::Fix(Fix::HitNeeds("E", "ShivDamage", Behind)),
];
