use gamedata::kit::BoostStat::{AttackSpeed, DamageReduction, MoveSpeed};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Slot::E;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack, Cast};
use gamedata::kit::When::{Always, IfCondition};
use gamedata::kit::Whom::{Both, OtherAlly};

use super::super::super::piece::{restore, Fix, Gain, Goes, Num, Piece, Restore, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // She fights from the side of an ally, where nobody can aim at her, and is hurt only on the way to
    // another or once that one is dead. Half of the damage stands for it: with less she would outlive
    // any fight, and what she buys to survive would weigh nothing at all.
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: DamageReduction, value: "50", less: None })),
    // The Best Friend's attacks deal it too.
    Piece::Fix(Fix::PerAttack("Q", "OnHitDamageCalc")),
    Piece::Goes(Goes::To("Q", "OnHitDamageCalc", OtherAlly)),
    // The heal comes with what she lands, for her and for who carries her.
    Piece::Goes(Goes::To("P", "HealAmount", Both)),
    Piece::Waits {
        counted: &[Attack, AbilityHit],
        cooldown: ("P", "PassiveCooldown"),
        hits: &[Take("P", "HealAmount")],
        controls: &[],
    },
    // Attached, it fills the mana of whom she is on.
    Piece::Restores(Restore { ally: true, ..restore(E, &[Cast(E)], "ManaRestore") }),
    // From there the missile is steered and comes in at its strongest; it is the weak one without.
    Piece::Fix(Fix::When("Q", "TotalMissileDamageEmpowered", Always)),
    Piece::Fix(Fix::When("Q", "TotalMissileDamage", IfCondition)),
    Piece::Fix(Fix::DropControl("Q", Slow)),
    Piece::Fix(Fix::AddSlow { at: "Q", percent: "EmpoweredSlowAmount", seconds: Of("Q", "EmpoweredSlowDuration") }),
    // What the E gives goes to whoever carries her.
    Piece::Fix(Fix::ToAlly("E", AttackSpeed)),
    Piece::Fix(Fix::ToAlly("E", MoveSpeed)),
    // Said above.
    Piece::Fix(Fix::DropState("W", Untargetable)),
    // Whoever carries her is healed by attacks of its own.
    Piece::Fix(Fix::When("W", "HealthOnHit", Always)),
    Piece::Fix(Fix::PerAttack("W", "HealthOnHit")),
    Piece::Goes(Goes::To("W", "HealthOnHit", OtherAlly)),
    // Healing past full health becomes one, no number of its own.
    Piece::Fix(Fix::Explained("R", "shield")),
    // The waves after the first.
    Piece::Fix(Fix::AddWeaker {
        at: "R",
        kind: Magic,
        value: "TotalMissileDamage",
        share: "MultiMissileReduction",
        count: 4,
    }),
    // She does nothing else while the waves go out.
    Piece::Fix(Fix::CastTime("R", Num::Channel("R"))),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["Q"], Target::Single)),
    // Five waves, one after another.
    Piece::Fix(Fix::Over("R", "TotalMissileDamage", Num::Channel("R"))),
    Piece::Fix(Fix::Over("R", "TotalHealPerWave", Num::Channel("R"))),
    // Steered, it has no speed or reach of its own: those of the empowered flight and of the cast.
    Piece::Fix(Fix::Speed("Q", Of("Q", "AfterburnerSpeed"))),
    Piece::Fix(Fix::Reaches("Q", Num::Reach("YuumiQCast"))),
];
