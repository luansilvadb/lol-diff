use gamedata::kit::ControlKind::KnockBack;
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Trigger::{Attack, Cast, Takedown};
use gamedata::kit::When::WithAlly;
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Take};

use Num::{Of, Reach, Said};

pub const PIECES: &[Piece] = &[
    // Only whom it kills brings it back.
    Piece::Fix(Fix::OwnBlow("E")),
    // The string table lacks the passive's text: a dash with each attack, which hurts no one. The
    // records give how far it goes with the best boots; without any it is 240, in no file.
    Piece::Fix(Fix::Explained("P", "tooltip")),
    Piece::Fix(Fix::DashWith {
        at: "P",
        distance: Reach("KalistaPassiveDashSpell"),
        barefoot: Some(Said(240)),
        with: Attack,
    }),
    // Spears pile up with attacks and Pierce; Rend pulls them all out.
    Piece::Stored {
        counted: &[Attack, Cast(Q)],
        release: Some(E),
        max: Some(Of("E", "MaxSpears")),
        seconds: Some(Of("W", "MarkDuration")),
        while_held: &[],
        first: &[Take("E", "NormalDamage")],
        each: &[Take("E", "AdditionalDamage")],
        at_max: None,
    },
    Piece::Fix(Fix::Renewed("E", Takedown)),
    // Soul-Mark needs the bound ally to mark the same target, which one who fights beside her does.
    Piece::Fix(Fix::When("W", "MaxHealthDamage", WithAlly)),
    Piece::Rhythm {
        counted: &[Attack],
        per_attack: None,
        every: Said(1),
        wait: Some(("W", "PerTargetCooldown")),
        hits: &[Take("W", "MaxHealthDamage")],
        controls: &[],
        gains: &[],
        lasts: None,
    },
    // Fate's Call throws that ally: a moment out of reach in her arms, and then among the enemies.
    Piece::Fix(Fix::Certain("R", KnockBack)),
    Piece::Fix(Fix::State("R", Untargetable, Some(Said(1)))),
    Piece::Goes(Goes::State("R", Untargetable, Whom::OtherAlly)),
    Piece::Fix(Fix::NoCast(&["R"])),
    // The bound ally is thrown along a line.
    Piece::Fix(Fix::AimedAs("R", "KalistaRMis")),
    // The words speak of the dash of the passive, not of one of its own.
    Piece::Fix(Fix::DropDash("Q")),
    Piece::Fix(Fix::LandsOn(&["R"], Target::Ally)),
    Piece::Restores(restore(E, &[Takedown], "ManaRefund")),
];
